//! The GitLab adapter (REST API v4), for GitLab.com or a self-managed GitLab.

use std::fmt::Write as _;

use anyhow::{Context, Result, bail};
use serde_json::{Value, json};

use crate::host::{
    Blocker, Change, ChangeState, CiSource, Hint, Host, Job, Member, MergePolicy, MergeRules,
    Protection, Role, RunStatus,
};
use crate::hosts::HostConfig;
use crate::http::{self, Budget};

pub struct GitLab {
    cfg: HostConfig,
    token: String,
    budget: Budget,
}

/// Percent-encode a path segment (project path, branch, file path).
pub fn enc(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) {
            out.push(b as char);
        } else {
            let _ = write!(out, "%{b:02X}");
        }
    }
    out
}

fn base64(input: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    for chunk in input.chunks(3) {
        let b = [
            chunk[0],
            chunk.get(1).copied().unwrap_or(0),
            chunk.get(2).copied().unwrap_or(0),
        ];
        let n = (u32::from(b[0]) << 16) | (u32::from(b[1]) << 8) | u32::from(b[2]);
        for i in 0..4 {
            if i <= chunk.len() {
                out.push(T[((n >> (18 - 6 * i)) & 63) as usize] as char);
            } else {
                out.push('=');
            }
        }
    }
    out
}

/// GitLab access levels to neutral roles.
pub fn role(level: i64) -> Role {
    match level {
        50.. => Role::Owner,
        40..=49 => Role::Maintain,
        30..=39 => Role::Write,
        5..=29 => Role::Read,
        _ => Role::None,
    }
}

/// The lowest role an access list lets in, and the named users on it.
pub fn access_list(levels: &Value) -> (Option<Role>, Vec<String>) {
    let mut min: Option<Role> = None;
    let mut users = Vec::new();
    for l in levels.as_array().into_iter().flatten() {
        if let Some(uid) = l["user_id"].as_i64() {
            users.push(format!("user:{uid}"));
            continue;
        }
        if l["group_id"].as_i64().is_some() || l["deploy_key_id"].as_i64().is_some() {
            users.push(l["access_level_description"].as_str().unwrap_or("?").into());
            continue;
        }
        let level = l["access_level"].as_i64().unwrap_or(0);
        if level == 0 {
            continue;
        }
        let r = role(level);
        min = Some(min.map_or(r, |m: Role| m.min(r)));
    }
    (min, users)
}

/// GitLab's `detailed_merge_status` in neutral terms.
pub fn blocker(status: &str) -> Blocker {
    match status {
        "mergeable" => Blocker::Mergeable,
        "checking" | "unchecked" | "preparing" | "ci_still_running" | "approvals_syncing" => {
            Blocker::Pending
        }
        "ci_must_pass" => Blocker::CiMustPass,
        "not_approved" => Blocker::NotApproved,
        other => Blocker::Other(other.into()),
    }
}

pub fn run_status(s: &str) -> RunStatus {
    match s {
        "created" | "waiting_for_resource" | "preparing" | "pending" | "running" | "scheduled" => {
            RunStatus::Running
        }
        "success" => RunStatus::Success,
        "failed" => RunStatus::Failed,
        "canceled" | "canceling" => RunStatus::Canceled,
        "skipped" => RunStatus::Skipped,
        other => RunStatus::Other(other.into()),
    }
}

/// `ci_config_path`: empty means `.gitlab-ci.yml` on the branch;
/// `path@group/project[:ref]` means another project's file.
pub fn ci_source(path: &str) -> CiSource {
    match path.split_once('@') {
        Some((file, project)) if !project.is_empty() => CiSource::External {
            project: project.into(),
            path: file.into(),
        },
        _ if path.is_empty() => CiSource::Branch {
            path: ".gitlab-ci.yml".into(),
        },
        _ => CiSource::Branch { path: path.into() },
    }
}

/// The squash commit template that gives GitHub's format: the MR title,
/// then ` (!123)`, and no body.
pub const SQUASH_TEMPLATE: &str = "%{title} (%{local_reference})";

/// The project's merge settings in neutral terms.
pub fn merge_policy(project: &Value) -> MergePolicy {
    let method = project["merge_method"].as_str().unwrap_or("merge");
    let squash = project["squash_option"].as_str().unwrap_or("default_off");
    let template = project["squash_commit_template"]
        .as_str()
        .map(str::to_string);
    let squash_required = squash == "always";
    MergePolicy {
        squash_required,
        merge_commits: method != "ff",
        unsquashed_allowed: !squash_required,
        commit_format_ok: template
            .as_deref()
            .is_some_and(|t| t.trim() == SQUASH_TEMPLATE),
        commit_format: template,
    }
}

impl GitLab {
    pub fn new(cfg: &HostConfig) -> Result<Self> {
        let token = std::env::var(&cfg.token_env)
            .with_context(|| format!("the environment variable {} is not set", cfg.token_env))?;
        if token.trim().is_empty() {
            bail!("{} is empty", cfg.token_env);
        }
        Ok(Self {
            cfg: cfg.clone(),
            token,
            budget: Budget::new(cfg.max_writes),
        })
    }

    fn project_url(&self, rest: &str) -> String {
        format!("{}/projects/{}{rest}", self.cfg.api, enc(&self.cfg.project))
    }

    fn call(&mut self, method: &str, url: &str, body: Option<&Value>) -> Result<http::Response> {
        let body = body.map(Value::to_string);
        let r = http::request(
            method,
            url,
            &[("PRIVATE-TOKEN", &self.token)],
            body.as_deref(),
        )?;
        self.budget.check_rate_limit(r.status, url)?;
        Ok(r)
    }

    fn get(&mut self, url: &str) -> Result<Value> {
        let r = self.call("GET", url, None)?;
        if !r.ok() {
            bail!("GET {url}: HTTP {}", r.status);
        }
        Ok(serde_json::from_str(&r.body)?)
    }

    fn write(
        &mut self,
        method: &str,
        url: &str,
        body: Option<&Value>,
        what: &str,
    ) -> Result<Value> {
        self.budget.spend(what)?;
        let r = self.call(method, url, body)?;
        if !r.ok() {
            bail!(
                "{what}: HTTP {} {}",
                r.status,
                r.body.chars().take(200).collect::<String>()
            );
        }
        Ok(serde_json::from_str(&r.body).unwrap_or(Value::Null))
    }

    fn project(&mut self) -> Result<Value> {
        let url = self.project_url("");
        self.get(&url)
    }
}

impl Host for GitLab {
    fn name(&self) -> &str {
        &self.cfg.name
    }

    fn git_url(&self) -> String {
        format!("{}/{}.git", self.cfg.web, self.cfg.project)
    }

    fn git_auth_header(&self) -> String {
        format!(
            "Authorization: Basic {}",
            base64(format!("oauth2:{}", self.token).as_bytes())
        )
    }

    fn main_head(&mut self) -> Result<String> {
        let url = self.project_url(&format!("/repository/branches/{}", enc(&self.cfg.main)));
        let b = self.get(&url)?;
        Ok(b["commit"]["id"]
            .as_str()
            .context("branch has no commit")?
            .into())
    }

    fn protection(&mut self) -> Result<Protection> {
        let url = self.project_url(&format!("/protected_branches/{}", enc(&self.cfg.main)));
        let r = self.call("GET", &url, None)?;
        if r.status == 404 {
            return Ok(Protection {
                protected: false,
                force_push_allowed: true,
                push_min_role: Some(Role::Write),
                merge_min_role: Some(Role::Write),
                named_users: vec![],
            });
        }
        if !r.ok() {
            bail!("GET {url}: HTTP {}", r.status);
        }
        let p: Value = serde_json::from_str(&r.body)?;
        let (push_min_role, mut named) = access_list(&p["push_access_levels"]);
        let (merge_min_role, more) = access_list(&p["merge_access_levels"]);
        named.extend(more);
        named.sort();
        named.dedup();
        Ok(Protection {
            protected: true,
            force_push_allowed: p["allow_force_push"].as_bool().unwrap_or(true),
            push_min_role,
            merge_min_role,
            named_users: named,
        })
    }

    fn members(&mut self) -> Result<Vec<Member>> {
        let url = self.project_url("/members/all?per_page=100");
        let m = self.get(&url)?;
        Ok(m.as_array()
            .into_iter()
            .flatten()
            .filter(|m| m["state"].as_str() == Some("active"))
            .map(|m| {
                let username = m["username"].as_str().unwrap_or("").to_string();
                Member {
                    bot: username.starts_with("project_") && username.contains("_bot_"),
                    username,
                    role: role(m["access_level"].as_i64().unwrap_or(0)),
                }
            })
            .collect())
    }

    fn agent_role(&mut self) -> Result<Role> {
        let p = self.project()?;
        let level = p["permissions"]["project_access"]["access_level"]
            .as_i64()
            .max(p["permissions"]["group_access"]["access_level"].as_i64())
            .unwrap_or(0);
        Ok(role(level))
    }

    fn merge_rules(&mut self) -> Result<MergeRules> {
        let p = self.project()?;
        Ok(MergeRules {
            pipeline_must_succeed: p["only_allow_merge_if_pipeline_succeeds"]
                .as_bool()
                .unwrap_or(false),
            skipped_counts_as_success: p["allow_merge_on_skipped_pipeline"]
                .as_bool()
                .unwrap_or(false),
            ci_source: ci_source(p["ci_config_path"].as_str().unwrap_or("")),
        })
    }

    fn merge_policy(&mut self) -> Result<MergePolicy> {
        let p = self.project()?;
        Ok(merge_policy(&p))
    }

    fn ci_on_main(&mut self, rules: &MergeRules) -> Result<Option<String>> {
        let url = match &rules.ci_source {
            CiSource::Branch { path } => self.project_url(&format!(
                "/repository/files/{}/raw?ref={}",
                enc(path),
                enc(&self.cfg.main)
            )),
            CiSource::External { project, path } => {
                let (project, git_ref) = match project.split_once(':') {
                    Some((p, r)) => (p.to_string(), Some(r.to_string())),
                    None => (project.clone(), None),
                };
                let git_ref = match git_ref {
                    Some(r) => r,
                    None => {
                        let url = format!("{}/projects/{}", self.cfg.api, enc(&project));
                        let r = self.call("GET", &url, None)?;
                        // A typo in the config path, or a private project
                        // the agent can't read: either way no pipeline can
                        // use the file.
                        if r.status == 404 {
                            return Ok(None);
                        }
                        if !r.ok() {
                            bail!("GET {url}: HTTP {}", r.status);
                        }
                        let p: Value = serde_json::from_str(&r.body)?;
                        p["default_branch"].as_str().unwrap_or("main").to_string()
                    }
                };
                format!(
                    "{}/projects/{}/repository/files/{}/raw?ref={}",
                    self.cfg.api,
                    enc(&project),
                    enc(path),
                    enc(&git_ref)
                )
            }
        };
        let r = self.call("GET", &url, None)?;
        match r.status {
            200 => Ok(Some(r.body)),
            404 => Ok(None),
            s => bail!("reading the CI file: HTTP {s}"),
        }
    }

    fn open_change(&mut self, branch: &str, title: &str, body: &str) -> Result<Change> {
        let url = self.project_url("/merge_requests");
        let req = json!({
            "source_branch": branch,
            "target_branch": self.cfg.main,
            "title": title,
            "description": body,
            "remove_source_branch": true,
        });
        let mr = self.write("POST", &url, Some(&req), &format!("open MR for {branch}"))?;
        Ok(Change {
            id: mr["iid"].as_u64().context("MR has no iid")?,
            url: mr["web_url"].as_str().unwrap_or("").into(),
            branch: branch.into(),
        })
    }

    fn change_state(&mut self, change: &Change) -> Result<ChangeState> {
        let url = self.project_url(&format!("/merge_requests/{}", change.id));
        let mr = self.get(&url)?;
        let pipeline = mr["head_pipeline"]["id"].as_u64().map(|id| {
            (
                id,
                run_status(mr["head_pipeline"]["status"].as_str().unwrap_or("")),
            )
        });
        Ok(ChangeState {
            head_sha: mr["sha"].as_str().unwrap_or("").into(),
            pipeline,
            blocker: blocker(mr["detailed_merge_status"].as_str().unwrap_or("unchecked")),
            agent_can_merge: mr["user"]["can_merge"].as_bool().unwrap_or(false),
        })
    }

    fn jobs(&mut self, pipeline: u64) -> Result<Vec<Job>> {
        let url = self.project_url(&format!("/pipelines/{pipeline}/jobs?per_page=100"));
        let j = self.get(&url)?;
        Ok(j.as_array()
            .into_iter()
            .flatten()
            .map(|j| Job {
                id: j["id"].as_u64().unwrap_or(0),
                name: j["name"].as_str().unwrap_or("").into(),
                status: run_status(j["status"].as_str().unwrap_or("")),
            })
            .collect())
    }

    fn job_log(&mut self, job: u64) -> Result<String> {
        let url = self.project_url(&format!("/jobs/{job}/trace"));
        let r = self.call("GET", &url, None)?;
        if !r.ok() {
            bail!("job log {job}: HTTP {}", r.status);
        }
        Ok(r.body)
    }

    fn close_change(&mut self, change: &Change) -> Result<()> {
        let url = self.project_url(&format!("/merge_requests/{}", change.id));
        self.write(
            "PUT",
            &url,
            Some(&json!({"state_event": "close"})),
            &format!("close MR !{}", change.id),
        )?;
        Ok(())
    }

    fn get_change(&mut self, id: u64) -> Result<Change> {
        let url = self.project_url(&format!("/merge_requests/{id}"));
        let mr = self.get(&url)?;
        Ok(Change {
            id,
            url: mr["web_url"].as_str().unwrap_or("").into(),
            branch: mr["source_branch"].as_str().unwrap_or("").into(),
        })
    }

    fn approve_change(&mut self, change: &Change) -> Result<()> {
        let url = self.project_url(&format!("/merge_requests/{}/approve", change.id));
        self.write(
            "POST",
            &url,
            None,
            &format!("approve MR !{} as the agent", change.id),
        )?;
        Ok(())
    }

    fn run_pipeline(&mut self, branch: &str) -> Result<u64> {
        // Prefer a merge request pipeline: with `workflow: rules` on
        // merge_request_event (forge CI design, 2026-11-28) a branch pipeline
        // has no jobs, and only an MR pipeline counts for "pipelines must
        // succeed".
        let list = self.project_url(&format!(
            "/merge_requests?state=opened&source_branch={}",
            enc(branch)
        ));
        if let Some(iid) = self
            .get(&list)?
            .as_array()
            .and_then(|a| a.first())
            .and_then(|m| m["iid"].as_u64())
        {
            let url = self.project_url(&format!("/merge_requests/{iid}/pipelines"));
            let p = self.write("POST", &url, None, &format!("new MR pipeline on !{iid}"))?;
            return p["id"].as_u64().context("new pipeline has no id");
        }
        let url = self.project_url(&format!("/pipeline?ref={}", enc(branch)));
        let p = self.write("POST", &url, None, &format!("new pipeline on {branch}"))?;
        p["id"].as_u64().context("new pipeline has no id")
    }

    fn play_job(&mut self, job: u64) -> Result<()> {
        let url = self.project_url(&format!("/jobs/{job}/play"));
        self.write("POST", &url, None, &format!("play manual job {job}"))?;
        Ok(())
    }

    fn pipeline_status(&mut self, pipeline: u64) -> Result<RunStatus> {
        let url = self.project_url(&format!("/pipelines/{pipeline}"));
        let p = self.get(&url)?;
        Ok(run_status(p["status"].as_str().unwrap_or("")))
    }

    fn delete_branch(&mut self, branch: &str) -> Result<()> {
        let url = self.project_url(&format!("/repository/branches/{}", enc(branch)));
        self.budget.spend(&format!("delete branch {branch}"))?;
        let r = self.call("DELETE", &url, None)?;
        // 404: already gone (remove_source_branch, or never pushed).
        if !r.ok() && r.status != 404 {
            bail!("delete branch {branch}: HTTP {}", r.status);
        }
        Ok(())
    }

    fn push_variable_option(&self, name: &str, value: &str) -> Option<String> {
        Some(format!("ci.variable={name}={value}"))
    }

    fn hint(&self, hint: Hint) -> String {
        let p = format!("{}/{}", self.cfg.web, self.cfg.project);
        match hint {
            Hint::ProtectMain => format!(
                "Protect `{}` in {p}/-/settings/repository (Protected branches).",
                self.cfg.main
            ),
            Hint::NoForcePush => format!(
                "Turn off \"Allowed to force push\" for `{}` in {p}/-/settings/repository (Protected branches).",
                self.cfg.main
            ),
            Hint::OnlyOwnersMaintain => format!(
                "Set \"Allowed to push and merge\" to Maintainers (or No one) for `{}`, and keep only {} as Maintainer or Owner, in {p}/-/settings/repository and {p}/-/project_members.",
                self.cfg.main,
                self.cfg
                    .owners
                    .iter()
                    .chain(&self.cfg.mergers)
                    .cloned()
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
            Hint::PipelinesMustSucceed => format!(
                "Tick \"Pipelines must succeed\" and leave \"Skipped pipelines are considered successful\" unticked, in {p}/-/settings/merge_requests (Merge checks)."
            ),
            Hint::CentralCiConfig => format!(
                "Create a public project `jim.hill.r/forge-ci` that only you can push to, commit `forge/conformance/gitlab-ci.yml` to it as `gitlab-ci.yml`, then set \"CI/CD configuration file\" to `gitlab-ci.yml@jim.hill.r/forge-ci` in {p}/-/settings/ci_cd (General pipelines). An MR can then no longer edit or delete its own required jobs."
            ),
            Hint::SquashOnly => format!(
                "In {p}/-/settings/merge_requests: Merge method = \"Fast-forward merge\", Squash commits when merging = \"Require\", and Squash commit message template = `{SQUASH_TEMPLATE}` (one line, nothing else). Every MR then lands as one commit titled like GitHub's `Title (#123)`, here `Title (!123)`, with linear history."
            ),
            Hint::ApproveStanding => format!(
                "Tap Approve on the standing MR named by `gate_standing_change` in hosts.toml ({p}/-/merge_requests), once. Never push to its branch: a push voids the approval."
            ),
            Hint::RestrictPipelineVariables => format!(
                "Set \"Minimum role to use pipeline variables\" to Maintainer (or No one allowed) in {p}/-/settings/ci_cd (Variables), so a push can't set or override CI variables."
            ),
        }
    }

    fn writes(&self) -> &Budget {
        &self.budget
    }

    fn spend(&mut self, what: &str) -> Result<()> {
        self.budget.spend(what)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_paths_and_base64() {
        assert_eq!(
            enc("jim.hill.r/forge-sandbox"),
            "jim.hill.r%2Fforge-sandbox"
        );
        assert_eq!(base64(b"oauth2:abc"), "b2F1dGgyOmFiYw==");
        assert_eq!(base64(b"ab"), "YWI=");
        assert_eq!(base64(b"abc"), "YWJj");
    }

    #[test]
    fn maps_access_levels_and_lists() {
        assert_eq!(role(30), Role::Write);
        assert_eq!(role(40), Role::Maintain);
        assert_eq!(role(50), Role::Owner);
        let maintainers =
            serde_json::json!([{"access_level": 40, "user_id": null, "group_id": null}]);
        assert_eq!(access_list(&maintainers), (Some(Role::Maintain), vec![]));
        let nobody = serde_json::json!([{"access_level": 0}]);
        assert_eq!(access_list(&nobody), (None, vec![]));
        let dev_and_user =
            serde_json::json!([{"access_level": 30}, {"access_level": 40, "user_id": 7}]);
        assert_eq!(
            access_list(&dev_and_user),
            (Some(Role::Write), vec!["user:7".to_string()])
        );
    }

    #[test]
    fn squash_policy_needs_ff_always_and_the_template() {
        let good = serde_json::json!({
            "merge_method": "ff",
            "squash_option": "always",
            "squash_commit_template": SQUASH_TEMPLATE,
        });
        let p = merge_policy(&good);
        assert!(p.squash_required && !p.merge_commits && !p.unsquashed_allowed);
        assert!(p.commit_format_ok);
        let default = serde_json::json!({"merge_method": "merge", "squash_option": "default_off"});
        let p = merge_policy(&default);
        assert!(!p.squash_required && p.merge_commits && !p.commit_format_ok);
    }

    #[test]
    fn maps_merge_status_and_ci_source() {
        assert_eq!(blocker("ci_must_pass"), Blocker::CiMustPass);
        assert_eq!(blocker("mergeable"), Blocker::Mergeable);
        assert_eq!(blocker("checking"), Blocker::Pending);
        assert_eq!(
            ci_source(""),
            CiSource::Branch {
                path: ".gitlab-ci.yml".into()
            }
        );
        assert_eq!(
            ci_source("gitlab-ci.yml@jim.hill.r/forge-ci"),
            CiSource::External {
                project: "jim.hill.r/forge-ci".into(),
                path: "gitlab-ci.yml".into()
            }
        );
    }
}

#[cfg(test)]
#[path = "gitlab_tests.rs"]
mod api_tests;
