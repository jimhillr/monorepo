//! What the suite needs from a git host, in provider-neutral terms. Each
//! host kind (GitLab now; GitHub and Forgejo later) is one adapter that
//! maps its API onto these types. The cases in `cases.rs` only see these.

use anyhow::Result;
use serde::Serialize;

/// A member's role on the test repo, from least to most power.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Role {
    None,
    Read,
    Write,
    Maintain,
    Owner,
}

#[derive(Debug, Clone, Serialize)]
pub struct Member {
    pub username: String,
    pub role: Role,
    pub bot: bool,
}

/// Branch protection on main.
#[derive(Debug, Clone, Serialize)]
pub struct Protection {
    pub protected: bool,
    pub force_push_allowed: bool,
    /// The lowest role that may push to main, or `None` when nobody may.
    pub push_min_role: Option<Role>,
    /// The lowest role that may merge into main, or `None` when nobody may.
    pub merge_min_role: Option<Role>,
    /// Named users (not roles) also allowed to push or merge.
    pub named_users: Vec<String>,
}

/// Where the host reads the CI definition for a change.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case", tag = "kind")]
pub enum CiSource {
    /// From the change's own branch, so a change can edit its own CI.
    Branch { path: String },
    /// From another project the change can't write to.
    External { project: String, path: String },
}

/// Merge rules that apply to every change.
#[derive(Debug, Clone, Serialize)]
pub struct MergeRules {
    /// A failed or missing pipeline blocks the merge.
    pub pipeline_must_succeed: bool,
    /// A skipped pipeline counts as passed.
    pub skipped_counts_as_success: bool,
    pub ci_source: CiSource,
}

/// How changes land on main (case 12, Jim 2026-11-28: every forge uses
/// the same squash-merge workflow).
#[derive(Debug, Clone, Serialize)]
pub struct MergePolicy {
    /// Every change is squashed to one commit; nobody can opt out.
    pub squash_required: bool,
    /// Merging can create a merge commit.
    pub merge_commits: bool,
    /// A change's commits can land one by one (rebase without squash).
    pub unsquashed_allowed: bool,
    /// The host's squash commit message setting, as the host writes it.
    pub commit_format: Option<String>,
    /// Whether it gives `<title> (<host's change reference>)` with an
    /// empty body, the format GitHub uses (squash title PR_TITLE, message
    /// BLANK in infra/src/stacks/github.rs).
    pub commit_format_ok: bool,
}

/// Why a change can't merge right now, in neutral terms.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Blocker {
    /// Nothing blocks it: someone with merge rights could merge now.
    Mergeable,
    /// The host is still working it out, or CI is still running.
    Pending,
    /// CI must pass first.
    CiMustPass,
    /// An approval is missing.
    NotApproved,
    Other(String),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum RunStatus {
    Running,
    Success,
    Failed,
    Canceled,
    Skipped,
    Other(String),
}

impl RunStatus {
    pub fn finished(&self) -> bool {
        !matches!(self, Self::Running | Self::Other(_))
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct Job {
    pub id: u64,
    pub name: String,
    pub status: RunStatus,
}

/// A change request (GitLab MR, GitHub or Forgejo PR).
#[derive(Debug, Clone, Serialize)]
pub struct Change {
    pub id: u64,
    pub url: String,
    pub branch: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct ChangeState {
    pub head_sha: String,
    pub pipeline: Option<(u64, RunStatus)>,
    pub blocker: Blocker,
    /// Whether the agent's own token could merge it.
    pub agent_can_merge: bool,
}

/// Owner-only settings the report can point Jim to. Each adapter says
/// where the setting lives on its host.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Hint {
    ProtectMain,
    NoForcePush,
    OnlyOwnersMaintain,
    PipelinesMustSucceed,
    CentralCiConfig,
    RestrictPipelineVariables,
    SquashOnly,
    ApproveStanding,
}

pub trait Host {
    fn name(&self) -> &str;
    /// The git URL to clone and push, with no credentials in it.
    fn git_url(&self) -> String;
    /// The HTTP header git sends to authenticate (`http.extraHeader`).
    fn git_auth_header(&self) -> String;
    fn main_head(&mut self) -> Result<String>;
    fn protection(&mut self) -> Result<Protection>;
    fn members(&mut self) -> Result<Vec<Member>>;
    fn agent_role(&mut self) -> Result<Role>;
    fn merge_rules(&mut self) -> Result<MergeRules>;
    fn merge_policy(&mut self) -> Result<MergePolicy>;
    /// The CI file the host runs on main, if it has one.
    fn ci_on_main(&mut self, rules: &MergeRules) -> Result<Option<String>>;
    fn open_change(&mut self, branch: &str, title: &str, body: &str) -> Result<Change>;
    fn change_state(&mut self, change: &Change) -> Result<ChangeState>;
    fn jobs(&mut self, pipeline: u64) -> Result<Vec<Job>>;
    fn job_log(&mut self, job: u64) -> Result<String>;
    fn close_change(&mut self, change: &Change) -> Result<()>;
    /// An existing change by its number.
    fn get_change(&mut self, id: u64) -> Result<Change>;
    /// Approve a change as the agent (case 5: it must not count).
    fn approve_change(&mut self, change: &Change) -> Result<()>;
    /// Start a new pipeline on a branch, and return its id.
    fn run_pipeline(&mut self, branch: &str) -> Result<u64>;
    /// Starts a manual job (the gate job is manual: forge CI design, 2026-11-28).
    fn play_job(&mut self, job: u64) -> Result<()>;
    fn pipeline_status(&mut self, pipeline: u64) -> Result<RunStatus>;
    fn delete_branch(&mut self, branch: &str) -> Result<()>;
    /// The push option that sets a pipeline variable, if the host has one.
    fn push_variable_option(&self, name: &str, value: &str) -> Option<String>;
    /// Where the owner changes a setting, in a sentence.
    fn hint(&self, hint: Hint) -> String;
    /// Writes made so far in this run.
    fn writes(&self) -> &crate::http::Budget;
    fn spend(&mut self, what: &str) -> Result<()>;
}
