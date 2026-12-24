//! What people and checks do on a forge, as events for the event hub
//! (operate decision 0004, point 1): approved, changes requested, closed by
//! hand, and every check finished. The gate tells of its own landings
//! itself ([`crate::outbox`]), so a webhook about one of those tells
//! nothing ([`State::gate_landed`]).
//!
//! Starts from the same webhooks as the relay's feed
//! ([`crate::relay_feed`]): `claude/*` branches of this repository. An
//! event's ID comes from what happened, so the hub drops a redelivery.
//!
//! Pure: [`crate::forge_events_glue`] asks the coordinator and GitHub, and
//! calls the hub.
//!
//! [`State::gate_landed`]: crate::coord::State::gate_landed

use ci_gate::checks::latest_runs;
use events_envelope::event::{Change, Checks, ChecksState};
use events_envelope::{Branch, CommitId, Data, Event, EventId, Link, Source, Time};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::hub::{GITHUB_AUTO_REVIEWER_CANDIDATE, REQUIRED_CHECK, checks_green, checks_running};
use crate::human_review::{is_collaborator, is_human};
use crate::relay_feed::compact;

/// Heads whose checks are still awaited, at most; the oldest goes first.
pub const AWAITED: usize = 50;

/// What a webhook means for the hub.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Heard {
    /// Someone did something to the change whose head is `head`.
    Change { head: CommitId, event: Event },
    /// A check finished; the others on its commit may not have.
    Check(CheckDone),
}

/// One finished check on a change's newest commit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckDone {
    pub number: u64,
    pub head: CommitId,
    pub branch: Branch,
    pub link: Link,
    /// It is `CI result`, the last job of the change's CI. Only from then
    /// on are the commit's checks worth reading.
    pub last_job: bool,
}

fn text<'a>(v: &'a Value, path: &str) -> &'a str {
    v.pointer(path).and_then(Value::as_str).unwrap_or("")
}

/// What a GitHub webhook tells the hub, or `None` for nothing.
///
/// # Errors
///
/// A field the envelope doesn't allow, such as a branch with odd letters.
pub fn from_github(event: &str, payload: &Value, repo: &str) -> Result<Option<Heard>, String> {
    let Some(cut) = compact(event, payload, repo) else {
        return Ok(None);
    };
    match event {
        "pull_request" => closed(&cut, payload),
        "pull_request_review" => reviewed(&cut, payload),
        "check_run" => check_done(&cut, payload, repo),
        _ => Ok(None),
    }
}

/// A pull request closed without being merged.
fn closed(cut: &Value, payload: &Value) -> Result<Option<Heard>, String> {
    if text(payload, "/action") != "closed" || text(cut, "/state") != "closed" {
        return Ok(None);
    }
    let time = Time::parse(text(payload, "/pull_request/closed_at"))?;
    let id = format!("github:closed:{}:{}", cut["number"], time.unix());
    change(&id, time, cut, payload, Data::ChangeClosed).map(Some)
}

/// An approval of the newest commit, or a request for changes, from someone
/// the gate listens to: the repository is public, so anyone can review.
fn reviewed(cut: &Value, payload: &Value) -> Result<Option<Heard>, String> {
    let login = text(cut, "/login");
    let association = text(payload, "/review/author_association");
    let counts = login == GITHUB_AUTO_REVIEWER_CANDIDATE
        || (is_human(login) && is_collaborator(Some(association)));
    let open = text(payload, "/pull_request/state") == "open";
    if !counts || !open || text(payload, "/action") != "submitted" {
        return Ok(None);
    }
    let data = match text(cut, "/state") {
        "APPROVED" if text(cut, "/commit") == text(payload, "/pull_request/head/sha") => {
            Data::ChangeApproved
        }
        "CHANGES_REQUESTED" => Data::ChangesRequested,
        _ => return Ok(None),
    };
    let id = format!("github:review:{}", cut["id"]);
    change(&id, Time::parse(text(cut, "/at"))?, cut, payload, data).map(Some)
}

fn change(
    id: &str,
    time: Time,
    cut: &Value,
    payload: &Value,
    data: fn(Change) -> Data,
) -> Result<Heard, String> {
    let head = CommitId::parse(text(payload, "/pull_request/head/sha"))?;
    let change = Change {
        number: cut["number"].as_u64().ok_or("no number")?,
        head: head.clone(),
        link: Link::parse(text(payload, "/pull_request/html_url"))?,
    };
    let event = Event::new(
        EventId::parse(id)?,
        Source::GitHub,
        time,
        Branch::parse(text(cut, "/branch"))?,
        data(change),
    )?;
    Ok(Heard::Change { head, event })
}

/// A check that finished on the newest commit of an open pull request. A
/// skipped `CI result` (a draft, or the gate moving the branch) checked
/// nothing.
fn check_done(cut: &Value, payload: &Value, repo: &str) -> Result<Option<Heard>, String> {
    let last_job = text(cut, "/name") == REQUIRED_CHECK;
    if text(payload, "/action") != "completed"
        || (last_job && text(cut, "/conclusion") == "skipped")
    {
        return Ok(None);
    }
    let head = text(cut, "/head_sha");
    let number = payload
        .pointer("/check_run/pull_requests")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .find(|p| text(p, "/head/sha") == head)
        .and_then(|p| p["number"].as_u64());
    let Some(number) = number else {
        return Ok(None);
    };
    Ok(Some(Heard::Check(CheckDone {
        number,
        head: CommitId::parse(head)?,
        branch: Branch::parse(text(cut, "/branch"))?,
        link: Link::parse(&format!("https://github.com/{repo}/pull/{number}"))?,
        last_job,
    })))
}

/// How the checks on a commit ended, from GitHub's list of them, by the
/// gate's own rule for green ([`checks_green`]).
///
/// # Errors
///
/// Why they haven't all finished, as far as the list shows.
pub fn ended(runs: &Value) -> Result<ChecksState, String> {
    let Err(why) = checks_green(runs) else {
        return Ok(ChecksState::Passed);
    };
    let list = runs["check_runs"].as_array().map_or(&[][..], Vec::as_slice);
    if runs["total_count"].as_u64() != u64::try_from(list.len()).ok() || checks_running(runs) {
        return Err(why);
    }
    let ci_ran = latest_runs(list).iter().any(|r| {
        text(r, "/name") == REQUIRED_CHECK
            && text(r, "/app/slug") == "github-actions"
            && !matches!(text(r, "/conclusion"), "skipped" | "neutral")
    });
    if ci_ran {
        Ok(ChecksState::Failed)
    } else {
        Err(why)
    }
}

impl CheckDone {
    /// The event for the commit's checks, all finished as `state`. Its ID
    /// names the newest run, so two webhooks that both see the end tell it
    /// once, and a re-run is told again.
    ///
    /// # Errors
    ///
    /// A list without run IDs or times.
    pub fn event(&self, state: ChecksState, runs: &Value) -> Result<Event, String> {
        let list = runs["check_runs"].as_array().map_or(&[][..], Vec::as_slice);
        let newest = list.iter().filter_map(|r| r["id"].as_u64()).max();
        let at = list.iter().map(|r| text(r, "/completed_at")).max();
        Event::new(
            EventId::parse(&format!(
                "github:checks:{}:{}",
                self.head,
                newest.ok_or("no check has an ID")?
            ))?,
            Source::GitHub,
            Time::parse(at.unwrap_or_default())?,
            self.branch.clone(),
            Data::ChecksFinished(Checks {
                number: self.number,
                head: self.head.clone(),
                state,
                link: self.link.clone(),
            }),
        )
    }
}

/// Commits whose `CI result` finished but whose checks haven't all passed,
/// oldest first. Only a check on one of these is worth a GitHub read, so a
/// change's dozens of checks cost one or two reads, not one each.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Awaited(Vec<String>);

impl Awaited {
    /// Whether a check that finished on `head` is worth reading GitHub for.
    /// `last_job` starts the wait.
    pub fn worth_a_read(&mut self, head: &str, last_job: bool) -> bool {
        if self.0.iter().any(|h| h == head) {
            return true;
        }
        if last_job {
            self.0.push(head.to_string());
            let over = self.0.len().saturating_sub(AWAITED);
            self.0.drain(..over);
        }
        last_job
    }

    /// Every check on `head` passed: nothing more is coming.
    pub fn passed(&mut self, head: &str) {
        self.0.retain(|h| h != head);
    }
}

#[cfg(test)]
#[path = "forge_events_tests.rs"]
mod tests;
