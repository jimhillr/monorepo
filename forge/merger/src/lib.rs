//! forge merger: the gate's merge step on GitLab (forge decision 0004 and
//! forge/docs/plans/2026-11-gate-merges-on-approval.md). Jim, 2026-11-29:
//! "I want human to only worry about hitting approve ... CI should always be
//! green and agents should merge."
//!
//! Every 5 minutes it walks the open MRs into main and, for each, does at
//! most one thing (see `decide`): rebase it, start `jimhillr-gate` after a
//! new approval, or merge it with `sha=<head>` once GitLab says it is
//! mergeable and the gate passed on that commit. Who may approve is the
//! gate's rules (forge/ci/gate, standards/reviewers.toml from main), which
//! it runs itself before it starts the CI gate job or merges.
//!
//! It holds the only Maintainer token (`MERGE_TOKEN`, a Wrangler secret Jim
//! sets). Besides landing changes, all it writes with that token is the
//! project settings a landing depends on (`gitlab_settings`) and its own
//! account's signing key and address (`gitlab_identity`).
//! `DRY_RUN = "1"` logs what it would do and writes nothing.

#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

pub mod app;
pub mod blocked;
pub mod bridge;
pub mod changed;
pub mod coord;
pub mod decide;
pub mod fetch;
pub mod forge_events;
pub mod front;
pub mod gate_view;
pub mod github_api;
pub mod gitlab_identity;
pub mod gitlab_settings;
pub mod hook;
pub mod hub;
pub mod human_review;
pub mod land;
pub mod lfs;
pub mod lines;
pub mod oidc;
pub mod outbox;
pub mod pr_cleanup;
pub mod pr_summary;
pub mod relay_feed;
pub mod signing;
pub mod stack;
pub mod sweep;
pub mod trees;
pub mod wire;
pub mod withdrawn;

#[cfg(target_arch = "wasm32")]
mod bridge_glue;
#[cfg(target_arch = "wasm32")]
mod coord_glue;
#[cfg(target_arch = "wasm32")]
mod forge_events_glue;
#[cfg(target_arch = "wasm32")]
mod gate_rpc;
#[cfg(target_arch = "wasm32")]
mod github_glue;
#[cfg(target_arch = "wasm32")]
mod gitlab_identity_glue;
#[cfg(target_arch = "wasm32")]
mod gitlab_settings_glue;
#[cfg(target_arch = "wasm32")]
mod land_glue;
#[cfg(target_arch = "wasm32")]
mod lfs_glue;
#[cfg(target_arch = "wasm32")]
mod oidc_glue;
#[cfg(target_arch = "wasm32")]
mod outbox_glue;
#[cfg(target_arch = "wasm32")]
mod relay_feed_glue;
#[cfg(target_arch = "wasm32")]
mod signing_glue;
#[cfg(target_arch = "wasm32")]
mod sweep_glue;

/// The body of `GET /version.json`: what is deployed (deploy/AGENTS.md).
/// `var` reads the `DEPLOY_*` vars that `mise run deploy` passes to
/// `wrangler deploy`; a missing one is empty.
pub fn version_json(var: impl Fn(&str) -> Option<String>) -> String {
    let field = |name: &str| serde_json::Value::String(var(name).unwrap_or_default());
    serde_json::json!({
        "project": field("DEPLOY_PROJECT"),
        "commit": field("DEPLOY_COMMIT"),
        "deployed_at": field("DEPLOY_TIME"),
        "run": field("DEPLOY_RUN"),
    })
    .to_string()
}

#[cfg(test)]
mod tests {
    #[test]
    fn version_json_names_the_deploy() {
        let body = super::version_json(|n| (n == "DEPLOY_COMMIT").then(|| "abc".to_string()));
        let v: serde_json::Value = serde_json::from_str(&body).unwrap_or_default();
        assert_eq!(v["commit"], "abc");
        assert_eq!(v["project"], "");
    }
}

#[cfg(target_arch = "wasm32")]
mod glue {
    use crate::decide::{
        Action, GATE, GateInputs, Job, Mr, Note, Verdict, decide, gate_rules, squash_message,
        standing_approvals, triage,
    };
    use ci_gate::policy::Policy;
    use serde::de::DeserializeOwned;
    use serde_json::Value;
    use worker::{
        Env, Fetch, Headers, Method, Request, RequestInit, Response, Result, ScheduleContext,
        ScheduledEvent, console_log, event,
    };

    /// Free plan: 50 subrequests per run. Keep a margin.
    const MAX_CALLS: u32 = 40;
    /// The gate's share of the hourly write budget is 20 (reviewers.toml),
    /// so at most 1 write per 5-minute run, plus room for a rebase.
    const MAX_WRITES: u32 = 2;
    /// Calls kept back for the rebase step: an approvals read, a detail read
    /// and a flag note for a skipped MR or two.
    const REBASE_CALLS: u32 = 8;
    /// GitHub subrequests one run may spend on interim GitHub CI reads (sign-in
    /// 2, then 1 per commit). Workers Free allows 50 in all.
    const GITHUB_CI_CALLS: u32 = 8;
    /// The var holding the App that reads GitHub checks for the interim (the
    /// gate App, read only here). Empty turns the interim off.
    const GITHUB_CI_APP_ID: &str = "GITHUB_CI_APP_ID";

    struct Api {
        base: String,
        token: String,
        calls: u32,
        writes: u32,
        dry: bool,
        /// standards/reviewers.toml from main, read once per run when needed.
        policy: Option<std::result::Result<Policy, String>>,
        /// The project's root namespace, a person who holds every role.
        owner: Option<String>,
        env: Option<Env>,
        /// GitHub, signed in on first use: `Some(None)` if that failed.
        hub: Option<Option<crate::github_glue::Hub>>,
    }

    impl Api {
        async fn call(
            &mut self,
            method: Method,
            path: &str,
            body: Option<&serde_json::Value>,
        ) -> Result<Response> {
            if self.calls >= MAX_CALLS {
                return Err("subrequest budget used".into());
            }
            self.calls += 1;
            let headers = Headers::new();
            headers.set("PRIVATE-TOKEN", &self.token)?;
            let mut init = RequestInit::new();
            if let Some(b) = body {
                headers.set("Content-Type", "application/json")?;
                init.with_body(Some(b.to_string().into()));
            }
            init.with_method(method).with_headers(headers);
            let req = Request::new_with_init(&format!("{}/{}", self.base, path), &init)?;
            Fetch::Request(req).send().await
        }

        async fn get<T: DeserializeOwned>(&mut self, path: &str) -> Result<T> {
            let mut r = self.call(Method::Get, path, None).await?;
            if r.status_code() != 200 {
                return Err(format!("GET {path}: {}", r.status_code()).into());
            }
            r.json().await
        }

        async fn text(&mut self, path: &str) -> Result<String> {
            self.text_or_none(path)
                .await?
                .ok_or_else(|| format!("GET {path}: 404").into())
        }

        /// A GET's body, or `None` on a 404.
        async fn text_or_none(&mut self, path: &str) -> Result<Option<String>> {
            let mut r = self.call(Method::Get, path, None).await?;
            match r.status_code() {
                200 => Ok(Some(r.text().await?)),
                404 => Ok(None),
                code => Err(format!("GET {path}: {code}").into()),
            }
        }

        async fn write(
            &mut self,
            method: Method,
            path: &str,
            body: Option<&serde_json::Value>,
        ) -> Result<bool> {
            if self.writes >= MAX_WRITES {
                console_log!("write budget for this run used; {path} waits");
                return Ok(false);
            }
            self.writes += 1;
            if self.dry {
                console_log!(
                    "DRY_RUN: would {method:?} {path} {}",
                    body.map(|b| b.to_string()).unwrap_or_default()
                );
                return Ok(true);
            }
            let r = self.call(method.clone(), path, body).await?;
            console_log!("{method:?} {path}: {}", r.status_code());
            if r.status_code() == 429 {
                return Err("rate limited: stopping this run".into());
            }
            Ok(r.status_code() < 300)
        }
    }

    #[derive(serde::Deserialize)]
    struct Bridge {
        name: String,
        status: String,
    }

    #[derive(serde::Deserialize)]
    struct MrDetail {
        head_pipeline: Option<PipelineRef>,
        detailed_merge_status: String,
        #[serde(default)]
        has_conflicts: bool,
        /// GitLab's last rebase or merge failure, e.g. "Rebase failed: ...".
        #[serde(default)]
        merge_error: Option<String>,
        /// Only sent with `include_rebase_in_progress=true`, and then it can
        /// still be null, so never a plain bool.
        #[serde(default)]
        rebase_in_progress: Option<bool>,
    }

    #[derive(serde::Deserialize)]
    struct PipelineRef {
        id: u64,
        #[serde(default)]
        sha: String,
        #[serde(default)]
        status: String,
    }

    impl PipelineRef {
        /// A push with `-o ci.skip` still leaves a "skipped" pipeline: it
        /// runs nothing, so it counts as no pipeline.
        fn ran(&self) -> bool {
            self.status != "skipped"
        }
    }

    /// What GitHub Actions says about an MR's commit (see `github_ci`).
    #[derive(PartialEq)]
    enum GithubCi {
        Green,
        /// Check runs are still going: the MR is on its way.
        Running,
        /// Off, not on GitHub, or finished without passing: nothing is coming.
        Not,
    }

    #[derive(serde::Deserialize)]
    struct Commit {
        message: String,
    }

    /// What one MR means for the rest of the run.
    enum Outcome {
        Done,
        /// Approved and on its way (checks, gate or merge): don't rebase
        /// another MR yet, or the fast-forward queue rebases twice.
        InFlight,
        /// Behind main; rebased only when nothing is in flight and it has a
        /// standing human approval, one per run, so CI minutes go only to the
        /// next MR that can merge.
        Behind,
    }

    /// The newest 100 notes. An approval older than that is missed, which
    /// only ever fails closed.
    async fn raw_notes(api: &mut Api, iid: u64) -> Result<Vec<Value>> {
        api.get(&format!(
            "merge_requests/{iid}/notes?per_page=100&sort=desc&order_by=created_at"
        ))
        .await
    }

    #[derive(serde::Deserialize)]
    struct Approvals {
        approved_by: Vec<ApprovedBy>,
    }

    #[derive(serde::Deserialize)]
    struct ApprovedBy {
        user: crate::decide::Author,
    }

    /// GitLab's own list of who approves the MR now. Unlike the notes, it
    /// drops approvals that were reset, so it decides whether an MR is worth
    /// any more calls, a rebase or a gate run.
    async fn approved(api: &mut Api, iid: u64) -> Result<bool> {
        let a: Approvals = api.get(&format!("merge_requests/{iid}/approvals")).await?;
        Ok(a.approved_by
            .iter()
            .any(|x| !crate::decide::is_machine(&x.user.username)))
    }

    /// Tell the MR's owner, once, that the merger skips it. Best effort: a
    /// spent write budget or a failed note never stops the queue.
    async fn flag(api: &mut Api, iid: u64, why: &str) -> Result<()> {
        let notes = notes(api, iid).await?;
        if notes
            .iter()
            .any(|n| n.body.starts_with(crate::decide::REBASE_FLAG))
        {
            return Ok(());
        }
        let body = serde_json::json!({ "body": format!(
            "{}\n\n{why}\n\nThe merger skips this MR and moves on. Rebase it onto main or merge main in, and it rejoins the queue.",
            crate::decide::REBASE_FLAG
        ) });
        if let Err(e) = api
            .write(
                Method::Post,
                &format!("merge_requests/{iid}/notes"),
                Some(&body),
            )
            .await
        {
            console_log!("!{iid}: flag note failed: {e}");
        }
        Ok(())
    }

    fn typed(raw: &[Value]) -> Result<Vec<Note>> {
        Ok(serde_json::from_value(Value::Array(raw.to_vec()))?)
    }

    async fn notes(api: &mut Api, iid: u64) -> Result<Vec<Note>> {
        typed(&raw_notes(api, iid).await?)
    }

    /// The gate rules on the MR's head: 3 reads, plus reviewers.toml once
    /// per run. Any failed read fails closed.
    async fn rules(api: &mut Api, detail: &Value, sha: &str, notes: &[Value]) -> Verdict {
        let iid = detail.get("iid").and_then(Value::as_u64).unwrap_or(0);
        if api.policy.is_none() {
            let p = match api
                .text("repository/files/standards%2Freviewers.toml/raw?ref=main")
                .await
            {
                Ok(t) => Policy::parse(&t).map_err(|e| e.0),
                Err(e) => Err(format!("could not read standards/reviewers.toml: {e}")),
            };
            api.policy = Some(p);
        }
        let read = async {
            let versions: Vec<Value> = api.get(&format!("merge_requests/{iid}/versions")).await?;
            let newest = ci_gate::gitlab::newest_version(&versions, sha)
                .ok_or_else(|| format!("!{iid} never showed {sha} as its head"))?;
            let version: Value = api
                .get(&format!("merge_requests/{iid}/versions/{newest}"))
                .await?;
            let members: Vec<Value> = api.get("members/all?per_page=100").await?;
            Ok::<_, worker::Error>((versions, version, members))
        };
        let (versions, version, members) = read.await.map_err(|e| e.to_string())?;
        // Each touched project's plane, from its docs/project.toml on main
        // (decision 0022). A diff too big to list fails in the rules.
        let paths = ci_gate::gitlab::touched_paths(&version).unwrap_or_default();
        let unread = match &api.policy {
            Some(Ok(p)) => p.unread_projects(&paths),
            _ => vec![],
        };
        if unread.len() > ci_gate::planes::REST_FALLBACK_MAX {
            return Err(format!(
                "!{iid} touches {} projects; this path reads at most {} plane files",
                unread.len(),
                ci_gate::planes::REST_FALLBACK_MAX
            ));
        }
        for project in unread {
            let file = ci_gate::policy::project_file(&project).replace('/', "%2F");
            let text = api
                .text_or_none(&format!("repository/files/{file}/raw?ref=main"))
                .await
                .map_err(|e| format!("could not read {file} from main: {e}"))?;
            if let Some(Ok(p)) = &mut api.policy {
                p.set_project_file(&project, text.as_deref())
                    .map_err(|e| e.0)?;
            }
        }
        let policy = match &api.policy {
            Some(Ok(p)) => p,
            Some(Err(e)) => return Err(e.clone()),
            None => return Err("no policy".into()),
        };
        gate_rules(
            policy,
            sha,
            &GateInputs {
                mr: detail,
                versions: &versions,
                version: &version,
                notes,
                members: &members,
                owner: api.owner.as_deref(),
            },
        )
    }

    /// Interim (Jim, 2026-11-29): green GitHub check runs on the MR's head,
    /// or on an earlier head with the same change, stand in for GitLab's
    /// checks (`crate::decide::github_ci_heads`). Signs in to GitHub once
    /// per run. Any failure means "not green", so it only ever fails closed.
    async fn github_ci(api: &mut Api, iid: u64, sha: &str) -> GithubCi {
        let Some(env) = api.env.clone() else {
            return GithubCi::Not;
        };
        let on = env
            .var(GITHUB_CI_APP_ID)
            .map(|v| !v.to_string().trim().is_empty())
            .unwrap_or(false);
        if !on || api.calls + 4 > MAX_CALLS {
            return GithubCi::Not;
        }
        let versions: Vec<Value> = match api.get(&format!("merge_requests/{iid}/versions")).await {
            Ok(v) => v,
            Err(e) => {
                console_log!("!{iid}: github ci: {e}");
                return GithubCi::Not;
            }
        };
        if api.hub.is_none() {
            let hub = crate::github_glue::Hub::sign_in(&env).await;
            if let Err(e) = &hub {
                console_log!("github ci: sign-in failed: {e}");
            }
            api.hub = Some(hub.ok());
        }
        let Some(Some(hub)) = api.hub.as_mut() else {
            return GithubCi::Not;
        };
        let mut why = String::from("no GitHub checks");
        let mut state = GithubCi::Not;
        for head in crate::decide::github_ci_heads(&versions, sha, 2) {
            if hub.calls() >= GITHUB_CI_CALLS {
                break;
            }
            match hub.checks_on(&head).await {
                Ok(Ok(())) => {
                    console_log!("!{iid}: checks green on GitHub at {head}");
                    return GithubCi::Green;
                }
                Ok(Err((w, running))) => {
                    if running && head == sha {
                        state = GithubCi::Running;
                    }
                    why = format!("{w} at {head}");
                }
                Err(e) => why = format!("{e} at {head}"),
            }
        }
        console_log!("!{iid}: github ci: {why}");
        state
    }

    async fn one(api: &mut Api, mr: &Mr) -> Result<Outcome> {
        let mut mr = mr.clone();
        let mr = &mut mr;
        let mut seen: Option<(Vec<Note>, Option<u64>, Verdict)> = None;
        let mut flight = false;
        let first = triage(mr);
        if let Some(Action::Wait(why)) = &first {
            console_log!("!{}: wait ({why})", mr.iid);
            return Ok(Outcome::Done);
        }
        // Behind main costs no calls here: the rebase step checks approval
        // only for the MR it is about to rebase.
        if let Some(Action::Rebase) = first {
            return Ok(Outcome::Behind);
        }
        // One cheap call first: an MR nobody approves needs nothing else.
        if !approved(api, mr.iid).await? {
            console_log!("!{}: wait (no human approval)", mr.iid);
            return Ok(Outcome::Done);
        }
        let action = match first {
            Some(a) => a,
            None => 'look: {
                let raw: Value = api.get(&format!("merge_requests/{}", mr.iid)).await?;
                let detail: MrDetail = serde_json::from_value(raw.clone())?;
                // The single read is the head the rules check and the merge names.
                if let Some(sha) = raw.get("sha").and_then(Value::as_str) {
                    mr.sha = sha.to_string();
                }
                // The single read has the real status; the list may say "unchecked".
                mr.detailed_merge_status = detail.detailed_merge_status;
                mr.has_conflicts = detail.has_conflicts;
                if mr.detailed_merge_status == "unchecked" || mr.detailed_merge_status == "checking"
                {
                    break 'look Action::Wait("GitLab is still checking".into());
                }
                if let Some(a) = triage(mr) {
                    break 'look a;
                }
                let raw_notes = raw_notes(api, mr.iid).await?;
                let notes = typed(&raw_notes)?;
                let approved = true;
                // No head pipeline: pushed with `-o ci.skip` (or rebased with
                // skip_ci) because GitHub Actions runs its CI, so there is no
                // CI gate job either and the rules are the gate.
                let pipeline = detail.head_pipeline.as_ref().filter(|p| p.ran());
                let (jobs, gitlab_ok) = match pipeline {
                    Some(p) => {
                        let jobs: Vec<Job> = api
                            .get(&format!("pipelines/{}/jobs?per_page=100", p.id))
                            .await?;
                        let bridges: Vec<Bridge> =
                            api.get(&format!("pipelines/{}/bridges", p.id)).await?;
                        let ok = p.sha == mr.sha
                            && bridges
                                .iter()
                                .any(|b| b.name.starts_with("checks") && b.status == "success");
                        (jobs, ok)
                    }
                    None => (Vec::new(), false),
                };
                let github = if gitlab_ok {
                    GithubCi::Not
                } else {
                    github_ci(api, mr.iid, &mr.sha).await
                };
                let checks_ok = gitlab_ok || github == GithubCi::Green;
                // With no GitLab pipeline, the MR is on its way only while its
                // GitHub checks run. Otherwise nothing is coming, and it must
                // not hold up the rebase of the next MR.
                if !checks_ok && pipeline.is_none() {
                    if github == GithubCi::Running {
                        console_log!("!{}: wait (GitHub checks running)", mr.iid);
                        return Ok(Outcome::InFlight);
                    }
                    console_log!(
                        "!{}: wait (no CI on its way: push it to GitHub with a draft PR, or to GitLab without ci.skip)",
                        mr.iid
                    );
                    return Ok(Outcome::Done);
                }
                let gate = jobs.iter().find(|j| j.name == GATE);
                if !checks_ok && gate.is_some_and(|g| g.status != "success") {
                    console_log!("!{}: wait (checks not green yet)", mr.iid);
                    return Ok(if approved {
                        Outcome::InFlight
                    } else {
                        Outcome::Done
                    });
                }
                // Only an approved MR with green checks costs the rules' reads.
                let verdict: Verdict = if approved && checks_ok {
                    rules(api, &raw, &mr.sha, &raw_notes).await
                } else {
                    Err("no standing human approval with green checks".into())
                };
                if let Err(why) = &verdict {
                    console_log!("!{}: gate rules: {why}", mr.iid);
                }
                let action = decide(mr, gate, checks_ok, &notes, &verdict);
                // Green checks but the rules say no (an approval older than
                // the head, say): only a person can move it, so it must not
                // hold up the next MR's rebase (!76 blocked !74, 2026-11-29).
                if approved && (verdict.is_ok() || !checks_ok) {
                    flight = true;
                }
                seen = Some((notes, gate.map(|g| g.id), verdict));
                action
            }
        };
        match action {
            Action::Wait(why) => console_log!("!{}: wait ({why})", mr.iid),
            Action::Rebase => return Ok(Outcome::Behind),
            Action::RunGate { job, retry } => {
                let verb = if retry { "retry" } else { "play" };
                api.write(Method::Post, &format!("jobs/{job}/{verb}"), None)
                    .await?;
            }
            Action::Merge { sha } => {
                // The audit record goes into the commit (decision 0001 point 7):
                // never merge without it.
                let Some((notes, gate_job, Ok(verdict))) = seen else {
                    return Err("merge without the gate's notes and verdict".into());
                };
                let approvals = standing_approvals(&notes);
                if approvals.is_empty() {
                    console_log!("!{}: wait (no standing human approval to record)", mr.iid);
                    return Ok(Outcome::Done);
                }
                let commits: Vec<Commit> = api
                    .get(&format!("merge_requests/{}/commits?per_page=100", mr.iid))
                    .await?;
                let messages: Vec<String> = commits.into_iter().map(|c| c.message).collect();
                let message = squash_message(mr, &approvals, gate_job, Some(&verdict), &messages);
                let body = serde_json::json!({
                    "sha": sha,
                    "squash": true,
                    "squash_commit_message": message,
                    "should_remove_source_branch": true,
                });
                api.write(
                    Method::Put,
                    &format!("merge_requests/{}/merge", mr.iid),
                    Some(&body),
                )
                .await?;
            }
        }
        Ok(if flight {
            Outcome::InFlight
        } else {
            Outcome::Done
        })
    }

    async fn run(env: &Env) -> Result<()> {
        let mut api = Api {
            base: format!(
                "{}/projects/{}",
                env.var("GITLAB_API")?,
                env.var("PROJECT_ID")?
            ),
            token: env.secret("MERGE_TOKEN")?.to_string(),
            calls: 0,
            writes: 0,
            dry: env
                .var("DRY_RUN")
                .map(|v| v.to_string() != "0")
                .unwrap_or(true),
            policy: None,
            owner: env.var("PROJECT_OWNER").ok().map(|v| v.to_string()),
            env: Some(env.clone()),
            hub: None,
        };
        // Only MRs someone approves (the rebase step and the gate still check
        // it's a human), not drafts. `with_merge_status_recheck` asks GitLab
        // to recompute "unchecked" statuses, so the next run sees real ones.
        let mrs: Vec<Mr> = api
            .get("merge_requests?state=opened&target_branch=main&wip=no&approved_by_ids=Any&with_merge_status_recheck=true&per_page=100&order_by=created_at&sort=asc")
            .await?;
        let turn = worker::Date::now().as_millis() / 300_000;
        let mrs = crate::decide::order(mrs, turn);
        let mut in_flight = false;
        let mut cut_short = false;
        let mut behind: Vec<Mr> = Vec::new();
        for mr in &mrs {
            // Keep calls for the rebase step, or a busy queue never rebases.
            if api.calls >= MAX_CALLS - REBASE_CALLS {
                console_log!(
                    "!{}: next run (call budget kept for the rebase step)",
                    mr.iid
                );
                cut_short = true;
                break;
            }
            match one(&mut api, mr).await {
                Ok(Outcome::InFlight) => in_flight = true,
                Ok(Outcome::Behind) => behind.push(mr.clone()),
                Ok(Outcome::Done) => {}
                Err(e) => {
                    console_log!("!{}: {e}", mr.iid);
                    if api.calls >= MAX_CALLS || e.to_string().contains("rate limited") {
                        cut_short = true;
                        break;
                    }
                }
            }
        }
        // Fast-forward only: rebase just the next approved MR, and only when no
        // other approved MR is already on its way, so each rebase's pipeline is
        // for an MR that merges next. MRs labelled `merge-next` go first, then
        // oldest first. If some MRs went unread this run, one of
        // them may be on its way, so wait for the next run.
        behind.sort_by_key(crate::decide::rebase_key);
        if in_flight {
            console_log!("rebase waits: an approved MR is in flight");
        } else if cut_short {
            console_log!("rebase waits: some MRs were not read this run");
        } else {
            // An MR that GitLab cannot rebase is skipped and flagged, so it
            // never holds up the MRs behind it.
            for mr in &behind {
                let iid = mr.iid;
                if api.calls + 3 > MAX_CALLS {
                    console_log!("rebase waits: call budget used");
                    break;
                }
                if let Some(why) =
                    crate::decide::rebase_blocked(mr.has_conflicts, mr.merge_error.as_deref())
                {
                    console_log!(
                        "!{iid}: skip rebase ({why}); its owner must rebase or merge main in"
                    );
                    flag(&mut api, iid, &why).await?;
                    continue;
                }
                if !approved(&mut api, iid).await? {
                    continue;
                }
                let d: MrDetail = api
                    .get(&format!(
                        "merge_requests/{iid}?include_rebase_in_progress=true"
                    ))
                    .await?;
                if d.rebase_in_progress == Some(true) {
                    console_log!("!{iid}: rebase already in progress");
                    break;
                }
                if let Some(why) =
                    crate::decide::rebase_blocked(d.has_conflicts, d.merge_error.as_deref())
                {
                    console_log!(
                        "!{iid}: skip rebase ({why}); its owner must rebase or merge main in"
                    );
                    flag(&mut api, iid, &why).await?;
                    continue;
                }
                // An MR with no GitLab pipeline gets its CI on GitHub (see
                // `github_ci`), so its rebase starts no GitLab pipeline either.
                let skip = if d.head_pipeline.as_ref().is_none_or(|p| !p.ran()) {
                    "?skip_ci=true"
                } else {
                    ""
                };
                api.write(
                    Method::Put,
                    &format!("merge_requests/{iid}/rebase{skip}"),
                    None,
                )
                .await?;
                break;
            }
        }
        console_log!(
            "run done: {} calls, {} writes, dry={}",
            api.calls,
            api.writes,
            api.dry
        );
        Ok(())
    }

    /// The coordinator's cron (wrangler.toml): it reads one forge a minute,
    /// in dry run beside the merger (`crate::coord_glue`).
    const COORD_CRON: &str = "* * * * *";

    #[event(scheduled)]
    async fn scheduled(e: ScheduledEvent, env: Env, _c: ScheduleContext) {
        if e.cron() == COORD_CRON {
            let minute = worker::Date::now().as_millis() / 60_000;
            // Live, the bridge is off: closing landed pull requests (and
            // telling held-up ones about a stop) takes a GitLab minute only
            // when there is something to do, so GitHub, which every change
            // is approved on today, is read every other minute without a
            // gap, and a landed pull request closes within about 2 minutes
            // instead of up to 5.
            if crate::coord_glue::live(&env) {
                if minute.is_multiple_of(2) {
                    match crate::coord_glue::close_landed(&env).await {
                        Ok(true) => return,
                        Ok(false) => {}
                        Err(e) => {
                            console_log!("closing run failed: {e}");
                            return;
                        }
                    }
                }
                if let Err(e) = crate::coord_glue::tick(&env).await {
                    console_log!("coordinator run failed: {e}");
                }
                return;
            }
            if crate::bridge::due(minute) {
                // Dry run only: live returned above.
                if let Err(e) = crate::bridge_glue::run(&env, minute).await {
                    console_log!("bridge run failed: {e}");
                }
                return;
            }
            if let Err(e) = crate::coord_glue::tick(&env).await {
                console_log!("coordinator run failed: {e}");
            }
            return;
        }
        // Live, only the gate writes main: no merges and no rebases here.
        // Forge decision 0007: the coordinator lands leases itself, from
        // its alarm as soon as one is ready; this cron is the backstop, with
        // its own 50 subrequests, should an alarm be late or lost.
        if crate::coord_glue::live(&env) {
            if crate::coord_glue::push_self(&env)
                && let Err(e) = crate::land_glue::run(&crate::land_glue::Coord::Stub(&env)).await
            {
                console_log!("landing run failed: {e}");
            }
            let minute = crate::sweep::minute_of(e.schedule());
            if crate::sweep::due(minute) {
                crate::sweep_glue::run(&env).await;
            }
            if crate::gitlab_settings::due(minute) {
                if let Err(e) = crate::gitlab_settings_glue::keep(&env).await {
                    console_log!("gitlab settings: {e}");
                }
                if let Err(e) = crate::gitlab_identity_glue::keep(&env).await {
                    console_log!("gitlab identity: {e}");
                }
            }
            return;
        }
        if let Err(e) = run(&env).await {
            console_log!("merger run failed: {e}");
        }
    }

    /// Health and the coordinator's state, plus the gate job's lease and
    /// report, which only a verified OIDC token of the pinned gate job may
    /// call (`crate::oidc`). Nothing else here writes.
    #[event(fetch)]
    async fn fetch(r: Request, env: Env, ctx: worker::Context) -> Result<Response> {
        if r.path() == "/health" {
            return Response::from_json(&serde_json::json!({"status": "ok"}));
        }
        if r.path() == "/version.json" {
            let body = crate::version_json(|n| env.var(n).ok().map(|v| v.to_string()));
            let headers = Headers::new();
            headers.set("Content-Type", "application/json")?;
            headers.set("Cache-Control", "no-store")?;
            return Ok(Response::ok(body)?.with_headers(headers));
        }
        // Behind Cloudflare Access (the `forge_merger` AccessApp in infra), read
        // only: repo state, so never public (security rule 1).
        if r.method() == Method::Get && r.path() == "/v1/coordinator" {
            return crate::coord_glue::state(&env).await;
        }
        if r.method() == Method::Get && r.path() == "/v1/parity" {
            return crate::coord_glue::parity(&env).await;
        }
        if r.method() == Method::Post && r.path() == "/v1/lease" {
            return crate::coord_glue::lease(&env, r).await;
        }
        if r.method() == Method::Post && r.path() == "/v1/report" {
            return crate::coord_glue::report(&env, r).await;
        }
        if r.method() == Method::Post && r.path() == "/v1/webhooks/github" {
            return crate::coord_glue::webhook(&env, &ctx, r).await;
        }
        Response::error("not found: the merger runs on its 5-minute cron", 404)
    }
}
