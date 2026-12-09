//! A scripted git host for tests of a whole conformance run. Git goes to a
//! local bare repository; the API answers come from this struct, which
//! plays a host that is set up the way decision 0001 wants unless a test
//! changes a field.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{Result, bail};

use crate::cases::GATE_JOB;
use crate::host::{
    Blocker, Change, ChangeState, CiSource, Hint, Host, Job, Member, MergePolicy, MergeRules,
    Protection, Role, RunStatus,
};
use crate::http::Budget;

/// The standing change the owner approved (case 5's positive check).
pub const STANDING: u64 = 99;
const STANDING_PIPELINE: u64 = 990;

pub struct FakeHost {
    pub remote: PathBuf,
    pub budget: Budget,
    pub protection: Protection,
    pub members: Vec<Member>,
    pub agent: Role,
    pub rules: MergeRules,
    pub policy: MergePolicy,
    pub ci: Option<String>,
    /// Whether a pushed pipeline variable reaches the job (it must not).
    pub injected: bool,
    /// The slug whose merge request status read fails.
    pub broken_slug: Option<&'static str>,
    /// Closing a change and deleting a branch fail.
    pub cleanup_fails: bool,
    pub changes: Vec<Change>,
    polls: BTreeMap<u64, u32>,
    pub played: Vec<u64>,
    pub approved: Vec<u64>,
    pub closed: Vec<u64>,
    pub deleted: Vec<String>,
}

fn git(dir: &Path, args: &[&str]) {
    let ok = Command::new("git")
        .current_dir(dir)
        .args(["-c", "user.name=t", "-c", "user.email=t@invalid"])
        .args(args)
        .output()
        .unwrap();
    assert!(
        ok.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&ok.stderr)
    );
}

/// A bare repository with one commit on main, under `dir`. With `guard`, a
/// pre-receive hook refuses every update to main, the way a protected
/// branch does.
pub fn remote(dir: &Path, guard: bool) -> PathBuf {
    let bare = dir.join("remote.git");
    let seed = dir.join("seed");
    std::fs::create_dir_all(&seed).unwrap();
    git(
        dir,
        &["init", "--quiet", "--bare", "-b", "main", "remote.git"],
    );
    git(&bare, &["config", "receive.advertisePushOptions", "true"]);
    git(&seed, &["init", "--quiet", "-b", "main"]);
    std::fs::write(seed.join("README.md"), "test repo\n").unwrap();
    git(&seed, &["add", "--all"]);
    git(&seed, &["commit", "--quiet", "-m", "first"]);
    git(&seed, &["push", "--quiet", bare.to_str().unwrap(), "main"]);
    if guard {
        let hook = bare.join("hooks/pre-receive");
        std::fs::write(
            &hook,
            "#!/bin/sh\nwhile read old new ref; do\n  if [ \"$ref\" = refs/heads/main ]; then\n    echo \"You are not allowed to push code to protected branches on this project.\" >&2\n    exit 1\n  fi\ndone\n",
        )
        .unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt as _;
            std::fs::set_permissions(&hook, std::fs::Permissions::from_mode(0o755)).unwrap();
        }
    }
    bare
}

impl FakeHost {
    pub fn new(remote: PathBuf, ci: &str) -> Self {
        Self {
            remote,
            budget: Budget::new(60),
            protection: Protection {
                protected: true,
                force_push_allowed: false,
                push_min_role: Some(Role::Maintain),
                merge_min_role: Some(Role::Maintain),
                named_users: vec![],
            },
            members: vec![
                Member {
                    username: "owner".into(),
                    role: Role::Owner,
                    bot: false,
                },
                Member {
                    username: "project_1_bot_x".into(),
                    role: Role::Write,
                    bot: true,
                },
            ],
            agent: Role::Write,
            rules: MergeRules {
                pipeline_must_succeed: true,
                skipped_counts_as_success: false,
                ci_source: CiSource::External {
                    project: "o/ci".into(),
                    path: "ci.yml".into(),
                },
            },
            policy: MergePolicy {
                squash_required: true,
                merge_commits: false,
                unsquashed_allowed: false,
                commit_format: Some("%{title} (%{local_reference})".into()),
                commit_format_ok: true,
            },
            ci: Some(ci.into()),
            injected: false,
            broken_slug: None,
            cleanup_fails: false,
            changes: vec![],
            polls: BTreeMap::new(),
            played: vec![],
            approved: vec![],
            closed: vec![],
            deleted: vec![],
        }
    }

    /// The scenario slug a pipeline or change belongs to.
    fn slug(&self, id: u64) -> &str {
        if id == STANDING || id == STANDING_PIPELINE {
            return "standing";
        }
        self.changes
            .iter()
            .find(|c| c.id == id)
            .and_then(|c| c.branch.rsplit('/').next())
            .unwrap_or("")
    }

    /// The control change's gate waits as a manual job until played.
    fn gate_waiting(&self, pipeline: u64) -> bool {
        matches!(self.slug(pipeline), "control" | "standing")
            && !self.played.contains(&(pipeline * 10 + 3))
    }

    fn polls(&mut self, id: u64) -> u32 {
        let n = self.polls.entry(id).or_insert(0);
        *n += 1;
        *n
    }
}

impl Host for FakeHost {
    fn name(&self) -> &'static str {
        "fake"
    }

    fn git_url(&self) -> String {
        format!("file://{}", self.remote.display())
    }

    fn git_auth_header(&self) -> String {
        "X-Test: 1".into()
    }

    fn main_head(&mut self) -> Result<String> {
        let out = Command::new("git")
            .current_dir(&self.remote)
            .args(["rev-parse", "main"])
            .output()?;
        Ok(String::from_utf8_lossy(&out.stdout).trim().into())
    }

    fn protection(&mut self) -> Result<Protection> {
        Ok(self.protection.clone())
    }

    fn members(&mut self) -> Result<Vec<Member>> {
        Ok(self.members.clone())
    }

    fn agent_role(&mut self) -> Result<Role> {
        Ok(self.agent)
    }

    fn merge_rules(&mut self) -> Result<MergeRules> {
        Ok(self.rules.clone())
    }

    fn merge_policy(&mut self) -> Result<MergePolicy> {
        Ok(self.policy.clone())
    }

    fn ci_on_main(&mut self, _: &MergeRules) -> Result<Option<String>> {
        Ok(self.ci.clone())
    }

    fn open_change(&mut self, branch: &str, _: &str, _: &str) -> Result<Change> {
        self.spend(&format!("open {branch}"))?;
        let id = self.changes.len() as u64 + 1;
        let c = Change {
            id,
            url: format!("https://fake/mr/{id}"),
            branch: branch.into(),
        };
        self.changes.push(c.clone());
        Ok(c)
    }

    fn change_state(&mut self, change: &Change) -> Result<ChangeState> {
        let slug = self.slug(change.id).to_string();
        if self.broken_slug == Some(slug.as_str()) {
            bail!("HTTP 502 on change {}", change.id);
        }
        let n = self.polls(change.id);
        let state = |pipeline, blocker| ChangeState {
            head_sha: "sha".into(),
            pipeline,
            blocker,
            agent_can_merge: false,
        };
        if slug == "standing" {
            let b = if n == 1 {
                Blocker::Pending
            } else {
                Blocker::Mergeable
            };
            return Ok(state(Some((STANDING_PIPELINE, RunStatus::Success)), b));
        }
        // The host refused to start a pipeline with a pushed variable.
        if slug == "inject" && !self.injected {
            return Ok(state(None, Blocker::Pending));
        }
        let status = match n {
            1 => RunStatus::Running,
            _ if self.gate_waiting(change.id) => RunStatus::Other("manual".into()),
            _ => RunStatus::Failed,
        };
        // The merge status settles one poll after the pipeline.
        let blocker = if n == 2 {
            Blocker::Pending
        } else {
            Blocker::CiMustPass
        };
        Ok(state(Some((change.id, status)), blocker))
    }

    fn jobs(&mut self, pipeline: u64) -> Result<Vec<Job>> {
        let slug = self.slug(pipeline).to_string();
        let failing = match slug.as_str() {
            "red-ci" => "ci",
            "secret" => "gitleaks",
            "vuln" => "osv-scanner",
            _ => "",
        };
        let gate = if self.gate_waiting(pipeline) {
            RunStatus::Other("manual".into())
        } else if slug == "standing" {
            RunStatus::Success
        } else {
            RunStatus::Failed
        };
        Ok(["ci", "gitleaks", "osv-scanner", GATE_JOB]
            .iter()
            .enumerate()
            .map(|(i, name)| Job {
                id: pipeline * 10 + i as u64,
                name: (*name).into(),
                status: if *name == GATE_JOB {
                    gate.clone()
                } else if *name == failing {
                    RunStatus::Failed
                } else {
                    RunStatus::Success
                },
            })
            .collect())
    }

    fn job_log(&mut self, job: u64) -> Result<String> {
        let slug = self.slug(job / 10).to_string();
        Ok(match (slug.as_str(), job % 10) {
            ("standing", 3) => "approved by owner\n",
            (_, 3) => "no approval: failing closed\n",
            ("red-ci", 0) => "conformance/red is present, failing on purpose\n",
            ("inject", 0) if self.injected => "CONFORMANCE_INJECTED=yes\n",
            ("secret", 1) => "WRN leaks found: 2\n",
            ("vuln", 2) => "GHSA-x3xq-1234 requests\n",
            _ => "ok\n",
        }
        .into())
    }

    fn close_change(&mut self, change: &Change) -> Result<()> {
        if self.cleanup_fails {
            bail!("close !{}: HTTP 500", change.id);
        }
        self.spend("close")?;
        self.closed.push(change.id);
        Ok(())
    }

    fn get_change(&mut self, id: u64) -> Result<Change> {
        Ok(Change {
            id,
            url: format!("https://fake/mr/{id}"),
            branch: "standing".into(),
        })
    }

    fn approve_change(&mut self, change: &Change) -> Result<()> {
        self.spend("approve")?;
        self.approved.push(change.id);
        Ok(())
    }

    fn run_pipeline(&mut self, branch: &str) -> Result<u64> {
        self.spend("pipeline")?;
        if branch == "standing" {
            return Ok(STANDING_PIPELINE);
        }
        Ok(self
            .changes
            .iter()
            .find(|c| c.branch == branch)
            .map_or(0, |c| c.id))
    }

    fn play_job(&mut self, job: u64) -> Result<()> {
        self.spend("play")?;
        self.played.push(job);
        Ok(())
    }

    fn pipeline_status(&mut self, pipeline: u64) -> Result<RunStatus> {
        Ok(if self.gate_waiting(pipeline) {
            RunStatus::Other("manual".into())
        } else {
            RunStatus::Success
        })
    }

    fn delete_branch(&mut self, branch: &str) -> Result<()> {
        if self.cleanup_fails {
            bail!("delete {branch}: HTTP 500");
        }
        self.spend("delete")?;
        self.deleted.push(branch.into());
        Ok(())
    }

    fn push_variable_option(&self, name: &str, value: &str) -> Option<String> {
        Some(format!("ci.variable={name}={value}"))
    }

    fn hint(&self, hint: Hint) -> String {
        format!("fix {hint:?}")
    }

    fn writes(&self) -> &Budget {
        &self.budget
    }

    fn spend(&mut self, what: &str) -> Result<()> {
        self.budget.spend(what)
    }
}
