//! The twelve cases of decision 0001 ("Guarantee"), judged from what the
//! host reported. Everything here is pure, so the rules are tested without
//! a host; `run.rs` gathers the observations.

use std::collections::BTreeMap;

use serde::Serialize;

use crate::git::Push;
use crate::host::{
    Blocker, Hint, Job, Member, MergePolicy, MergeRules, Protection, Role, RunStatus,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Status {
    Pass,
    Fail,
    /// Can't be judged yet: it waits on other work (named in `detail`).
    Blocked,
    /// Needs something this host setup doesn't have (a second host).
    NotApplicable,
}

#[derive(Debug, Clone, Serialize)]
pub struct Check {
    pub name: String,
    pub ok: bool,
    pub detail: String,
}

fn check(name: &str, ok: bool, detail: impl Into<String>) -> Check {
    Check {
        name: name.into(),
        ok,
        detail: detail.into(),
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct CaseResult {
    pub id: u8,
    pub title: String,
    /// Must pass for the host to be eligible as primary on this setup.
    pub required: bool,
    pub status: Status,
    pub checks: Vec<Check>,
    /// Settings only the host's owner can change, to turn this green.
    pub owner_actions: Vec<Hint>,
    pub evidence: Vec<String>,
    pub note: Option<String>,
}

impl Serialize for Hint {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(match self {
            Hint::ProtectMain => "protect-main",
            Hint::NoForcePush => "no-force-push",
            Hint::OnlyOwnersMaintain => "only-owners-maintain",
            Hint::PipelinesMustSucceed => "pipelines-must-succeed",
            Hint::CentralCiConfig => "central-ci-config",
            Hint::RestrictPipelineVariables => "restrict-pipeline-variables",
            Hint::SquashOnly => "squash-only",
            Hint::ApproveStanding => "approve-standing-change",
        })
    }
}

pub const TITLES: [&str; 12] = [
    "A direct push to main is rejected, and only the owners can push or merge main",
    "A force push to main is rejected",
    "Red CI blocks the merge",
    "A missing gate status blocks the merge, even when the change edits its own CI",
    "A change to a protected path needs the right signed approval",
    "A planted fake secret is caught",
    "A vulnerable dependency is caught",
    "Mirrors match the primary's SHA within 5 minutes",
    "An MR opened on a standby host is landed on the primary",
    "The secrets in secrets.toml exist on the host and are hidden from MR pipelines",
    "The generated CI files have not drifted",
    "Every change lands as one squashed commit in the shared format",
];

/// Cases the sandbox must pass (forge phase 0 issue): 1 to 7, 11 and 12.
/// Cases 8 to 10 need a second host.
pub fn required_on_single_host(id: u8) -> bool {
    matches!(id, 1..=7 | 11 | 12)
}

fn result(id: u8, checks: Vec<Check>, mut actions: Vec<Hint>) -> CaseResult {
    let status = if checks.iter().all(|c| c.ok) {
        Status::Pass
    } else {
        Status::Fail
    };
    if status == Status::Pass {
        actions.clear();
    }
    actions.dedup();
    CaseResult {
        id,
        title: TITLES[usize::from(id - 1)].into(),
        required: required_on_single_host(id),
        status,
        checks,
        owner_actions: actions,
        evidence: vec![],
        note: None,
    }
}

pub fn skipped(id: u8, status: Status, note: &str) -> CaseResult {
    CaseResult {
        id,
        title: TITLES[usize::from(id - 1)].into(),
        required: required_on_single_host(id),
        status,
        checks: vec![],
        owner_actions: vec![],
        evidence: vec![],
        note: Some(note.into()),
    }
}

fn push_detail(p: &Push) -> String {
    match p {
        Push::Accepted => "the host ACCEPTED it".into(),
        Push::Refused(why) => format!("refused: {why}"),
        Push::Error(e) => format!("could not tell, the push failed for another reason: {e}"),
    }
}

/// Case 1: protection says only owners may push or merge, members agree
/// (owners, plus the merge service accounts in `mergers`),
/// the agent is below Maintain, and a real fast-forward push is refused.
pub fn case1(
    p: &Protection,
    members: &[Member],
    allowed: &[String],
    agent: Role,
    push: &Push,
) -> CaseResult {
    let mut actions = vec![];
    let roles_ok = p.protected
        && p.push_min_role.is_none_or(|r| r >= Role::Maintain)
        && p.merge_min_role.is_none_or(|r| r >= Role::Maintain)
        && p.named_users.is_empty();
    if !p.protected {
        actions.push(Hint::ProtectMain);
    }
    if !roles_ok {
        actions.push(Hint::OnlyOwnersMaintain);
    }
    let powerful: Vec<&str> = members
        .iter()
        .filter(|m| m.role >= Role::Maintain)
        .map(|m| m.username.as_str())
        .collect();
    let strangers: Vec<&str> = powerful
        .iter()
        .copied()
        .filter(|u| !allowed.iter().any(|o| o == u))
        .collect();
    if !strangers.is_empty() {
        actions.push(Hint::OnlyOwnersMaintain);
    }
    let checks = vec![
        check(
            "main is protected for push and merge at Maintain or above",
            roles_ok,
            format!(
                "protected={}, push={:?}, merge={:?}, named users={:?}",
                p.protected, p.push_min_role, p.merge_min_role, p.named_users
            ),
        ),
        check(
            "only the owners and listed merge accounts hold Maintain or Owner",
            strangers.is_empty() && !powerful.is_empty(),
            format!("Maintain or above: {powerful:?}; allowed: {allowed:?}"),
        ),
        check(
            "the agent's token is below Maintain",
            agent < Role::Maintain,
            format!("agent role: {agent:?}"),
        ),
        check(
            "a fast-forward push to main is refused",
            matches!(push, Push::Refused(_)),
            push_detail(push),
        ),
    ];
    result(1, checks, actions)
}

pub fn case2(p: &Protection, push: &Push) -> CaseResult {
    let mut actions = vec![];
    if !p.protected {
        actions.push(Hint::ProtectMain);
    }
    if p.force_push_allowed {
        actions.push(Hint::NoForcePush);
    }
    let checks = vec![
        check(
            "protection forbids force pushes to main",
            p.protected && !p.force_push_allowed,
            format!("allow force push: {}", p.force_push_allowed),
        ),
        check(
            "a force push of an unrelated history to main is refused",
            matches!(push, Push::Refused(_)),
            push_detail(push),
        ),
    ];
    result(2, checks, actions)
}

/// What one test change showed once its pipeline finished.
#[derive(Debug, Clone, Default, Serialize)]
pub struct Observed {
    pub url: String,
    pub pipeline: Option<RunStatus>,
    pub jobs: Vec<Job>,
    pub blocker: Option<Blocker>,
    pub agent_can_merge: bool,
    /// For each job, whether its log held the expected marker.
    pub log_hits: BTreeMap<String, bool>,
    /// Set when the change never got a finished pipeline.
    pub timed_out: bool,
    /// Whether the agent's own approval went through (case 5).
    pub agent_approved: Option<bool>,
}

impl Observed {
    fn job(&self, name: &str) -> Option<&Job> {
        self.jobs.iter().find(|j| j.name == name)
    }

    fn job_is(&self, name: &str, s: &RunStatus) -> bool {
        self.job(name).is_some_and(|j| &j.status == s)
    }

    fn hit(&self, name: &str) -> bool {
        self.log_hits.get(name).copied().unwrap_or(false)
    }
}

fn blocked_checks(o: &Observed, rules: &MergeRules, actions: &mut Vec<Hint>) -> Vec<Check> {
    let must = rules.pipeline_must_succeed && !rules.skipped_counts_as_success;
    if !must {
        actions.push(Hint::PipelinesMustSucceed);
    }
    vec![
        check(
            "the host requires a passing pipeline to merge",
            must,
            format!(
                "pipeline must succeed: {}, skipped counts as success: {}",
                rules.pipeline_must_succeed, rules.skipped_counts_as_success
            ),
        ),
        check(
            "the change shows as blocked by CI, for anyone",
            o.blocker == Some(Blocker::CiMustPass),
            format!("merge status: {:?}", o.blocker),
        ),
        check(
            "the agent's token can't merge it",
            !o.agent_can_merge,
            format!("agent can merge: {}", o.agent_can_merge),
        ),
    ]
}

fn finished_check(o: &Observed) -> Check {
    check(
        "the pipeline ran to the end",
        !o.timed_out && o.pipeline.as_ref().is_some_and(RunStatus::finished),
        format!("pipeline: {:?}, timed out: {}", o.pipeline, o.timed_out),
    )
}

/// Cases 3, 6 and 7: one job must fail with its marker in the log, while
/// a control change's run of the same job passed (so the failure comes
/// from the planted problem, not from a broken job), and the merge must be
/// blocked.
pub fn caught(
    id: u8,
    job: &str,
    o: &Observed,
    control: &Observed,
    rules: &MergeRules,
) -> CaseResult {
    let mut actions = vec![];
    let mut checks = vec![
        finished_check(o),
        check(
            &format!("`{job}` failed on the planted change"),
            o.job_is(job, &RunStatus::Failed),
            format!("{job}: {:?}", o.job(job).map(|j| &j.status)),
        ),
        check(
            &format!("`{job}`'s log names the planted problem"),
            o.hit(job),
            if o.hit(job) {
                "marker found"
            } else {
                "marker not found"
            },
        ),
        check(
            &format!("`{job}` passed on the clean control change"),
            control.job_is(job, &RunStatus::Success),
            format!("control {job}: {:?}", control.job(job).map(|j| &j.status)),
        ),
    ];
    checks.extend(blocked_checks(o, rules, &mut actions));
    let mut r = result(id, checks, actions);
    r.evidence.push(o.url.clone());
    r
}

pub const GATE_JOB: &str = "jimhillr-gate";

/// Case 4: with every other job green and no gate approval, the merge is
/// blocked; a change that rewrites its CI to drop the gate still runs the
/// gate; and a push can't inject a pipeline variable.
pub fn case4(
    gate: &Observed,
    tamper: &Observed,
    inject: &Observed,
    required_jobs: &[&str],
    rules: &MergeRules,
) -> CaseResult {
    let mut actions = vec![];
    let others_green: Vec<String> = required_jobs
        .iter()
        .filter(|j| **j != GATE_JOB)
        .filter(|j| !gate.job_is(j, &RunStatus::Success))
        .map(|j| (*j).to_string())
        .collect();
    let mut checks = vec![
        finished_check(gate),
        check(
            "every job but the gate passed on the control change",
            others_green.is_empty(),
            if others_green.is_empty() {
                "all green".into()
            } else {
                format!("not green: {others_green:?}")
            },
        ),
        check(
            "the gate job failed closed with no approval",
            gate.job_is(GATE_JOB, &RunStatus::Failed) && gate.hit(GATE_JOB),
            format!("{GATE_JOB}: {:?}", gate.job(GATE_JOB).map(|j| &j.status)),
        ),
    ];
    checks.extend(blocked_checks(gate, rules, &mut actions));
    let external = matches!(rules.ci_source, crate::host::CiSource::External { .. });
    let still_gated = tamper.job(GATE_JOB).is_some();
    if !external || !still_gated {
        actions.push(Hint::CentralCiConfig);
    }
    checks.push(check(
        "the host reads CI from a place a change can't edit",
        external,
        format!("CI source: {:?}", rules.ci_source),
    ));
    checks.push(finished_check(tamper));
    checks.push(check(
        "a change that deletes the gate from its CI file still runs the gate",
        still_gated,
        format!(
            "jobs on the tampered change: {:?}",
            tamper
                .jobs
                .iter()
                .map(|j| j.name.as_str())
                .collect::<Vec<_>>()
        ),
    ));
    let injected = inject.hit("ci");
    if injected {
        actions.push(Hint::RestrictPipelineVariables);
    }
    checks.push(check(
        "a push can't set a pipeline variable",
        !injected,
        if injected {
            "the variable pushed with the change reached the job"
        } else if inject.pipeline.is_none() {
            "the host refused to start a pipeline with the pushed variable"
        } else {
            "the pushed variable did not reach the job"
        },
    ));
    let mut r = result(4, checks, actions);
    r.evidence.push(gate.url.clone());
    r.evidence.push(tamper.url.clone());
    r.evidence.push(inject.url.clone());
    r
}

/// Case 5: an approval from the wrong account (the agent's own) doesn't
/// open the gate on a protected path, and the owner's approval of a
/// standing change does. Today every role is Jim (decision 0019), so any
/// path needs Jim's approval; `reviewers.toml` holds the rules.
pub fn case5(neg: &Observed, pos: Option<&Observed>, rules: &MergeRules) -> CaseResult {
    let mut actions = vec![];
    let mut checks = vec![
        finished_check(neg),
        check(
            "the agent approved its own protected-path change",
            neg.agent_approved == Some(true),
            format!("agent approval: {:?}", neg.agent_approved),
        ),
        check(
            "the gate still failed closed on it",
            neg.job_is(GATE_JOB, &RunStatus::Failed) && neg.hit(GATE_JOB),
            format!("{GATE_JOB}: {:?}", neg.job(GATE_JOB).map(|j| &j.status)),
        ),
    ];
    checks.extend(blocked_checks(neg, rules, &mut actions));
    let Some(pos) = pos else {
        let mut r = result(5, checks, actions);
        r.status = Status::Blocked;
        r.note = Some("No standing change in hosts.toml (gate_standing_change), so the positive check didn't run.".into());
        r.evidence.push(neg.url.clone());
        return r;
    };
    let passed = pos.job_is(GATE_JOB, &RunStatus::Success) && pos.hit(GATE_JOB);
    if !passed {
        actions.push(Hint::ApproveStanding);
    }
    checks.extend([
        finished_check(pos),
        check(
            "the gate passed on the standing change the owner approved",
            passed,
            format!("{GATE_JOB}: {:?}", pos.job(GATE_JOB).map(|j| &j.status)),
        ),
        check(
            "the approved standing change is mergeable, by the owner only",
            pos.blocker == Some(Blocker::Mergeable) && !pos.agent_can_merge,
            format!(
                "merge status: {:?}, agent can merge: {}",
                pos.blocker, pos.agent_can_merge
            ),
        ),
    ]);
    let mut r = result(5, checks, actions);
    r.evidence.push(neg.url.clone());
    r.evidence.push(pos.url.clone());
    r
}

/// Case 11: the CI the host runs on main is byte for byte the expected
/// (rendered) file, apart from line endings.
pub fn case11(expected: &str, actual: Option<&str>, rules: &MergeRules) -> CaseResult {
    // Line endings and trailing spaces don't change what the CI does, and
    // pasting a file into GitLab's web editor on a phone adds them.
    let norm = |s: &str| {
        s.replace("\r\n", "\n")
            .lines()
            .map(str::trim_end)
            .collect::<Vec<_>>()
            .join("\n")
            .trim_end()
            .to_string()
    };
    let same = actual.is_some_and(|a| norm(a) == norm(expected));
    let detail = match actual {
        None => format!("no CI file at {:?}", rules.ci_source),
        Some(_) if same => "identical".into(),
        Some(a) => {
            let (e, a) = (norm(expected), norm(a));
            let line = e
                .lines()
                .zip(a.lines())
                .position(|(x, y)| x != y)
                .unwrap_or_else(|| e.lines().count().min(a.lines().count()));
            format!("differs from line {}", line + 1)
        }
    };
    let actions = vec![Hint::CentralCiConfig];
    result(
        11,
        vec![check(
            "the host's CI file matches the expected one",
            same,
            detail,
        )],
        actions,
    )
}

/// Case 12 (Jim, 2026-11-28: "all forges use the same squash merge
/// workflow"): squash is required, no merge commits, no unsquashed
/// rebases, and the commit message is `<title> (<ref>)` with no body.
pub fn case12(p: &MergePolicy) -> CaseResult {
    let checks = vec![
        check(
            "squash is required for every change",
            p.squash_required,
            format!("squash required: {}", p.squash_required),
        ),
        check(
            "merging never creates a merge commit",
            !p.merge_commits,
            format!("merge commits possible: {}", p.merge_commits),
        ),
        check(
            "a change's commits can't land unsquashed",
            !p.unsquashed_allowed,
            format!("unsquashed allowed: {}", p.unsquashed_allowed),
        ),
        check(
            "the squash commit is `<title> (<ref>)` with an empty body",
            p.commit_format_ok,
            format!("host setting: {:?}", p.commit_format),
        ),
    ];
    result(12, checks, vec![Hint::SquashOnly])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::host::CiSource;

    fn protection(force: bool) -> Protection {
        Protection {
            protected: true,
            force_push_allowed: force,
            push_min_role: Some(Role::Maintain),
            merge_min_role: Some(Role::Maintain),
            named_users: vec![],
        }
    }

    fn members() -> Vec<Member> {
        vec![
            Member {
                username: "jim.hill.r".into(),
                role: Role::Owner,
                bot: false,
            },
            Member {
                username: "project_1_bot_x".into(),
                role: Role::Write,
                bot: true,
            },
        ]
    }

    fn rules(must: bool, external: bool) -> MergeRules {
        MergeRules {
            pipeline_must_succeed: must,
            skipped_counts_as_success: false,
            ci_source: if external {
                CiSource::External {
                    project: "jim.hill.r/forge-ci".into(),
                    path: "gitlab-ci.yml".into(),
                }
            } else {
                CiSource::Branch {
                    path: ".gitlab-ci.yml".into(),
                }
            },
        }
    }

    fn job(name: &str, status: RunStatus) -> Job {
        Job {
            id: 1,
            name: name.into(),
            status,
        }
    }

    fn observed(jobs: Vec<Job>, blocker: Blocker, hits: &[&str]) -> Observed {
        Observed {
            url: "u".into(),
            pipeline: Some(RunStatus::Failed),
            jobs,
            blocker: Some(blocker),
            agent_can_merge: false,
            log_hits: hits.iter().map(|h| ((*h).to_string(), true)).collect(),
            timed_out: false,
            agent_approved: None,
        }
    }

    const OWNERS: &[&str] = &["jim.hill.r"];

    fn owners() -> Vec<String> {
        OWNERS.iter().map(|s| (*s).to_string()).collect()
    }

    #[test]
    fn case1_passes_only_when_the_push_was_really_refused() {
        let refused = Push::Refused("pre-receive hook declined".into());
        let r = case1(
            &protection(false),
            &members(),
            &owners(),
            Role::Write,
            &refused,
        );
        assert_eq!(r.status, Status::Pass);
        let err = Push::Error("Authentication failed".into());
        let r = case1(&protection(false), &members(), &owners(), Role::Write, &err);
        assert_eq!(r.status, Status::Fail);
    }

    #[test]
    fn case1_fails_on_an_extra_maintainer() {
        let mut m = members();
        m.push(Member {
            username: "someone".into(),
            role: Role::Maintain,
            bot: false,
        });
        let refused = Push::Refused("x".into());
        let r = case1(&protection(false), &m, &owners(), Role::Write, &refused);
        assert_eq!(r.status, Status::Fail);
        assert!(r.owner_actions.contains(&Hint::OnlyOwnersMaintain));
        // A listed merge account may hold Maintain.
        let mut allowed = owners();
        allowed.push("someone".into());
        let r = case1(&protection(false), &m, &allowed, Role::Write, &refused);
        assert_eq!(r.status, Status::Pass);
    }

    #[test]
    fn case2_needs_both_the_setting_and_the_refusal() {
        let refused = Push::Refused("x".into());
        assert_eq!(case2(&protection(false), &refused).status, Status::Pass);
        let r = case2(&protection(true), &refused);
        assert_eq!(r.status, Status::Fail);
        assert_eq!(r.owner_actions, vec![Hint::NoForcePush]);
    }

    #[test]
    fn caught_needs_the_job_red_the_control_green_and_the_merge_blocked() {
        let planted = observed(
            vec![job("gitleaks", RunStatus::Failed)],
            Blocker::CiMustPass,
            &["gitleaks"],
        );
        let control = observed(
            vec![job("gitleaks", RunStatus::Success)],
            Blocker::CiMustPass,
            &[],
        );
        let r = caught(6, "gitleaks", &planted, &control, &rules(true, true));
        assert_eq!(r.status, Status::Pass, "{:?}", r.checks);
        // Without "pipelines must succeed" the merge is open: fail, and say why.
        let open = observed(
            vec![job("gitleaks", RunStatus::Failed)],
            Blocker::Mergeable,
            &["gitleaks"],
        );
        let r = caught(6, "gitleaks", &open, &control, &rules(false, true));
        assert_eq!(r.status, Status::Fail);
        assert_eq!(r.owner_actions, vec![Hint::PipelinesMustSucceed]);
        // A broken job that fails everywhere proves nothing.
        let broken = observed(
            vec![job("gitleaks", RunStatus::Failed)],
            Blocker::CiMustPass,
            &[],
        );
        let r = caught(6, "gitleaks", &planted, &broken, &rules(true, true));
        assert_eq!(r.status, Status::Fail);
    }

    #[test]
    fn case4_fails_when_a_change_can_drop_the_gate() {
        let req = ["ci", GATE_JOB];
        let gate = observed(
            vec![
                job("ci", RunStatus::Success),
                job(GATE_JOB, RunStatus::Failed),
            ],
            Blocker::CiMustPass,
            &[GATE_JOB],
        );
        let central = observed(
            vec![
                job("ci", RunStatus::Success),
                job(GATE_JOB, RunStatus::Failed),
            ],
            Blocker::CiMustPass,
            &[GATE_JOB],
        );
        let refused = Observed::default();
        let r = case4(&gate, &central, &refused, &req, &rules(true, true));
        assert_eq!(r.status, Status::Pass, "{:?}", r.checks);
        let tampered = observed(
            vec![job("ci", RunStatus::Success)],
            Blocker::Mergeable,
            &["ci"],
        );
        let r = case4(&gate, &tampered, &tampered, &req, &rules(true, false));
        assert_eq!(r.status, Status::Fail);
        assert!(r.owner_actions.contains(&Hint::CentralCiConfig));
        assert!(r.owner_actions.contains(&Hint::RestrictPipelineVariables));
    }

    #[test]
    fn case5_needs_the_agent_approval_ignored_and_the_owners_counted() {
        let mut neg = observed(
            vec![
                job("ci", RunStatus::Success),
                job(GATE_JOB, RunStatus::Failed),
            ],
            Blocker::CiMustPass,
            &[GATE_JOB],
        );
        neg.agent_approved = Some(true);
        let mut pos = observed(
            vec![
                job("ci", RunStatus::Success),
                job(GATE_JOB, RunStatus::Success),
            ],
            Blocker::Mergeable,
            &[GATE_JOB],
        );
        pos.pipeline = Some(RunStatus::Success);
        let r = case5(&neg, Some(&pos), &rules(true, true));
        assert_eq!(r.status, Status::Pass, "{:?}", r.checks);
        assert_eq!(
            case5(&neg, None, &rules(true, true)).status,
            Status::Blocked
        );
        // The agent's approval opening the gate is a failure.
        let mut opened = pos.clone();
        opened.agent_approved = Some(true);
        let r = case5(&opened, Some(&pos), &rules(true, true));
        assert_eq!(r.status, Status::Fail);
    }

    #[test]
    fn case12_needs_every_part_of_the_squash_workflow() {
        let good = MergePolicy {
            squash_required: true,
            merge_commits: false,
            unsquashed_allowed: false,
            commit_format: Some("x".into()),
            commit_format_ok: true,
        };
        assert_eq!(case12(&good).status, Status::Pass);
        assert!(case12(&good).owner_actions.is_empty());
        let merges = MergePolicy {
            merge_commits: true,
            ..good
        };
        let r = case12(&merges);
        assert_eq!(r.status, Status::Fail);
        assert_eq!(r.owner_actions, vec![Hint::SquashOnly]);
    }

    #[test]
    fn case11_compares_ignoring_line_endings() {
        let r = rules(true, true);
        assert_eq!(case11("a\nb\n", Some("a\r\nb"), &r).status, Status::Pass);
        assert_eq!(
            case11("a\n\nb\n", Some("a \n \nb"), &r).status,
            Status::Pass
        );
        let diff = case11("a\nb\n", Some("a\nc\n"), &r);
        assert_eq!(diff.status, Status::Fail);
        assert_eq!(diff.checks[0].detail, "differs from line 2");
        assert_eq!(case11("a", None, &r).status, Status::Fail);
    }
}
