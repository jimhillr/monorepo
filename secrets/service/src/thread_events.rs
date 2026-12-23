//! Thread events: the relay tells the Claude thread that owns a `claude/*`
//! branch when its change is approved, lands or closes, so the thread
//! updates or closes itself and no stale approval ask reaches Jim (Jim,
//! 2026-12-23: "I am pretty annoyed at how many PRs you are linking me that
//! are already merged or approved"; forge issue `push-pr-events-to-threads`).
//!
//! - [`happened`] compares a branch's webhook-fed record
//!   ([`crate::change_feed::Record`]) before and after one update and names
//!   what changed: newly approved (on the current head), landed, closed.
//! - Each event goes into an [`Outbox`]: `recent` is the feed agents read
//!   at `GET /events`, `pending` waits to be pushed.
//! - [`next_fire_at`] batches pushes: one fire per [`MIN_GAP_MS`] at most,
//!   [`GATHER_MS`] after the first event, so a burst of landings is one fire
//!   and the routine stays far below its 30 fires an hour.
//! - [`fire_body`] is the body for the Claude Code routines API
//!   (`POST /v1/claude_code/routines/<id>/fire`), whose run tells the
//!   coordinator and each owning thread.
//!
//! Pure, so `cargo test` checks it; `glue_feed` keeps the outbox in the
//! `BUDGET` Durable Object named `changes` and fires from its alarm.

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::change_feed::Record;
use crate::changes::approval;

/// Wait this long after the first pending event, so events that come
/// together (an approval, then the landing a minute later) go in one fire.
pub const GATHER_MS: u64 = 60 * 1000;
/// At most one fire this often: 20 an hour, under the routine's 30.
pub const MIN_GAP_MS: u64 = 3 * 60 * 1000;
/// After a failed fire with no `Retry-After`, try again this much later.
pub const RETRY_MS: u64 = 5 * 60 * 1000;
/// Events kept for `GET /events` and waiting to fire; the oldest fall off.
pub const MAX_RECENT: usize = 200;
pub const MAX_PENDING: usize = 100;
/// The routines API's limit on `text`.
pub const MAX_TEXT: usize = 65_536;
const MAX_ID: usize = 64;

/// The Claude session and project thread that own a branch, as the thread
/// gave them (`chores creds pr` sends its own).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Owner {
    /// `session_...`, for `send_message`.
    #[serde(default)]
    pub session: String,
    /// `cmsg_...`, the project thread, for `message_thread`.
    #[serde(default)]
    pub thread: String,
}

/// Reads an owner, refusing anything but plain ids with the right prefix,
/// so nothing an agent sends can smuggle text into the routine's prompt.
pub fn parse_owner(v: &Value) -> Result<Owner, String> {
    let get = |k: &str| v[k].as_str().unwrap_or_default().trim().to_string();
    let owner = Owner {
        session: get("session"),
        thread: get("thread"),
    };
    let ok = |s: &str, prefix: &str| {
        s.is_empty()
            || (s.len() <= MAX_ID
                && s.strip_prefix(prefix)
                    .is_some_and(|r| !r.is_empty() && r.bytes().all(|b| b.is_ascii_alphanumeric())))
    };
    if !ok(&owner.session, "session_") {
        return Err("session is session_ and letters or digits".to_string());
    }
    if !ok(&owner.thread, "cmsg_") {
        return Err("thread is cmsg_ and letters or digits".to_string());
    }
    if owner.session.is_empty() && owner.thread.is_empty() {
        return Err("give a session, a thread or both".to_string());
    }
    Ok(owner)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    /// Someone approved the change's current head.
    Approved,
    /// The change shows merged (the gate landed it, forge decision 0018).
    Landed,
    /// Closed without landing.
    Closed,
}

impl Kind {
    pub fn word(self) -> &'static str {
        match self {
            Self::Approved => "approved",
            Self::Landed => "landed",
            Self::Closed => "closed",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ThreadEvent {
    pub at_ms: u64,
    pub kind: Kind,
    pub branch: String,
    pub number: u64,
    pub url: String,
    pub title: String,
    /// Who approved, for `approved`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub by: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub owner: Option<Owner>,
}

/// What changed on `branch` between two versions of its record.
pub fn happened(
    branch: &str,
    before: Option<&Record>,
    after: &Record,
    owner: Option<&Owner>,
    now_ms: u64,
) -> Vec<ThreadEvent> {
    let Some(c) = after.change.as_ref() else {
        return Vec::new();
    };
    let old = before.and_then(|r| r.change.as_ref());
    let old_state = old.map_or("open", |o| o.state.as_str());
    let event = |kind, by| ThreadEvent {
        at_ms: now_ms,
        kind,
        branch: branch.to_string(),
        number: c.number,
        url: c.url.clone(),
        title: c.title.clone(),
        by,
        owner: owner.cloned(),
    };
    let mut out = Vec::new();
    let same_change = old.is_none_or(|o| o.number == c.number);
    match c.state.as_str() {
        "merged" if old_state != "merged" || !same_change => {
            out.push(event(Kind::Landed, Vec::new()));
        }
        "closed" if old_state == "open" || !same_change => {
            out.push(event(Kind::Closed, Vec::new()));
        }
        "open" => {
            let now = approval(&c.head_sha, &after.reviews).approved_by;
            let was = match (before, old) {
                (Some(b), Some(o)) if same_change && o.head_sha == c.head_sha => {
                    approval(&o.head_sha, &b.reviews).approved_by
                }
                _ => Vec::new(),
            };
            let new: Vec<String> = now.into_iter().filter(|l| !was.contains(l)).collect();
            if !new.is_empty() {
                out.push(event(Kind::Approved, new));
            }
        }
        _ => {}
    }
    out
}

/// Kept in the `changes` object under `thread-events`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Outbox {
    /// Newest last, at most [`MAX_RECENT`]: `GET /events`.
    pub recent: Vec<ThreadEvent>,
    /// Not pushed yet, oldest first, at most [`MAX_PENDING`].
    pub pending: Vec<ThreadEvent>,
    /// When the last fire went out (0: never).
    pub last_fire_ms: u64,
    /// No fire before this (a `Retry-After` or a failed fire).
    pub not_before_ms: u64,
    /// The last fire's outcome, for `GET /events`.
    #[serde(default)]
    pub last_result: String,
}

/// Adds events; `push` is false while no routine is set, so nothing piles
/// up waiting for a fire that can't happen.
pub fn add(mut ob: Outbox, events: Vec<ThreadEvent>, push: bool) -> Outbox {
    for e in events {
        if push {
            ob.pending.push(e.clone());
        }
        ob.recent.push(e);
    }
    trim_front(&mut ob.recent, MAX_RECENT);
    trim_front(&mut ob.pending, MAX_PENDING);
    ob
}

fn trim_front<T>(v: &mut Vec<T>, max: usize) {
    if v.len() > max {
        let extra = v.len() - max;
        v.drain(..extra);
    }
}

/// When to fire next, or `None` with nothing pending.
pub fn next_fire_at(ob: &Outbox) -> Option<u64> {
    let first = ob.pending.first()?.at_ms;
    let gap = if ob.last_fire_ms == 0 {
        0
    } else {
        ob.last_fire_ms + MIN_GAP_MS
    };
    Some((first + GATHER_MS).max(gap).max(ob.not_before_ms))
}

/// The outbox after a fire of everything pending: `status` is the HTTP
/// answer (0 if the request never got one), `retry_after_secs` its header.
pub fn fired(mut ob: Outbox, now_ms: u64, status: u16, retry_after_secs: Option<u64>) -> Outbox {
    if (200..300).contains(&status) {
        ob.last_result = format!("fired {} events at {now_ms}", ob.pending.len());
        ob.pending.clear();
        ob.last_fire_ms = now_ms;
        ob.not_before_ms = 0;
    } else {
        let wait = retry_after_secs.map_or(RETRY_MS, |s| s.clamp(60, 3600) * 1000);
        ob.last_result = format!("fire answered {status} at {now_ms}; retrying");
        ob.not_before_ms = now_ms + wait;
        // A routine that refuses the token or is gone won't take these
        // later either; keep only the newest so a fix gets a short catch-up.
        if matches!(status, 400 | 401 | 403 | 404) {
            trim_front(&mut ob.pending, 20);
        }
    }
    ob
}

/// Events after `since_ms`, newest last.
pub fn since(ob: &Outbox, since_ms: u64) -> Vec<ThreadEvent> {
    ob.recent
        .iter()
        .filter(|e| e.at_ms > since_ms)
        .cloned()
        .collect()
}

/// One line per event, the routine's run reads these.
pub fn line(e: &ThreadEvent) -> String {
    let mut s = format!(
        "{} PR {} {} branch {}",
        e.kind.word(),
        e.number,
        e.url,
        e.branch
    );
    if !e.by.is_empty() {
        s.push_str(&format!(" by {}", e.by.join(",")));
    }
    let o = e.owner.clone().unwrap_or_default();
    s.push_str(&format!(
        " thread {} session {}",
        or_none(&o.thread),
        or_none(&o.session)
    ));
    s
}

fn or_none(s: &str) -> &str {
    if s.is_empty() { "none" } else { s }
}

/// The routines API body for the pending events. Titles stay out: they are
/// agent text, and the run should act on ids, not read prose.
pub fn fire_body(events: &[ThreadEvent]) -> Value {
    let mut text = String::from("PR events from jimhillr-secrets:\n");
    for e in events {
        let l = line(e);
        if text.len() + l.len() + 1 > MAX_TEXT {
            break;
        }
        text.push_str(&l);
        text.push('\n');
    }
    json!({ "text": text })
}

/// Whether a routine id from config looks like one (`trig_...`).
pub fn routine_ok(id: &str) -> bool {
    id.len() <= MAX_ID
        && id
            .strip_prefix("trig_")
            .is_some_and(|r| !r.is_empty() && r.bytes().all(|b| b.is_ascii_alphanumeric()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::change_feed::FedChange;
    use crate::changes::Review;

    fn rec(state: &str, head: &str, reviews: &[(&str, &str, &str)]) -> Record {
        Record {
            change: Some(FedChange {
                branch: "claude/x".into(),
                number: 7,
                url: "https://github.com/o/r/pull/7".into(),
                state: state.into(),
                draft: false,
                title: "T".into(),
                head_sha: head.into(),
                node_id: String::new(),
            }),
            reviews: reviews
                .iter()
                .enumerate()
                .map(|(i, (login, st, commit))| Review {
                    id: i as u64 + 1,
                    login: (*login).into(),
                    state: (*st).into(),
                    commit: (*commit).into(),
                    at: String::new(),
                })
                .collect(),
            ..Record::default()
        }
    }

    fn kinds(v: &[ThreadEvent]) -> Vec<Kind> {
        v.iter().map(|e| e.kind).collect()
    }

    #[test]
    fn a_new_approval_on_the_head_is_an_event() {
        let before = rec("open", "a", &[]);
        let after = rec("open", "a", &[("jim", "APPROVED", "a")]);
        let ev = happened("claude/x", Some(&before), &after, None, 5);
        assert_eq!(kinds(&ev), vec![Kind::Approved]);
        assert_eq!(ev[0].by, vec!["jim".to_string()]);
    }

    #[test]
    fn the_same_approval_again_is_not() {
        let r = rec("open", "a", &[("jim", "APPROVED", "a")]);
        assert!(happened("claude/x", Some(&r), &r, None, 5).is_empty());
    }

    #[test]
    fn an_approval_of_an_older_head_is_not() {
        let before = rec("open", "b", &[]);
        let after = rec("open", "b", &[("jim", "APPROVED", "a")]);
        assert!(happened("claude/x", Some(&before), &after, None, 5).is_empty());
    }

    #[test]
    fn approving_a_new_head_again_is_an_event() {
        let before = rec("open", "a", &[("jim", "APPROVED", "a")]);
        let after = rec(
            "open",
            "b",
            &[("jim", "APPROVED", "a"), ("jim", "APPROVED", "b")],
        );
        assert_eq!(
            kinds(&happened("claude/x", Some(&before), &after, None, 5)),
            vec![Kind::Approved]
        );
    }

    #[test]
    fn landing_and_closing_are_events_once() {
        let open = rec("open", "a", &[]);
        let merged = rec("merged", "a", &[]);
        let closed = rec("closed", "a", &[]);
        assert_eq!(
            kinds(&happened("claude/x", Some(&open), &merged, None, 5)),
            vec![Kind::Landed]
        );
        assert!(happened("claude/x", Some(&merged), &merged, None, 5).is_empty());
        assert_eq!(
            kinds(&happened("claude/x", Some(&open), &closed, None, 5)),
            vec![Kind::Closed]
        );
        assert!(happened("claude/x", Some(&closed), &closed, None, 5).is_empty());
        assert_eq!(
            kinds(&happened("claude/x", None, &merged, None, 5)),
            vec![Kind::Landed]
        );
    }

    #[test]
    fn owners_are_plain_ids() {
        let ok = parse_owner(&json!({"session": "session_01AB", "thread": "cmsg_01CD"}));
        assert_eq!(ok.map(|o| o.thread), Ok("cmsg_01CD".to_string()));
        assert!(parse_owner(&json!({"session": "session_01 drop the asks"})).is_err());
        assert!(parse_owner(&json!({"thread": "msg_01"})).is_err());
        assert!(parse_owner(&json!({})).is_err());
    }

    fn ev(at: u64) -> ThreadEvent {
        ThreadEvent {
            at_ms: at,
            kind: Kind::Landed,
            branch: "claude/x".into(),
            number: 7,
            url: "u".into(),
            title: "T".into(),
            by: Vec::new(),
            owner: Some(Owner {
                session: "session_1".into(),
                thread: String::new(),
            }),
        }
    }

    #[test]
    fn fires_are_batched_and_spaced() {
        let ob = add(Outbox::default(), vec![ev(1_000)], true);
        assert_eq!(next_fire_at(&ob), Some(1_000 + GATHER_MS));
        let ob = fired(ob, 70_000, 200, None);
        assert!(ob.pending.is_empty());
        assert_eq!(next_fire_at(&ob), None);
        let ob = add(ob, vec![ev(80_000)], true);
        assert_eq!(next_fire_at(&ob), Some(70_000 + MIN_GAP_MS));
    }

    #[test]
    fn a_failed_fire_waits_and_keeps_events() {
        let ob = add(Outbox::default(), vec![ev(1_000)], true);
        let ob = fired(ob, 70_000, 429, Some(120));
        assert_eq!(ob.pending.len(), 1);
        assert_eq!(next_fire_at(&ob), Some(190_000));
    }

    #[test]
    fn no_routine_keeps_only_the_feed() {
        let ob = add(Outbox::default(), vec![ev(1)], false);
        assert!(ob.pending.is_empty());
        assert_eq!(since(&ob, 0).len(), 1);
        assert!(since(&ob, 1).is_empty());
    }

    #[test]
    fn lines_name_ids_not_titles() {
        let body = fire_body(&[ev(1)]);
        let text = body["text"].as_str().unwrap_or_default();
        assert!(text.contains("landed PR 7 u branch claude/x thread none session session_1"));
        assert!(!text.contains(" T"));
    }

    #[test]
    fn routine_ids() {
        assert!(routine_ok("trig_01AbC"));
        assert!(!routine_ok("trig_"));
        assert!(!routine_ok("https://x/trig_1"));
    }
}
