//! The relay's record of each `claude/*` branch's GitHub pull request, fed
//! by webhooks (forge issue `relay-change-status-from-webhooks`, written
//! after GitHub rate limited the relay on 2026-12-19). The forge merger
//! already receives the `jimhillr-gate` App's webhook; it forwards each
//! `pull_request` and `check_run` event for a `claude/*` branch here over a
//! service binding, as a small [`FeedEvent`]. `GET /changes/<branch>` and
//! `GET /changes/<branch>/checks` answer from the record while it is fresh
//! ([`FRESH_MS`]), and read GitHub only when it is missing or stale. A
//! GitHub read writes its answer back, so the next reads hit the record.
//!
//! Pure, so `cargo test` checks it; `glue_feed` keeps the records in the
//! `BUDGET` Durable Object named `changes`. Moves to `forge/relay` with the
//! rest of the relay (forge decision 0015, phase 2).

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::changes::{Change, Check, MAX_TITLE};
use crate::git_relay::branch_allowed;
use crate::routing::Forge;

/// How long a record answers reads after the last event or GitHub read
/// for its branch (the issue: "older than 10 minutes").
pub const FRESH_MS: u64 = 10 * 60 * 1000;
/// Head commits kept per branch, newest first: a check run for a new head
/// can arrive before the `synchronize` event that names it.
pub const MAX_HEADS: usize = 3;
/// Checks kept per head; GitHub's check-runs read asks for 100.
pub const MAX_CHECKS: usize = 100;
const MAX_TEXT: usize = 512;

/// One forwarded webhook, already cut down by the merger
/// (`forge/merger/src/relay_feed.rs`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum FeedEvent {
    /// A `pull_request` event: the PR as it is now.
    Change(FedChange),
    /// A `check_run` event: one check on one commit.
    Check(FedCheck),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FedChange {
    pub branch: String,
    pub number: u64,
    #[serde(default)]
    pub url: String,
    /// `open`, `closed` or `merged`.
    pub state: String,
    #[serde(default)]
    pub draft: bool,
    #[serde(default)]
    pub title: String,
    pub head_sha: String,
    #[serde(default)]
    pub node_id: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FedCheck {
    pub branch: String,
    pub head_sha: String,
    /// GitHub's check run id; a re-run gets a higher one.
    pub id: u64,
    pub name: String,
    pub status: String,
    #[serde(default)]
    pub conclusion: String,
    #[serde(default)]
    pub url: String,
}

impl FeedEvent {
    pub fn branch(&self) -> &str {
        match self {
            Self::Change(c) => &c.branch,
            Self::Check(c) => &c.branch,
        }
    }
}

/// One stored check: [`Check`] plus the run id that orders re-runs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StoredCheck {
    pub id: u64,
    pub name: String,
    pub status: String,
    pub conclusion: String,
    pub url: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Head {
    pub sha: String,
    pub checks: Vec<StoredCheck>,
}

/// What the relay knows about one branch's pull request.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Record {
    pub change: Option<FedChange>,
    /// Newest first, at most [`MAX_HEADS`].
    pub heads: Vec<Head>,
    /// When an event or a GitHub read last confirmed the record; 0 marks it
    /// stale (a push through the relay moved the branch).
    pub seen_ms: u64,
}

/// Reads a forwarded event, refusing anything but a `claude/*` branch and
/// cutting long text down.
pub fn parse_event(json: &str) -> Result<FeedEvent, String> {
    let mut ev: FeedEvent =
        serde_json::from_str(json).map_err(|e| format!("not a feed event: {e}"))?;
    if !branch_allowed(ev.branch()) {
        return Err(format!("not a claude/* branch: {:?}", ev.branch()));
    }
    match &mut ev {
        FeedEvent::Change(c) => {
            cut(&mut c.title, MAX_TITLE);
            cut(&mut c.url, MAX_TEXT);
        }
        FeedEvent::Check(c) => {
            cut(&mut c.name, MAX_TEXT);
            cut(&mut c.url, MAX_TEXT);
        }
    }
    Ok(ev)
}

fn cut(s: &mut String, max: usize) {
    if s.len() > max {
        let mut end = max;
        while !s.is_char_boundary(end) {
            end -= 1;
        }
        s.truncate(end);
    }
}

/// The record after one event.
pub fn apply(rec: Option<Record>, ev: FeedEvent, now_ms: u64) -> Record {
    let mut rec = rec.unwrap_or_default();
    match ev {
        FeedEvent::Change(c) => {
            head_mut(&mut rec, &c.head_sha);
            rec.change = Some(c);
            rec.seen_ms = now_ms;
        }
        FeedEvent::Check(c) => {
            let checks = &mut head_mut(&mut rec, &c.head_sha).checks;
            let stored = StoredCheck {
                id: c.id,
                name: c.name,
                status: c.status,
                conclusion: c.conclusion,
                url: c.url,
            };
            upsert(checks, stored);
            // A check run only keeps a fresh record fresh: after a push marks
            // it stale, a late run on the old head must not revive it before
            // the `synchronize` event names the new head.
            if rec.seen_ms > 0 {
                rec.seen_ms = now_ms;
            }
        }
    }
    rec
}

/// Keeps the newest run of each check name.
fn upsert(checks: &mut Vec<StoredCheck>, c: StoredCheck) {
    match checks.iter().position(|k| k.name == c.name) {
        Some(i) if checks[i].id <= c.id => checks[i] = c,
        Some(_) => {}
        None if checks.len() < MAX_CHECKS => checks.push(c),
        None => {}
    }
}

/// The entry for `sha`, made (as the newest) if missing; old heads fall off.
fn head_mut<'a>(rec: &'a mut Record, sha: &str) -> &'a mut Head {
    let at = match rec.heads.iter().position(|h| h.sha == sha) {
        Some(i) => i,
        None => {
            rec.heads.insert(
                0,
                Head {
                    sha: sha.to_string(),
                    checks: Vec::new(),
                },
            );
            rec.heads.truncate(MAX_HEADS);
            0
        }
    };
    &mut rec.heads[at]
}

/// Marks a record stale, keeping what it holds: the next read goes to
/// GitHub. The relay does this after a push moves the branch.
pub fn stale(rec: Option<Record>) -> Option<Record> {
    rec.map(|r| Record { seen_ms: 0, ..r })
}

/// A change read from GitHub, kept as the record's change.
pub fn seed_change(rec: Option<Record>, branch: &str, c: &Change, now_ms: u64) -> Option<Record> {
    if c.forge != Forge::GitHub {
        return rec;
    }
    let ev = FeedEvent::Change(FedChange {
        branch: branch.to_string(),
        number: c.number,
        url: c.url.clone(),
        state: c.state.clone(),
        draft: c.draft,
        title: c.title.clone(),
        head_sha: c.head_sha.clone(),
        node_id: c.node_id.clone(),
    });
    Some(apply(rec, ev, now_ms))
}

/// A GitHub `commits/<sha>/check-runs` answer, kept as that head's checks
/// (it is the full list, so it replaces what events left there).
pub fn seed_checks(rec: Option<Record>, sha: &str, answer: &Value, now_ms: u64) -> Option<Record> {
    let mut rec = rec?;
    let mut checks = Vec::new();
    for r in answer["check_runs"].as_array().into_iter().flatten() {
        let s = |k: &str| r[k].as_str().unwrap_or_default().to_string();
        upsert(
            &mut checks,
            StoredCheck {
                id: r["id"].as_u64().unwrap_or(0),
                name: s("name"),
                status: s("status"),
                conclusion: s("conclusion"),
                url: s("html_url"),
            },
        );
    }
    head_mut(&mut rec, sha).checks = checks;
    rec.seen_ms = now_ms;
    Some(rec)
}

fn fresh(rec: &Record, now_ms: u64) -> bool {
    rec.seen_ms > 0 && now_ms.saturating_sub(rec.seen_ms) < FRESH_MS
}

fn as_change(c: &FedChange) -> Change {
    Change {
        forge: Forge::GitHub,
        number: c.number,
        url: c.url.clone(),
        state: c.state.clone(),
        draft: c.draft,
        title: c.title.clone(),
        head_sha: c.head_sha.clone(),
        node_id: c.node_id.clone(),
    }
}

/// The change, if the record is fresh enough to answer `GET /changes/<b>`.
pub fn cached_change(rec: Option<&Record>, now_ms: u64) -> Option<Change> {
    let rec = rec.filter(|r| fresh(r, now_ms))?;
    rec.change.as_ref().map(as_change)
}

/// The change and its head's checks, if the record is fresh and has seen
/// that head. A head with no entry yet goes to GitHub, so a branch whose
/// checks started before the feed did is never answered "no checks".
pub fn cached_checks(rec: Option<&Record>, now_ms: u64) -> Option<(Change, Vec<Check>)> {
    let change = cached_change(rec, now_ms)?;
    let head = rec?.heads.iter().find(|h| h.sha == change.head_sha)?;
    let checks = head
        .checks
        .iter()
        .map(|c| Check {
            name: c.name.clone(),
            status: c.status.clone(),
            conclusion: c.conclusion.clone(),
            url: c.url.clone(),
        })
        .collect();
    Some((change, checks))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    const NOW: u64 = 1_000_000_000;

    fn pr(head: &str) -> FeedEvent {
        FeedEvent::Change(FedChange {
            branch: "claude/x".into(),
            number: 7,
            url: "https://github.com/jimhillr/monorepo/pull/7".into(),
            state: "open".into(),
            draft: true,
            title: "T".into(),
            head_sha: head.into(),
            node_id: "PR_1".into(),
        })
    }

    fn check(head: &str, id: u64, name: &str, conclusion: &str) -> FeedEvent {
        FeedEvent::Check(FedCheck {
            branch: "claude/x".into(),
            head_sha: head.into(),
            id,
            name: name.into(),
            status: if conclusion.is_empty() {
                "in_progress".into()
            } else {
                "completed".into()
            },
            conclusion: conclusion.into(),
            url: String::new(),
        })
    }

    fn feed(events: Vec<FeedEvent>) -> Record {
        events
            .into_iter()
            .fold(None, |r, e| Some(apply(r, e, NOW)))
            .unwrap_or_default()
    }

    #[test]
    fn parses_what_the_merger_sends_and_only_for_claude_branches() {
        let ok = json!({"kind": "check", "branch": "claude/x", "head_sha": "a", "id": 1, "name": "CI result", "status": "queued"});
        assert!(matches!(
            parse_event(&ok.to_string()),
            Ok(FeedEvent::Check(_))
        ));
        let main = json!({"kind": "change", "branch": "main", "number": 1, "state": "open", "head_sha": "a"});
        assert!(parse_event(&main.to_string()).is_err());
        assert!(parse_event("{}").is_err());
        let long = json!({"kind": "change", "branch": "claude/x", "number": 1, "state": "open", "head_sha": "a", "title": "é".repeat(400)});
        let Ok(FeedEvent::Change(c)) = parse_event(&long.to_string()) else {
            panic!("expected a change");
        };
        assert!(c.title.len() <= MAX_TITLE);
    }

    #[test]
    fn answers_status_and_checks_from_events_alone() {
        let rec = feed(vec![
            pr("h1"),
            check("h1", 1, "CI result", ""),
            check("h1", 2, "Secret scan", "success"),
            check("h1", 1, "CI result", "success"),
        ]);
        let c = cached_change(Some(&rec), NOW).unwrap_or_else(|| panic!("fresh"));
        assert_eq!((c.number, c.head_sha.as_str()), (7, "h1"));
        let (_, checks) = cached_checks(Some(&rec), NOW).unwrap_or_else(|| panic!("fresh"));
        assert_eq!(checks.len(), 2);
        assert!(checks.iter().all(|k| k.conclusion == "success"));
    }

    #[test]
    fn a_rerun_replaces_the_old_run_and_a_late_old_event_does_not() {
        let rec = feed(vec![
            pr("h1"),
            check("h1", 5, "CI result", "failure"),
            check("h1", 9, "CI result", ""),
            check("h1", 5, "CI result", "failure"),
        ]);
        let (_, checks) = cached_checks(Some(&rec), NOW).unwrap_or_else(|| panic!("fresh"));
        assert_eq!(checks.len(), 1);
        assert_eq!(checks[0].status, "in_progress");
    }

    #[test]
    fn checks_that_beat_the_synchronize_event_are_kept() {
        let rec = feed(vec![
            pr("h1"),
            check("h1", 1, "CI result", "failure"),
            check("h2", 2, "CI result", "success"),
            pr("h2"),
        ]);
        let (c, checks) = cached_checks(Some(&rec), NOW).unwrap_or_else(|| panic!("fresh"));
        assert_eq!(c.head_sha, "h2");
        assert_eq!(checks[0].conclusion, "success");
    }

    #[test]
    fn old_heads_fall_off() {
        let rec = feed((0..6).map(|i| pr(&format!("h{i}"))).collect());
        assert_eq!(rec.heads.len(), MAX_HEADS);
        assert_eq!(rec.heads[0].sha, "h5");
    }

    #[test]
    fn stale_missing_or_unknown_head_records_go_to_github() {
        let rec = feed(vec![pr("h1"), check("h1", 1, "CI result", "success")]);
        assert!(cached_change(Some(&rec), NOW + FRESH_MS).is_none());
        assert!(cached_change(Some(&rec), NOW + FRESH_MS - 1).is_some());
        assert!(cached_change(None, NOW).is_none());
        let pushed = stale(Some(rec)).unwrap_or_default();
        assert!(cached_change(Some(&pushed), NOW).is_none());
        // A late run on the old head doesn't revive it; the new head does.
        let late = apply(Some(pushed), check("h1", 2, "Secret scan", "success"), NOW);
        assert!(cached_change(Some(&late), NOW).is_none());
        let synced = apply(Some(late), pr("h2"), NOW);
        assert_eq!(
            cached_change(Some(&synced), NOW).map(|c| c.head_sha),
            Some("h2".into())
        );
        // Checks alone, no pull_request event yet: nothing to answer with.
        let only_checks = feed(vec![check("h1", 1, "CI result", "success")]);
        assert!(cached_change(Some(&only_checks), NOW).is_none());
        // A head with no checks seen yet.
        let new_head = feed(vec![check("h1", 1, "CI result", "success"), pr("h2")]);
        assert!(cached_change(Some(&new_head), NOW).is_some());
        let mut no_entry = new_head.clone();
        no_entry.heads.retain(|h| h.sha != "h2");
        assert!(cached_checks(Some(&no_entry), NOW).is_none());
    }

    #[test]
    fn a_github_read_seeds_the_record() {
        let c = Change {
            forge: Forge::GitHub,
            number: 7,
            url: "u".into(),
            state: "open".into(),
            draft: false,
            title: "T".into(),
            head_sha: "h1".into(),
            node_id: "PR_1".into(),
        };
        let rec = seed_change(None, "claude/x", &c, NOW);
        assert_eq!(cached_change(rec.as_ref(), NOW), Some(c.clone()));
        let answer = json!({"check_runs": [
            {"id": 3, "name": "CI result", "status": "completed", "conclusion": "success", "html_url": "x"},
            {"id": 4, "name": "Secret scan", "status": "queued", "conclusion": null}
        ]});
        let rec = seed_checks(rec, "h1", &answer, NOW);
        let (_, checks) = cached_checks(rec.as_ref(), NOW).unwrap_or_else(|| panic!("fresh"));
        assert_eq!(checks.len(), 2);
        assert_eq!(checks[1].conclusion, "");
        // GitLab changes are never kept.
        let gl = Change {
            forge: Forge::GitLab,
            ..c
        };
        assert!(seed_change(None, "claude/x", &gl, NOW).is_none());
    }
}
