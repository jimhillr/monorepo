//! What the merger does with one merge request. Pure, so `cargo test`
//! checks it natively (forge/docs/plans/2026-11-gate-merges-on-approval.md).
//!
//! Who may approve is decided by the gate's rules (forge/ci/gate, with
//! standards/reviewers.toml from main), which the merger now runs itself
//! (`gate_rules`), so the gate costs no CI minutes. The merger: rebases an
//! MR that is behind main, and merges when GitLab says the MR is mergeable,
//! the checks passed on the head commit and the gate's rules pass. While
//! the bootstrap still has the `jimhillr-gate` CI job, that job must pass
//! too: the merger starts it only once the rules already pass.

use ci_gate::policy::Policy;
use serde::Deserialize;
use serde_json::Value;

/// The gate rules' verdict for one MR: the pass message, or why not.
pub type Verdict = Result<String, String>;

#[derive(Debug, Clone, Deserialize)]
pub struct Mr {
    pub iid: u64,
    pub sha: String,
    pub draft: bool,
    pub target_branch: String,
    pub detailed_merge_status: String,
    #[serde(default)]
    pub has_conflicts: bool,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub web_url: String,
    /// GitLab's last rebase or merge failure, e.g. "Rebase failed: ...".
    #[serde(default)]
    pub merge_error: Option<String>,
    #[serde(default)]
    pub labels: Vec<String>,
}

/// Label that moves an MR to the front of the rebase queue, e.g. when other
/// work waits on it. Without it the queue is oldest first.
pub const MERGE_NEXT: &str = "merge-next";

/// The order the rebase step tries MRs that are behind main.
pub fn rebase_key(mr: &Mr) -> (bool, u64) {
    (!mr.labels.iter().any(|l| l == MERGE_NEXT), mr.iid)
}

#[derive(Debug, Clone, Deserialize)]
pub struct Job {
    pub id: u64,
    pub name: String,
    pub status: String,
    #[serde(default)]
    pub finished_at: Option<String>,
    pub pipeline: JobPipeline,
}

#[derive(Debug, Clone, Deserialize)]
pub struct JobPipeline {
    pub sha: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Note {
    pub system: bool,
    pub body: String,
    pub created_at: String,
    pub author: Author,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Author {
    pub username: String,
    #[serde(default)]
    pub name: String,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Action {
    /// Nothing to do this round, with the reason for the log.
    Wait(String),
    Rebase,
    /// Play (manual) or retry (failed) the gate job.
    RunGate {
        job: u64,
        retry: bool,
    },
    Merge {
        sha: String,
    },
}

pub const GATE: &str = "jimhillr-gate";
const APPROVED: &str = "approved this merge request";
const UNAPPROVED: &str = "unapproved this merge request";

/// Machine accounts never count (standards/reviewers.toml `never`, and
/// every GitHub App's `NAME[bot]`).
pub fn is_machine(login: &str) -> bool {
    matches!(
        login,
        "jimhillr-agt"
            | "jimhillr-agt-app"
            | "jimhillr-reviewer"
            | "jimhillr-reviewer-app"
            | "jimhillr-gate"
    ) || login.ends_with("[bot]")
        || login.starts_with("project_")
        || login.starts_with("group_")
}

/// The order one run reads MRs in. MRs that can merge or are on their way
/// come first, then MRs that are behind main (they cost no calls until the
/// rebase step), then MRs whose status GitLab is still checking. Those last
/// start at a different MR each run (`turn`), so a long list still gets read
/// within a few runs.
pub fn order(mut mrs: Vec<Mr>, turn: u64) -> Vec<Mr> {
    let rank = |m: &Mr| match m.detailed_merge_status.as_str() {
        "mergeable" => 0,
        "ci_must_pass" | "ci_still_running" => 1,
        "unchecked" | "checking" => 3,
        _ => 2,
    };
    mrs.sort_by_key(|m| (rank(m), m.iid));
    let start = mrs.iter().position(|m| rank(m) == 3).unwrap_or(mrs.len());
    let rest = mrs.len() - start;
    if rest > 1 {
        mrs[start..].rotate_left(usize::try_from(turn % rest as u64).unwrap_or_default());
    }
    mrs
}

/// First line of the note the merger leaves on an MR it cannot rebase.
pub const REBASE_FLAG: &str = "jimhillr-merger: cannot rebase this MR";

/// Why GitLab cannot rebase an MR for us, if it cannot: conflicts, or its
/// last rebase failed. Such an MR is skipped so it never blocks the queue;
/// it leaves the list once its owner rebases or merges main in.
pub fn rebase_blocked(has_conflicts: bool, merge_error: Option<&str>) -> Option<String> {
    if has_conflicts {
        return Some("conflicts with main".into());
    }
    match merge_error {
        Some(e) if e.contains("Rebase failed") => Some(e.trim().to_string()),
        _ => None,
    }
}

/// Step one, from the MR list alone: is there anything to look at?
pub fn triage(mr: &Mr) -> Option<Action> {
    if mr.target_branch != "main" {
        return Some(Action::Wait("not into main".into()));
    }
    if mr.draft {
        return Some(Action::Wait("draft".into()));
    }
    if mr.has_conflicts {
        return Some(Action::Wait(
            "conflicts: the owning agent resolves them".into(),
        ));
    }
    match mr.detailed_merge_status.as_str() {
        "need_rebase" => Some(Action::Rebase),
        // The MR list reports "unchecked" until GitLab rechecks; the single-MR
        // read in step two gets the real status.
        "mergeable" | "ci_must_pass" | "ci_still_running" | "unchecked" | "checking" => None,
        other => Some(Action::Wait(format!("GitLab says {other}"))),
    }
}

/// Step two, with the head pipeline's gate job (gone once the bootstrap
/// drops it), whether its checks passed on the head, the MR's notes and the
/// gate rules' verdict.
pub fn decide(
    mr: &Mr,
    gate: Option<&Job>,
    checks_ok: bool,
    notes: &[Note],
    rules: &Verdict,
) -> Action {
    let Some(gate) = gate else {
        // No CI gate job: the rules are the gate.
        if !checks_ok {
            return Action::Wait("checks not green on the head yet".into());
        }
        return match rules {
            Err(why) => Action::Wait(format!("gate: {why}")),
            Ok(_) if mr.detailed_merge_status == "mergeable" => Action::Merge {
                sha: mr.sha.clone(),
            },
            Ok(_) => Action::Wait(format!(
                "gate passed; GitLab says {}",
                mr.detailed_merge_status
            )),
        };
    };
    if gate.pipeline.sha != mr.sha {
        return Action::Wait("head pipeline is for an older commit".into());
    }
    let last_human = |body: &str| {
        notes
            .iter()
            .filter(|n| n.system && n.body == body && !is_machine(&n.author.username))
            .map(|n| n.created_at.as_str())
            .max()
    };
    let approved = last_human(APPROVED);
    let unapproved = last_human(UNAPPROVED);
    match gate.status.as_str() {
        "success" => {
            let finished = gate.finished_at.as_deref().unwrap_or("");
            if unapproved.is_some_and(|u| u > finished) {
                // Someone took an approval back after the gate passed: let the gate decide again.
                return Action::RunGate {
                    job: gate.id,
                    retry: true,
                };
            }
            if let Err(why) = rules {
                return Action::Wait(format!("gate: {why}"));
            }
            if mr.detailed_merge_status == "mergeable" {
                Action::Merge {
                    sha: mr.sha.clone(),
                }
            } else {
                Action::Wait(format!(
                    "gate passed; GitLab says {}",
                    mr.detailed_merge_status
                ))
            }
        }
        "manual" | "failed" => {
            if !checks_ok {
                return Action::Wait("checks not green yet".into());
            }
            let since = if gate.status == "failed" {
                gate.finished_at.as_deref().unwrap_or("")
            } else {
                ""
            };
            match approved {
                // Spend CI minutes on the job only when it will pass.
                Some(a) if a > since => match rules {
                    Ok(_) => Action::RunGate {
                        job: gate.id,
                        retry: gate.status == "failed",
                    },
                    Err(why) => Action::Wait(format!("gate: {why}")),
                },
                _ => Action::Wait("waiting for an approval".into()),
            }
        }
        other => Action::Wait(format!("gate is {other}")),
    }
}

/// Collaborators, the newest version and its diff, as `gate_rules` needs.
pub struct GateInputs<'a> {
    /// The single-MR read (`merge_requests/:iid`).
    pub mr: &'a Value,
    pub versions: &'a [Value],
    pub version: &'a Value,
    pub notes: &'a [Value],
    pub members: &'a [Value],
    /// The project's root namespace when it is a person: they hold every role.
    pub owner: Option<&'a str>,
}

/// The gate's verdict on the MR's head, by the same rules as the
/// `jimhillr-gate` CLI (forge/ci/gate). Fails closed.
pub fn gate_rules(policy: &Policy, sha: &str, i: &GateInputs) -> Verdict {
    ci_gate::gitlab::decide(
        policy,
        sha,
        std::slice::from_ref(i.mr),
        i.versions,
        i.version,
        i.notes,
        i.owner,
        &ci_gate::gitlab::collaborators(i.members),
    )
    .map_err(|e| e.0)
}

/// The humans whose approval stands: each one's latest approval, unless
/// they unapproved after it. Oldest first, as (name, username, at).
pub fn standing_approvals(notes: &[Note]) -> Vec<(String, String, String)> {
    let mut latest: Vec<&Note> = Vec::new();
    for n in notes
        .iter()
        .filter(|n| n.system && (n.body == APPROVED || n.body == UNAPPROVED))
        .filter(|n| !is_machine(&n.author.username))
    {
        match latest
            .iter_mut()
            .find(|l| l.author.username == n.author.username)
        {
            Some(l) if l.created_at < n.created_at => *l = n,
            Some(_) => {}
            None => latest.push(n),
        }
    }
    let mut out: Vec<_> = latest
        .into_iter()
        .filter(|n| n.body == APPROVED)
        .map(|n| {
            (
                n.author.name.clone(),
                n.author.username.clone(),
                n.created_at.clone(),
            )
        })
        .collect();
    out.sort_by(|a, b| a.2.cmp(&b.2));
    out
}

/// One line for a trailer value: no newlines, trimmed.
fn one_line(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The squash commit message for a GitLab MR: see `audit_message`.
pub fn squash_message(
    mr: &Mr,
    approvals: &[(String, String, String)],
    gate_job: Option<u64>,
    gate_verdict: Option<&str>,
    commit_messages: &[String],
) -> String {
    let run = match gate_job {
        Some(job) => format!("Gate-job: {job} on {}", mr.sha),
        None => format!("Gate-run: forge merger on {}", mr.sha),
    };
    audit_message(
        &mr.title,
        &format!("!{}", mr.iid),
        &mr.web_url,
        "gitlab",
        approvals,
        gate_verdict,
        &run,
        commit_messages,
    )
}

/// A squash commit message on any host: the title in decision 0001 point
/// 7's format, then the audit record as git trailers, so who approved what
/// stays in the history on every host after any host goes away.
#[allow(clippy::too_many_arguments)]
pub fn audit_message(
    title: &str,
    reference: &str,
    url: &str,
    host: &str,
    approvals: &[(String, String, String)],
    gate_verdict: Option<&str>,
    run: &str,
    commit_messages: &[String],
) -> String {
    let mut t = vec![format!("Merge-request: {}", one_line(url))];
    for (name, user, at) in approvals {
        let name = if name.is_empty() { user } else { name };
        t.push(format!(
            "Approved-by: {} <{host}:{}> at {}",
            one_line(name),
            one_line(user),
            one_line(at)
        ));
    }
    if let Some(v) = gate_verdict {
        t.push(format!("Gate: {}", one_line(v)));
    }
    t.push(one_line(run));
    let mut co: Vec<String> = Vec::new();
    for line in commit_messages.iter().flat_map(|m| m.lines()) {
        let l = line.trim();
        if l.len() > 15 && l.is_char_boundary(15) && l[..15].eq_ignore_ascii_case("co-authored-by:")
        {
            let who = format!("Co-authored-by: {}", one_line(&l[15..]));
            if !co.contains(&who) {
                co.push(who);
            }
        }
    }
    t.extend(co);
    format!("{} ({reference})\n\n{}\n", one_line(title), t.join("\n"))
}

/// Interim while GitLab CI minutes are short (Jim, 2026-11-29): GitHub
/// Actions runs CI on a draft GitHub PR of the same branch, and green check
/// runs there count as the MR's checks. Which commits count: the MR's head,
/// then each earlier head GitLab showed with the same change (patch id),
/// newest first, as the gate carries approvals. That covers the merger's
/// own GitLab rebase, which GitHub never sees. At most `max` commits.
pub fn github_ci_heads(versions: &[Value], sha: &str, max: usize) -> Vec<String> {
    let s = |v: &Value, k: &str| v.get(k).and_then(Value::as_str).map(str::to_string);
    let mut vs: Vec<&Value> = versions.iter().collect();
    vs.sort_by_key(|v| std::cmp::Reverse(s(v, "created_at").unwrap_or_default()));
    let Some(idx) = vs
        .iter()
        .position(|v| s(v, "head_commit_sha").as_deref() == Some(sha))
    else {
        return vec![sha.to_string()];
    };
    let pid = s(vs[idx], "patch_id_sha");
    let mut out = vec![sha.to_string()];
    for v in &vs[idx + 1..] {
        if out.len() >= max || pid.is_none() || s(v, "patch_id_sha") != pid {
            break;
        }
        if let Some(h) = s(v, "head_commit_sha").filter(|h| !out.contains(h)) {
            out.push(h);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn github_ci_counts_earlier_heads_with_the_same_patch() {
        let v = |h: &str, p: &str, t: &str| serde_json::json!({"head_commit_sha": h, "patch_id_sha": p, "created_at": t});
        let versions = [
            v("old", "p0", "2026-11-29T10:00:00Z"),
            v("pushed", "p1", "2026-11-29T11:00:00Z"),
            v("rebased", "p1", "2026-11-29T12:00:00Z"),
        ];
        assert_eq!(
            github_ci_heads(&versions, "rebased", 3),
            ["rebased", "pushed"]
        );
        assert_eq!(github_ci_heads(&versions, "rebased", 1), ["rebased"]);
        assert_eq!(github_ci_heads(&versions, "old", 3), ["old"]);
        assert_eq!(github_ci_heads(&versions, "unknown", 3), ["unknown"]);
    }

    #[test]
    fn order_reads_ready_mrs_first_and_rotates_unchecked() {
        let m = |iid, s: &str| Mr { iid, ..mr(s) };
        let got: Vec<u64> = order(
            vec![
                m(1, "unchecked"),
                m(2, "need_rebase"),
                m(3, "unchecked"),
                m(4, "mergeable"),
                m(5, "ci_still_running"),
                m(6, "checking"),
            ],
            1,
        )
        .iter()
        .map(|m| m.iid)
        .collect();
        assert_eq!(got, vec![4, 5, 2, 3, 6, 1]);
    }

    #[test]
    fn merge_next_label_jumps_the_rebase_queue() {
        let mut v = [
            Mr {
                iid: 14,
                ..mr("need_rebase")
            },
            Mr {
                iid: 72,
                labels: vec![MERGE_NEXT.into()],
                ..mr("need_rebase")
            },
            Mr {
                iid: 24,
                ..mr("need_rebase")
            },
        ];
        v.sort_by_key(rebase_key);
        let got: Vec<u64> = v.iter().map(|m| m.iid).collect();
        assert_eq!(got, vec![72, 14, 24]);
    }

    #[test]
    fn failed_rebase_is_skipped() {
        assert_eq!(rebase_blocked(false, None), None);
        assert_eq!(rebase_blocked(false, Some("Merge failed: x")), None);
        assert_eq!(
            rebase_blocked(true, None),
            Some("conflicts with main".into())
        );
        assert_eq!(
            rebase_blocked(
                false,
                Some(
                    "Rebase failed: Rebase locally, resolve all conflicts, then push the branch. "
                )
            ),
            Some(
                "Rebase failed: Rebase locally, resolve all conflicts, then push the branch."
                    .into()
            )
        );
    }

    fn mr(status: &str) -> Mr {
        Mr {
            iid: 7,
            sha: "abc".into(),
            draft: false,
            target_branch: "main".into(),
            detailed_merge_status: status.into(),
            has_conflicts: false,
            title: "Fix it".into(),
            web_url: "https://gitlab.com/x/-/merge_requests/7".into(),
            merge_error: None,
            labels: Vec::new(),
        }
    }

    fn gate(status: &str, finished: Option<&str>) -> Job {
        Job {
            id: 9,
            name: GATE.into(),
            status: status.into(),
            finished_at: finished.map(Into::into),
            pipeline: JobPipeline { sha: "abc".into() },
        }
    }

    fn note(who: &str, body: &str, at: &str) -> Note {
        Note {
            system: true,
            body: body.into(),
            created_at: at.into(),
            author: Author {
                username: who.into(),
                name: String::new(),
            },
        }
    }

    fn ok() -> Verdict {
        Ok("!7 approved after its head commit: jim.hill.r (change-reviewer for x)".into())
    }

    #[test]
    fn the_gate_rules_hold_back_the_ci_job_and_the_merge() {
        let n = [note("jim.hill.r", APPROVED, "2026-11-29T02:00:00Z")];
        let no: Verdict = Err("!7 still needs an approval".into());
        assert!(matches!(
            decide(
                &mr("ci_must_pass"),
                Some(&gate("manual", None)),
                true,
                &n,
                &no
            ),
            Action::Wait(_)
        ));
        let g = gate("success", Some("2026-11-29T02:01:00Z"));
        assert!(matches!(
            decide(&mr("mergeable"), Some(&g), true, &n, &no),
            Action::Wait(_)
        ));
    }

    #[test]
    fn without_a_ci_gate_job_the_rules_are_the_gate() {
        assert_eq!(
            decide(&mr("mergeable"), None, true, &[], &ok()),
            Action::Merge { sha: "abc".into() }
        );
        let no: Verdict = Err("needs Jim".into());
        for (status, checks, rules) in [
            ("mergeable", true, &no),
            ("mergeable", false, &ok()),
            ("ci_still_running", true, &ok()),
        ] {
            assert!(matches!(
                decide(&mr(status), None, checks, &[], rules),
                Action::Wait(_)
            ));
        }
    }

    #[test]
    fn the_rules_run_on_the_real_policy() {
        let mut policy = Policy::parse(include_str!("../../../standards/reviewers.toml"))
            .unwrap_or_else(|e| panic!("{e}"));
        // The Worker reads each project's docs/project.toml from main.
        policy
            .load_project_files(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."))
            .unwrap_or_else(|e| panic!("{e}"));
        let mr = serde_json::json!({"iid": 7, "state": "opened", "target_branch": "main",
            "sha": "abc", "author": {"username": "project_1_bot_x"}});
        let versions = [serde_json::json!({"id": 1, "head_commit_sha": "abc",
            "created_at": "2026-11-29T01:00:00Z"})];
        let version = serde_json::json!({"real_size": "1",
            "diffs": [{"old_path": "forge/merger/src/lib.rs", "new_path": "forge/merger/src/lib.rs"}]});
        let approve = |who: &str| {
            serde_json::json!({"system": true, "body": APPROVED,
                "created_at": "2026-11-29T02:00:00Z", "author": {"username": who}})
        };
        let members =
            [serde_json::json!({"username": "pat", "access_level": 30, "state": "active"})];
        let run = |notes: &[Value]| {
            gate_rules(
                &policy,
                "abc",
                &GateInputs {
                    mr: &mr,
                    versions: &versions,
                    version: &version,
                    notes,
                    members: &members,
                    owner: Some("jim.hill.r"),
                },
            )
        };
        let pass = run(&[approve("jim.hill.r")]).unwrap_or_else(|e| panic!("{e}"));
        assert!(
            pass.starts_with("!7 approved after its head commit: jim.hill.r"),
            "{pass}"
        );
        // A collaborator can't approve forge, and machines never count.
        assert!(run(&[approve("pat")]).is_err());
        assert!(run(&[approve("jimhillr-agt-app[bot]"), approve("jimhillr-gate")]).is_err());
    }

    #[test]
    fn triage_rebases_and_skips() {
        assert_eq!(triage(&mr("need_rebase")), Some(Action::Rebase));
        assert!(triage(&mr("mergeable")).is_none());
        assert!(triage(&mr("unchecked")).is_none());
        let mut d = mr("mergeable");
        d.draft = true;
        assert!(matches!(triage(&d), Some(Action::Wait(_))));
        let mut c = mr("need_rebase");
        c.has_conflicts = true;
        assert!(matches!(triage(&c), Some(Action::Wait(_))));
    }

    #[test]
    fn runs_the_gate_after_an_approval() {
        let n = [note("jim.hill.r", APPROVED, "2026-11-29T02:00:00Z")];
        assert_eq!(
            decide(
                &mr("ci_must_pass"),
                Some(&gate("manual", None)),
                true,
                &n,
                &ok()
            ),
            Action::RunGate {
                job: 9,
                retry: false
            }
        );
    }

    #[test]
    fn waits_for_checks_and_approval() {
        let n = [note("jim.hill.r", APPROVED, "2026-11-29T02:00:00Z")];
        assert!(matches!(
            decide(
                &mr("ci_must_pass"),
                Some(&gate("manual", None)),
                false,
                &n,
                &ok()
            ),
            Action::Wait(_)
        ));
        assert!(matches!(
            decide(
                &mr("ci_must_pass"),
                Some(&gate("manual", None)),
                true,
                &[],
                &ok()
            ),
            Action::Wait(_)
        ));
    }

    #[test]
    fn retries_a_failed_gate_only_after_a_newer_approval() {
        let old = [note("jim.hill.r", APPROVED, "2026-11-29T01:00:00Z")];
        let g = gate("failed", Some("2026-11-29T01:30:00Z"));
        assert!(matches!(
            decide(&mr("ci_must_pass"), Some(&g), true, &old, &ok()),
            Action::Wait(_)
        ));
        let new = [note("jim.hill.r", APPROVED, "2026-11-29T02:00:00Z")];
        assert_eq!(
            decide(&mr("ci_must_pass"), Some(&g), true, &new, &ok()),
            Action::RunGate {
                job: 9,
                retry: true
            }
        );
    }

    #[test]
    fn machine_approvals_never_start_the_gate() {
        let n = [note("project_1_bot_x", APPROVED, "2026-11-29T02:00:00Z")];
        assert!(matches!(
            decide(
                &mr("ci_must_pass"),
                Some(&gate("manual", None)),
                true,
                &n,
                &ok()
            ),
            Action::Wait(_)
        ));
    }

    #[test]
    fn merges_only_when_mergeable_and_gate_passed_on_head() {
        let g = gate("success", Some("2026-11-29T02:01:00Z"));
        assert_eq!(
            decide(&mr("mergeable"), Some(&g), true, &[], &ok()),
            Action::Merge { sha: "abc".into() }
        );
        assert!(matches!(
            decide(&mr("ci_still_running"), Some(&g), true, &[], &ok()),
            Action::Wait(_)
        ));
        let mut old = g.clone();
        old.pipeline.sha = "old".into();
        assert!(matches!(
            decide(&mr("mergeable"), Some(&old), true, &[], &ok()),
            Action::Wait(_)
        ));
    }

    #[test]
    fn an_unapprove_after_the_gate_reruns_it() {
        let g = gate("success", Some("2026-11-29T02:01:00Z"));
        let n = [note("jim.hill.r", UNAPPROVED, "2026-11-29T02:05:00Z")];
        assert_eq!(
            decide(&mr("mergeable"), Some(&g), true, &n, &ok()),
            Action::RunGate {
                job: 9,
                retry: true
            }
        );
    }

    #[test]
    fn approvals_drop_unapproved_and_machines() {
        let n = [
            note("jim.hill.r", APPROVED, "2026-11-29T01:00:00Z"),
            note("ann", APPROVED, "2026-11-29T01:10:00Z"),
            note("ann", UNAPPROVED, "2026-11-29T01:20:00Z"),
            note("project_1_bot_x", APPROVED, "2026-11-29T01:30:00Z"),
            note("jim.hill.r", APPROVED, "2026-11-29T02:00:00Z"),
        ];
        let a = standing_approvals(&n);
        assert_eq!(a.len(), 1);
        assert_eq!(a[0].1, "jim.hill.r");
        assert_eq!(a[0].2, "2026-11-29T02:00:00Z");
    }

    #[test]
    fn squash_message_carries_the_audit_record() {
        let a = vec![(
            "Jim Hill".to_string(),
            "jim.hill.r".to_string(),
            "2026-11-29T02:00:00Z".to_string(),
        )];
        let commits = vec![
            "one\n\nCo-Authored-By: Claude <noreply@anthropic.com>".to_string(),
            "two\n\nCo-authored-by: Claude <noreply@anthropic.com>".to_string(),
        ];
        let m = squash_message(
            &mr("mergeable"),
            &a,
            Some(9),
            Some("!7 approved after its head commit: jim.hill.r (change-reviewer for x)"),
            &commits,
        );
        assert_eq!(
            m,
            "Fix it (!7)\n\n\
             Merge-request: https://gitlab.com/x/-/merge_requests/7\n\
             Approved-by: Jim Hill <gitlab:jim.hill.r> at 2026-11-29T02:00:00Z\n\
             Gate: !7 approved after its head commit: jim.hill.r (change-reviewer for x)\n\
             Gate-job: 9 on abc\n\
             Co-authored-by: Claude <noreply@anthropic.com>\n"
        );
    }
}
