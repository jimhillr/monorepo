//! What the gate still has to tell the event hub: one `forge.change.landed`
//! for each change it puts on main (operate decision 0004, point 1). Jim,
//! 2026-12-23: "why wouldn't we just have merger write an event".
//!
//! The record is written before any main moves ([`State::about_to_land`]),
//! confirmed when the ledger takes its commit as main, and removed once the
//! hub has it ([`State::published`]). So a run that stops anywhere in
//! between delays the event and never loses it, and the event's ID comes
//! from the commit, so the hub drops a repeat.
//!
//! Pure: [`crate::outbox_glue`] calls the hub.

use std::num::NonZeroU64;

use events_envelope::event::Landed;
use events_envelope::{Branch, CommitId, Event, Link, Time};
use serde::{Deserialize, Serialize};

use crate::coord::{Change, Lease, LeaseKind, State};

/// Events one landing run sends at most; the rest go in the next.
pub const PER_RUN: usize = 10;
/// Records kept while the hub is away: about three days of landings. Past
/// it the oldest goes, so the coordinator's state stays small.
pub const KEPT: usize = 200;

/// One landing the hub hasn't been told of. Plain fields, not an [`Event`]:
/// the coordinator must still load its state after an event's shape changes.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Landing {
    /// The commit on main, the same on every forge.
    pub sha: String,
    /// The main it was built on.
    pub onto: String,
    /// The approved head.
    pub head: String,
    /// Lower changes of its stack that land with it (`Report::carried`).
    pub carried: Vec<String>,
    /// When it was about to land (ms).
    pub at: i64,
    /// `#12` or `!7` on the forge that holds the change.
    pub reference: String,
    pub branch: String,
    pub link: String,
    /// The ledger took `sha` as main. Until then it may not have landed, so
    /// nothing is published.
    pub on_main: bool,
    /// Its place in the order of landings ([`State::landings`]). 0 until it
    /// is on main.
    pub seq: u64,
    /// The files it changed ([`crate::changed`]); `None` when they couldn't
    /// be read.
    pub changed: Option<Vec<String>>,
}

impl Landing {
    fn new(lease: &Lease, change: Option<&Change>, sha: &str, at: i64) -> Self {
        // One event for the change, whichever forges show it: from the one
        // that approved it, if its branch is ours.
        let seen = change.and_then(|c| {
            c.seen
                .values()
                .max_by_key(|s| (!s.branch.is_empty(), s.ready(), s.verdict.is_ok()))
        });
        Self {
            sha: sha.to_string(),
            onto: lease.main_sha.clone(),
            head: lease.head_sha.clone(),
            at,
            reference: seen.map(|s| s.reference.clone()).unwrap_or_default(),
            branch: seen.map(|s| s.branch.clone()).unwrap_or_default(),
            link: seen.map(|s| s.url.clone()).unwrap_or_default(),
            ..Self::default()
        }
    }

    /// The event the hub is sent, always the same for the same landing.
    ///
    /// # Errors
    ///
    /// A field the envelope doesn't allow, such as the missing branch of a
    /// change from a fork, whose name is a stranger's text.
    pub fn event(&self) -> Result<Event, String> {
        let number = self
            .reference
            .trim_start_matches(['#', '!'])
            .parse()
            .map_err(|_| "the change has no number".to_string())?;
        let landed = Landed {
            number,
            commit: CommitId::parse(&self.sha)?,
            link: Link::parse(&self.link)?,
            seq: NonZeroU64::new(self.seq).ok_or("the landing has no place in the order yet")?,
            // A list the envelope won't take is worth less than the landing.
            changed: self.changed.clone().and_then(|c| c.try_into().ok()),
        };
        let secs = u64::try_from(self.at / 1000).unwrap_or_default();
        Event::landed(Time::from_unix(secs), Branch::parse(&self.branch)?, landed)
    }
}

/// What the hub's answer to `publish` means for a record.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Told {
    /// It has the event, now or from an earlier try.
    Yes,
    /// The event is wrong, so sending it again won't help.
    Refused(String),
    /// Not an answer we know: keep the event and try again.
    Unclear,
}

/// Reads the hub's answer: `{"seq": 41, "duplicate": false}` or
/// `{"refused": "..."}`.
#[must_use]
pub fn told(answer: &str) -> Told {
    let v: serde_json::Value = serde_json::from_str(answer).unwrap_or_default();
    if let Some(why) = v["refused"].as_str() {
        Told::Refused(why.chars().take(200).collect())
    } else if v["seq"].is_u64() {
        Told::Yes
    } else {
        Told::Unclear
    }
}

impl State {
    /// Records that the current lease's change is about to become `sha` on
    /// main. The landing run calls it right before its first push.
    ///
    /// # Errors
    ///
    /// `lease_id` isn't the landing lease that is out, or it ran out: don't
    /// push.
    pub fn about_to_land(
        &mut self,
        lease_id: u64,
        sha: &str,
        carried: Vec<String>,
        now: i64,
    ) -> Result<(), String> {
        let lease = self
            .lease
            .clone()
            .filter(|l| l.lease_id == lease_id && l.kind == LeaseKind::Land && now <= l.expires_at)
            .ok_or_else(|| format!("lease {lease_id} is not the landing that is out"))?;
        // An unconfirmed landing onto an older main can't land any more.
        self.outbox
            .retain(|l| l.on_main || l.onto == lease.main_sha);
        self.record_landing(&lease, sha, now);
        if let Some(l) = self.outbox.iter_mut().find(|l| l.sha == sha) {
            l.carried = carried;
        }
        Ok(())
    }

    /// Adds the record of `lease`'s landing as `sha`, unless it is there: a
    /// gate job on a forge's CI only says so in its report.
    pub(crate) fn record_landing(&mut self, lease: &Lease, sha: &str, at: i64) {
        if self.outbox.iter().any(|l| l.sha == sha) {
            return;
        }
        let change = self.queue.iter().find(|c| c.head_sha == lease.head_sha);
        self.outbox.push(Landing::new(lease, change, sha, at));
        let over = self.outbox.len().saturating_sub(KEPT);
        self.outbox.drain(..over);
    }

    /// The ledger's main is `sha` now: a landing recorded as it is real, and
    /// has its place in the order. Hearing of it again changes nothing.
    pub(crate) fn confirm_landing(&mut self, sha: &str) {
        for l in self.outbox.iter_mut().filter(|l| l.sha == sha) {
            l.on_main = true;
            if l.seq == 0 {
                l.seq = self.landings;
            }
        }
    }

    /// A landing that moved a forge's main but never reported, because its
    /// run stopped in between: the commit is the one the gate wrote down
    /// before it pushed, on top of the ledger's main, so it is the gate's own
    /// landing and not a main someone wrote by hand. Takes it into the
    /// ledger, as its report would have.
    pub(crate) fn finish_unreported(&mut self) -> Option<String> {
        let l = self
            .outbox
            .iter()
            .find(|l| {
                !l.on_main
                    && self.main.as_ref() == Some(&l.onto)
                    && self.forge_main.values().any(|m| *m == l.sha)
            })?
            .clone();
        self.take_landing(&l.head, &l.sha, &l.carried);
        Some(format!(
            "{} landed as {}, though its run never reported",
            l.head, l.sha
        ))
    }

    /// Whether the gate landed the change `sha` is the head of, or `sha` is
    /// the commit it became (`SHOW_MERGED` moves the branch there). A
    /// forge's webhook can arrive before the landing's report, so a landing
    /// that is out counts too, once its commit is written down.
    #[must_use]
    pub fn gate_landed(&self, sha: &str) -> bool {
        let is = |l: &Landing| l.sha == sha || l.head == sha || l.carried.iter().any(|c| c == sha);
        // Written down, then never pushed: a run that failed leaves these.
        let real = |l: &Landing| {
            l.on_main
                || self
                    .lease
                    .as_ref()
                    .is_some_and(|out| out.head_sha == l.head)
                || self.forge_main.values().any(|m| *m == l.sha)
        };
        self.landed.iter().any(|(h, m)| h == sha || m == sha)
            || self.outbox.iter().any(|l| is(l) && real(l))
    }

    /// The landings to tell the hub of, oldest first, at most [`PER_RUN`].
    #[must_use]
    pub fn unpublished(&self) -> Vec<Landing> {
        self.outbox
            .iter()
            .filter(|l| l.on_main)
            .take(PER_RUN)
            .cloned()
            .collect()
    }

    /// The hub has the landing `sha`, or never will: its record goes.
    pub fn published(&mut self, sha: &str) {
        self.outbox.retain(|l| l.sha != sha);
    }
}

#[cfg(test)]
#[path = "outbox_tests.rs"]
mod tests;
