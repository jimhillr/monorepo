//! The gate coordinator's state (forge plan 2026-11-two-forges-no-primary.md,
//! phase 2): the one serializer for merges on every forge. Pure, so
//! `cargo test` checks it natively; the Durable Object in `coord_glue.rs`
//! only stores it and feeds it what the forges say.
//!
//! It holds:
//! - the **main ledger**: canonical `main`, the commits it replaced, and what
//!   each forge's `main` was when last read;
//! - the **merge lease**: one gate job at a time, with a timeout;
//! - the **queue**: changes keyed by head SHA, so the same commit's PR and
//!   MR are one change, ready once a forge's gate rules and checks pass;
//! - **forge health**: down after 3 failed reads in 5 minutes, up again
//!   after one success.
//!
//! In follow mode (phase 2's dry run) today's merger still writes GitLab's
//! main and mirrors it, so the ledger adopts a main it didn't land instead
//! of stopping, and says so.

use std::collections::BTreeMap;

use ci_gate::policy::parse_time;
use serde::{Deserialize, Serialize};

pub use crate::front::Front;
use crate::lfs::{self, Hold};
use crate::outbox::Landing;
use crate::withdrawn::Withdrawn;

/// Runner order for gate jobs: GitHub Actions first (free), GitLab CI when
/// GitHub is down. A setting in spirit; one place to change it.
pub const RUNNERS: [&str; 2] = ["github", "gitlab"];
/// The runner name for leases the coordinator lands itself (forge decision
/// 0007).
pub const SELF_RUNNER: &str = "coordinator";
/// How the first live build refused a branch behind main (see `observe`).
const OLD_TOO_DEEP: &str = "the branch is more than 100 commits from main";
/// Builds before line merge refused any file both sides changed, with this
/// prefix and without [`BASE_NOTE`]; those changes get one more try.
const OLD_FILE_CONFLICT: &str = "this branch and main both changed ";
/// Builds before 2027-01 refused a folder both sides had added, whatever
/// was in it, with this note.
const OLD_BOTH_ADDED: &str = "(added on both sides)";
/// What a refusal says once line merge is live.
pub const LINES_NOTE: &str = "(the same lines, or a file that can't be merged by lines)";
/// What a file conflict says once the merge base is the newest commit both
/// histories share. Builds before it could take an older fork point for a
/// branch that had merged main in, and refuse changes the branch already
/// had (PR 1299, 2026-12-08); those refusals get one more try.
pub const BASE_NOTE: &str = "from the newest shared commit";

/// Whether a refusal came from an older build that a newer one may pass.
fn retry_after_upgrade(blocked: &str) -> bool {
    blocked.starts_with(OLD_TOO_DEEP)
        || blocked.contains(OLD_BOTH_ADDED)
        || (blocked.starts_with(OLD_FILE_CONFLICT) && !blocked.contains(BASE_NOTE))
}
/// How a landing a forge refused starts its reason after the forge name
/// (`land_glue`): "github refused main: ...". Such a change keeps its
/// place, counts toward the 30-minute page, and is retried.
pub const REFUSED_MAIN: &str = " refused main: ";
/// How long after a refused landing the gate retries one refused change.
pub const REFUSED_RETRY_MS: i64 = 5 * 60 * 1000;

/// How a landing that couldn't finish starts its reason ([`crate::land::unfinished`]):
/// its reads failed or ran out of calls, or its turn ran out with no
/// report. No main moved. Such a change keeps its wait, counts toward the
/// 30-minute page, and is retried after [`unfinished_wait_ms`].
pub const UNFINISHED: &str = "not finished: ";

/// Whether a block is a landing that couldn't finish, to be retried.
#[must_use]
pub fn unfinished(blocked: &str) -> bool {
    blocked.starts_with(UNFINISHED)
}

/// How long a change waits after its `tries`th landing in a row that
/// couldn't finish: 5 minutes, doubling to an hour. Meanwhile the changes
/// behind it land, so one that keeps failing can't take every turn
/// (2026-12-23: #1996 held the gate for 15 minutes and stayed first), nor
/// spend GitHub's hourly budget on a run's worth of calls each time.
#[must_use]
pub fn unfinished_wait_ms(tries: u32) -> i64 {
    let doubled = REFUSED_RETRY_MS << tries.saturating_sub(1).min(4);
    doubled.min(60 * 60 * 1000)
}

/// How long landing waits after a forge rate limits its git, when the
/// forge doesn't say (`Retry-After`): 15 minutes. Between a minute and
/// an hour either way.
pub const GIT_WAIT_DEFAULT_MS: i64 = 15 * 60 * 1000;

/// How long to wait after a git rate limit, from the `Retry-After` header.
#[must_use]
pub fn git_wait_ms(retry_after: Option<&str>) -> i64 {
    retry_after
        .and_then(|s| s.trim().parse::<i64>().ok())
        .map_or(GIT_WAIT_DEFAULT_MS, |s| s.saturating_mul(1000))
        .clamp(60_000, 3_600_000)
}

/// Whether a block is a forge refusing main rather than the change itself.
#[must_use]
pub fn forge_refused(blocked: &str) -> bool {
    !unfinished(blocked) && blocked.contains(REFUSED_MAIN)
}
/// How a stop from a gate job's split report starts.
const SPLIT_STOP: &str = "gate job for lease ";
/// How many of the newest landings a lease carries for stack merge bases
/// (forge decision 0011): a stack's lower change landed among them.
pub const STACK_LANDED: usize = 50;
/// How long a gate job may hold the lease.
pub const LEASE_MS: i64 = 15 * 60 * 1000;
/// How long after a catch-up that reached no forge the next one may run.
pub const CATCH_UP_BACKOFF_MS: i64 = 60 * 1000;
const DOWN_WINDOW_MS: i64 = 5 * 60 * 1000;
const DOWN_FAILURES: usize = 3;
/// Replaced mains kept, so a forge that is behind can be told apart from
/// one that diverged.
const HISTORY: usize = 200;
/// How long a forge's main may trail the ledger, or go unread, before
/// [`State::parity`] calls it a problem: long enough for a landing and its
/// catch-up, short enough to page the same day.
pub const PARITY_GRACE_MS: i64 = 15 * 60 * 1000;

/// The gate identity that commits every landing (forge decisions 0005 and
/// 0022). The email is confirmed on the accounts that hold its public key.
pub const COMMITTER_NAME: &str = "jimhillr-gate";
pub const COMMITTER_EMAIL: &str = "jimhillr-gate@jimhillr.com";

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Health {
    pub last_ok: Option<i64>,
    /// Failed reads since the last success, newest last.
    #[serde(default)]
    pub failures: Vec<i64>,
}

impl Health {
    pub fn up(&self, now: i64) -> bool {
        self.failures
            .iter()
            .filter(|t| now - **t <= DOWN_WINDOW_MS)
            .count()
            < DOWN_FAILURES
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Approval {
    pub forge: String,
    pub login: String,
    pub name: String,
    /// RFC 3339, as the forge reported it.
    pub at: String,
}

/// One PR or MR of a change, as one forge shows it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Seen {
    pub forge: String,
    /// `#12` or `!7`.
    pub reference: String,
    pub url: String,
    pub title: String,
    pub head_sha: String,
    pub author_name: String,
    pub author_email: String,
    pub approvals: Vec<Approval>,
    /// Checks passed on the head, on this forge.
    pub checks_ok: bool,
    /// The gate rules' verdict on this forge's approvals: the pass message,
    /// or why not.
    pub verdict: Result<String, String>,
    #[serde(default)]
    pub co_authors: Vec<String>,
    /// The source branch, when it is in this repository (not a fork), so
    /// the gate can move it to the landing commit and the forge shows the
    /// change as merged (`SHOW_MERGED`). Empty when unknown.
    #[serde(default)]
    pub branch: String,
    /// A `merge-next` label a reviewer added: the change goes to the front
    /// of the line (`crate::front`).
    #[serde(default)]
    pub front: Option<Front>,
    /// Who added a `merge-next` label without a reviewer role; ignored, and
    /// told once ([`State::to_refuse`]).
    #[serde(default)]
    pub front_refused: Option<String>,
}

impl Default for Seen {
    fn default() -> Self {
        Self {
            forge: String::new(),
            reference: String::new(),
            url: String::new(),
            title: String::new(),
            head_sha: String::new(),
            author_name: String::new(),
            author_email: String::new(),
            approvals: vec![],
            checks_ok: false,
            verdict: Err(String::new()),
            co_authors: vec![],
            branch: String::new(),
            front: None,
            front_refused: None,
        }
    }
}

impl Seen {
    /// Approved by a human on its head, green, and the gate rules pass.
    pub fn ready(&self) -> bool {
        !self.approvals.is_empty() && self.checks_ok && self.verdict.is_ok()
    }
}

/// What one read of one forge found.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Snapshot {
    pub forge: String,
    pub main_sha: String,
    /// The changes this read looked at closely. A run reads only some of
    /// them, within its subrequest budget.
    pub changes: Vec<Seen>,
    /// The head SHA of every open change into main: one not in it is gone
    /// from this forge (closed, landed or pushed again).
    pub open: Vec<String>,
    /// Each open change's reference (`!12` or `#7`) by head SHA, so a
    /// landed one can be closed.
    #[serde(default)]
    pub refs: BTreeMap<String, String>,
    /// Heads of open changes this read says can't land: drafts, and on
    /// GitLab the unapproved ones (`crate::withdrawn`).
    #[serde(default)]
    pub withdrawn: Vec<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Change {
    pub head_sha: String,
    /// Per forge.
    pub seen: BTreeMap<String, Seen>,
    /// When it first became ready (approved, green, rules pass): its place
    /// in the queue, and the landing commit's dates.
    pub ready_since: Option<i64>,
    /// Why a gate job could not land it (a conflict); cleared when the head
    /// changes, because then it is a new change.
    pub blocked: Option<String>,
    /// Open changes below it in a stack (forge decision 0011): heads of other
    /// open pull requests or MRs found in its history when the gate tried to
    /// land it. It waits, keeping its place, until none of them is open.
    #[serde(default)]
    pub waits_for: Vec<String>,
    /// Landings in a row that couldn't finish ([`UNFINISHED`]).
    #[serde(default)]
    pub unfinished: u32,
    /// When (ms) a change blocked as [`UNFINISHED`] is tried again.
    #[serde(default)]
    pub retry_after: Option<i64>,
    /// What its author was last told about why it isn't landing
    /// ([`crate::blocked`]).
    #[serde(default)]
    pub blocked_told: Option<crate::blocked::Block>,
    /// Git LFS objects its files name that the LFS store lacks, or couldn't
    /// be asked about (forge decision 0021 point 7). It waits until the
    /// store has them all; its head doesn't have to change.
    #[serde(default)]
    pub lfs: Option<Hold>,
    /// Its author was told which objects are missing.
    #[serde(default)]
    pub lfs_told: bool,
}

impl Change {
    pub fn ready(&self) -> bool {
        self.blocked.is_none()
            && self.lfs.is_none()
            && self.seen.values().any(|s| s.verdict.is_ok())
            && self.seen.values().any(|s| s.checks_ok)
    }

    /// Ready, or ready but held only because a forge refused to take it on
    /// main ([`forge_refused`]), its last landing couldn't finish
    /// ([`unfinished`]) or the LFS store couldn't be asked: it is still
    /// waiting to land. One whose LFS objects are missing waits for its
    /// author instead.
    #[must_use]
    pub fn waiting(&self) -> bool {
        self.blocked
            .as_deref()
            .is_none_or(|b| forge_refused(b) || unfinished(b))
            && self.lfs.as_ref().is_none_or(|h| h.unasked.is_some())
            && self.seen.values().any(|s| s.verdict.is_ok())
            && self.seen.values().any(|s| s.checks_ok)
    }

    /// The earliest reviewer's `merge-next` mark on any forge.
    #[must_use]
    pub fn front(&self) -> Option<&Front> {
        self.seen
            .values()
            .filter_map(|s| s.front.as_ref())
            .min_by_key(|f| parse_time(&f.at).unwrap_or(i64::MAX))
    }

    /// Its place in the line: front changes first, earliest mark first,
    /// then the oldest ready one.
    fn place(&self) -> (i64, Option<i64>, String) {
        let front = self
            .front()
            .map_or(i64::MAX, |f| parse_time(&f.at).unwrap_or(i64::MAX - 1));
        (front, self.ready_since, self.head_sha.clone())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum LeaseKind {
    /// Squash `head_sha` onto `main_sha` and push to every forge that is up.
    Land,
    /// Push canonical main to forges that are behind.
    CatchUp,
}

/// What the coordinator hands the gate job (`chores land --lease lease.json`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Lease {
    pub lease_id: u64,
    pub kind: LeaseKind,
    pub runner: String,
    pub head_sha: String,
    pub main_sha: String,
    pub author_name: String,
    pub author_email: String,
    pub author_date: String,
    pub committer_name: String,
    pub committer_email: String,
    pub committer_date: String,
    pub message: String,
    /// Forges to push to.
    pub forges: Vec<String>,
    /// Each of `forges`' main when last read: a catch-up push names it as
    /// the old value (a landing names `main_sha`).
    #[serde(default)]
    pub forge_main: BTreeMap<String, String>,
    /// The change's source branch on each forge that shows it as a pull
    /// request or MR from this repository. With `SHOW_MERGED` on, a landing
    /// moves it to the landing commit in the same atomic push as main, so
    /// the forge marks the change merged. Empty for a catch-up.
    #[serde(default)]
    pub branches: BTreeMap<String, String>,
    /// The pull request or MR (`#12`, `!7`) on each forge whose approval
    /// this landing rests on, asked again right before the first main moves
    /// (`crate::withdrawn`). Empty for a catch-up.
    #[serde(default)]
    pub approved_on: BTreeMap<String, String>,
    /// Heads of the other open changes into main on any forge, not yet
    /// landed: one in the head's history is a lower change of its stack
    /// (forge decision 0011).
    #[serde(default)]
    pub open_heads: Vec<String>,
    /// Heads the gate landed, with the main commit each became: a landed
    /// lower change's head is the stack's merge base.
    #[serde(default)]
    pub landed: Vec<(String, String)>,
    /// Land it even if it is stacked on open changes, which then count as
    /// landed with it: Jim's `merge-next` label on the upper change.
    #[serde(default)]
    pub fold: bool,
    pub taken_at: i64,
    pub expires_at: i64,
}

/// What the gate job reports back (`chores land` posts it).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Report {
    pub lease_id: u64,
    /// The landed (or caught-up) main; `None` when it failed.
    pub new_sha: Option<String>,
    /// Forges whose main is now `new_sha`.
    #[serde(default)]
    pub forges: Vec<String>,
    /// Why it failed, e.g. "conflict".
    #[serde(default)]
    pub error: Option<String>,
    /// Not landed: it is stacked on these open changes, and waits for them.
    #[serde(default)]
    pub waits_for: Vec<String>,
    /// Landed: open changes below it in its stack, whose commits landed with
    /// it (a `merge-next` fold). They are closed as landed.
    #[serde(default)]
    pub carried: Vec<String>,
    /// Landed: the files it changed ([`crate::changed`]), when they could be
    /// read.
    #[serde(default)]
    pub changed: Option<Vec<String>>,
    /// Not landed: the LFS store lacks objects its files name, or couldn't
    /// be asked.
    #[serde(default)]
    pub lfs: Option<Hold>,
    /// Not landed: these pull requests or MRs were pulled back after their
    /// approval was read.
    #[serde(default)]
    pub withdrawn: Vec<Withdrawn>,
}

/// A stray commit written directly to a forge's `main` without passing through
/// the gate (`forge/docs/plans/2026-12-private-github.md`, "Guarding main
/// without rulesets", layer 3).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StrayRestore {
    pub forge: String,
    pub stray_sha: String,
    pub ledger_main: String,
    /// Backup branch name preserving the stray commit (e.g. `stray/<short>`).
    pub backup_branch: String,
}

impl StrayRestore {
    #[must_use]
    pub fn new(forge: &str, stray_sha: &str, ledger_main: &str) -> Self {
        let short = &stray_sha[..stray_sha.len().min(12)];
        Self {
            forge: forge.to_string(),
            stray_sha: stray_sha.to_string(),
            ledger_main: ledger_main.to_string(),
            backup_branch: format!("stray/{short}"),
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct State {
    /// Canonical main.
    pub main: Option<String>,
    /// Earlier canonical mains, newest last.
    #[serde(default)]
    pub history: Vec<String>,
    /// How many commits main has moved by since the gate began to count: a
    /// landing's `seq` in its event, so it must never go down.
    #[serde(default)]
    pub landings: u64,
    /// Each forge's main when last read.
    #[serde(default)]
    pub forge_main: BTreeMap<String, String>,
    #[serde(default)]
    pub health: BTreeMap<String, Health>,
    #[serde(default)]
    pub queue: Vec<Change>,
    pub lease: Option<Lease>,
    #[serde(default)]
    pub next_lease: u64,
    /// Why merges stopped. Only a person clears it, except a split a gate
    /// job reported that every forge has since healed.
    pub stopped: Option<String>,
    /// Pending stray-commit restore when a forge's `main` moved to an unlanded
    /// commit (`forge/docs/plans/2026-12-private-github.md`, "Guarding main
    /// without rulesets", layer 3).
    #[serde(default)]
    pub stray_restore: Option<StrayRestore>,
    /// Phase 2's dry run: adopt a main someone else landed.
    #[serde(default)]
    pub follow: bool,
    /// Forge decision 0007: the coordinator lands leases itself
    /// (`crate::land`) instead of handing them to a gate job on a forge's
    /// CI. Set from `COORD_PUSH` on every request.
    #[serde(default)]
    pub push_self: bool,
    /// Heads the gate landed, with the main commit each became (newest
    /// last, at most `HISTORY`). Their PRs and MRs stay open on the forges
    /// until closed, and must never queue again.
    #[serde(default)]
    pub landed: Vec<(String, String)>,
    /// Landed changes still open on a forge, to close with a note:
    /// (forge, reference, main commit).
    #[serde(default)]
    pub closing: Vec<(String, String, String)>,
    /// When each forge's main last stopped matching the ledger's, while
    /// it still differs. See [`State::parity`].
    #[serde(default)]
    pub differs_since: BTreeMap<String, i64>,
    /// No catch-up lease before this time (ms): set when one reached no
    /// forge, so a forge that declines the ledger's main isn't pushed to
    /// every few seconds (2026-12-08: about 20 refused GitHub pushes a
    /// minute).
    #[serde(default)]
    pub catch_up_after: Option<i64>,
    /// When the gate may next retry one change a forge refused to take on
    /// main (GH013 and the like, see [`REFUSED_MAIN`]): a refusal is about
    /// the forge, not the change, so it is retried, one change at a time.
    #[serde(default)]
    pub refused_retry_after: Option<i64>,
    /// No lease before this time (ms), and why: a forge rate limited the
    /// coordinator's own git fetch or push. Each lease used to run again
    /// from the every-2-minutes cron, re-arming GitHub's limit on
    /// Cloudflare's shared IPs (operate/docs/incidents/2026-12-20-github-push-rate-limit.md).
    #[serde(default)]
    pub git_wait: Option<(i64, String)>,
    /// Pull requests and MRs told about the current stop (see
    /// [`State::to_alert`]); emptied when merges start again.
    #[serde(default)]
    pub alerted: Vec<(String, String)>,
    /// Pull requests and MRs told that a `merge-next` label from someone
    /// without a reviewer role is ignored: (forge, reference, login).
    #[serde(default)]
    pub refused: Vec<(String, String, String)>,
    /// The pull request or MR where the gate paged Jim that it is broken
    /// (see [`State::to_page`]), as (forge, reference); cleared once no
    /// ready change has waited [`PAGE_AFTER_MS`], so the next outage pages
    /// again.
    #[serde(default)]
    pub paged: Option<(String, String)>,
    /// Each forge's open changes into main when last read: head SHA to
    /// reference (`#7`, `!12`). A stack waits on these.
    #[serde(default)]
    pub open: BTreeMap<String, BTreeMap<String, String>>,
    /// Stacked changes told what they wait for: (forge, reference, head).
    #[serde(default)]
    pub told_stacked: Vec<(String, String, String)>,
    /// Landings the event hub hasn't been told of ([`crate::outbox`]).
    #[serde(default)]
    pub outbox: Vec<Landing>,
}

/// How long a ready change may wait before the gate counts itself broken
/// and pages Jim (Jim, 2026-12-08: "a monitor / page go out if our gate is
/// broken for more than 30 minutes").
pub const PAGE_AFTER_MS: i64 = 30 * 60 * 1000;

/// What the coordinator would do next.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Next {
    Wait(String),
    Stopped(String),
    Dispatch(Box<Lease>),
}

/// Whether the coordinator lands `lease` itself: live, pushing itself, and
/// the lease is for it. Then an alarm lands it without waiting for a cron.
pub fn lands_here(state: &State, lease: &Lease) -> bool {
    !state.follow && state.push_self && lease.runner == SELF_RUNNER
}

impl State {
    pub fn read_failed(&mut self, forge: &str, now: i64) {
        let h = self.health.entry(forge.to_string()).or_default();
        h.failures.push(now);
        h.failures.retain(|t| now - *t <= DOWN_WINDOW_MS);
    }

    /// Whether the forges agree: empty when every forge's main was read in
    /// the last [`PARITY_GRACE_MS`] and is the ledger's main, or has
    /// trailed it for less than that. The same main commit on both forges
    /// means the same history and tree, since a commit's id covers both.
    #[must_use]
    pub fn parity(&self, now: i64) -> Vec<String> {
        let mut out = vec![];
        if let Some(why) = &self.stopped {
            out.push(format!("merges stopped: {why}"));
        }
        let ledger = self.main.as_deref().unwrap_or("none");
        for forge in RUNNERS {
            let read = self.health.get(forge).and_then(|h| h.last_ok);
            match read {
                Some(t) if now - t <= PARITY_GRACE_MS => {}
                Some(t) => out.push(format!(
                    "{forge} not read for {} minutes",
                    (now - t) / 60_000
                )),
                None => out.push(format!("{forge} never read")),
            }
            if let Some(since) = self.differs_since.get(forge)
                && now - since > PARITY_GRACE_MS
            {
                let sha = self.forge_main.get(forge).map_or("?", String::as_str);
                out.push(format!(
                    "{forge}'s main {sha} has differed from the ledger's {ledger} for {} minutes",
                    (now - since) / 60_000
                ));
            }
        }
        out
    }

    pub fn up(&self, forge: &str, now: i64) -> bool {
        self.health.get(forge).is_none_or(|h| h.up(now))
    }

    /// Heads a forge approved that no forge has seen green yet. The GitHub
    /// read takes these first, so an approved change doesn't wait for the
    /// rotation to reach its pull request.
    #[must_use]
    pub fn wanted(&self) -> Vec<String> {
        self.queue
            .iter()
            .filter(|c| {
                c.blocked.is_none()
                    && c.seen.values().any(|s| s.verdict.is_ok())
                    && !c.seen.values().any(|s| s.checks_ok)
            })
            .map(|c| c.head_sha.clone())
            .collect()
    }

    /// Takes in one forge's read. Returns notes for the log.
    pub fn observe(&mut self, snap: Snapshot, now: i64) -> Vec<String> {
        let mut notes = vec![];
        for (r, sha) in self.to_close(&snap) {
            let item = (snap.forge.clone(), r, sha);
            if !self.closing.contains(&item) {
                notes.push(format!(
                    "{} {} landed as {}: closing it",
                    item.0, item.1, item.2
                ));
                self.closing.push(item);
            }
        }
        self.unblock_retryable(now, &mut notes);
        let f = snap.forge.clone();
        self.open.insert(
            f.clone(),
            snap.open
                .iter()
                .map(|h| (h.clone(), snap.refs.get(h).cloned().unwrap_or_default()))
                .collect(),
        );
        let h = self.health.entry(f.clone()).or_default();
        h.last_ok = Some(now);
        h.failures.clear();
        self.forge_main.insert(f.clone(), snap.main_sha.clone());
        notes.extend(self.check_main(&f, &snap.main_sha));
        notes.extend(self.lift_healed_split());
        if self.main.as_deref() == Some(snap.main_sha.as_str()) {
            self.differs_since.remove(&f);
        } else {
            self.differs_since.entry(f.clone()).or_insert(now);
        }
        // This forge's view of each change replaces its last one, and one
        // pulled back loses it: a draft keeps no earlier approval.
        for c in &mut self.queue {
            if !snap.open.contains(&c.head_sha)
                || snap.withdrawn.contains(&c.head_sha)
                || snap.changes.iter().any(|s| s.head_sha == c.head_sha)
            {
                c.seen.remove(&f);
            }
        }
        let landed: Vec<String> = self.landed.iter().map(|(h, _)| h.clone()).collect();
        for s in snap
            .changes
            .into_iter()
            .filter(|s| !landed.contains(&s.head_sha))
        {
            match self.queue.iter_mut().find(|c| c.head_sha == s.head_sha) {
                Some(c) => {
                    c.seen.insert(f.clone(), s);
                }
                None => self.queue.push(Change {
                    head_sha: s.head_sha.clone(),
                    seen: [(f.clone(), s)].into(),
                    ..Change::default()
                }),
            }
        }
        let leased = self.lease.as_ref().map(|l| l.head_sha.clone());
        self.queue
            .retain(|c| !c.seen.is_empty() || leased.as_deref() == Some(&c.head_sha));
        for c in &mut self.queue {
            match (c.waiting(), c.ready_since) {
                (true, None) => {
                    c.ready_since = Some(now);
                    notes.push(format!("{} is ready to land", c.head_sha));
                }
                (false, Some(_)) => c.ready_since = None,
                _ => {}
            }
        }
        notes
    }

    /// Open changes on this forge that the gate already landed: (reference,
    /// main commit) to close with a note, once [`State::to_close_now`] says
    /// every forge has it.
    #[must_use]
    pub fn to_close(&self, snap: &Snapshot) -> Vec<(String, String)> {
        self.landed
            .iter()
            .filter(|(h, _)| snap.open.contains(h))
            .filter_map(|(h, sha)| snap.refs.get(h).map(|r| (r.clone(), sha.clone())))
            .collect()
    }

    /// Whether every forge's main, as last read or reported, is `sha` or a
    /// later main of the ledger's. A forge that was never read doesn't
    /// count; one whose main the ledger doesn't know does: not yet.
    #[must_use]
    pub fn on_every_forge(&self, sha: &str) -> bool {
        let order: Vec<&String> = self.history.iter().chain(self.main.iter()).collect();
        let at = |m: &str| order.iter().rposition(|h| h.as_str() == m);
        let Some(landed_at) = at(sha) else {
            // Older than the ledger's memory: only when the forges agree.
            return self
                .forge_main
                .values()
                .all(|m| self.main.as_deref() == Some(m.as_str()));
        };
        !self.forge_main.is_empty()
            && self
                .forge_main
                .values()
                .all(|m| at(m).is_some_and(|p| p >= landed_at))
    }

    /// Where a forge's main stands against the ledger.
    fn check_main(&mut self, forge: &str, sha: &str) -> Vec<String> {
        let Some(main) = self.main.clone() else {
            self.main = Some(sha.to_string());
            return vec![format!("ledger starts at {forge}'s main {sha}")];
        };
        if sha == main {
            return vec![];
        }
        if self.history.iter().any(|h| h == sha) {
            return vec![format!("{forge} is behind: main {sha}, ledger {main}")];
        }
        if self.lease.is_some() {
            // The job may have pushed and not reported yet.
            return vec![format!(
                "{forge}'s main {sha} is new while a lease is out; waiting for the report"
            )];
        }
        if let Some(note) = self.finish_unreported() {
            return vec![note];
        }
        if self.follow {
            self.advance(sha);
            return vec![format!(
                "follow mode: adopted {forge}'s main {sha} (landed outside the coordinator)"
            )];
        }
        let why = format!(
            "{forge}'s main is {sha}, which the ledger never landed (ledger {main}): someone wrote main by hand or bypassed the gate"
        );
        self.stopped = Some(why.clone());
        self.stray_restore = Some(StrayRestore::new(forge, sha, &main));
        vec![why]
    }

    /// Takes the pending [`StrayRestore`] for `forge`, if any.
    pub fn take_stray_restore(&mut self, forge: &str) -> Option<StrayRestore> {
        if self
            .stray_restore
            .as_ref()
            .is_some_and(|r| r.forge == forge)
        {
            self.stray_restore.take()
        } else {
            None
        }
    }

    /// Heads of open changes on any forge that the gate hasn't landed,
    /// except `except`: what a lease checks the head's history against.
    #[must_use]
    pub fn open_heads(&self, except: &str) -> Vec<String> {
        let mut out: Vec<String> = self
            .open
            .values()
            .flat_map(BTreeMap::keys)
            .filter(|h| *h != except && !self.landed.iter().any(|(l, _)| l == *h))
            .cloned()
            .collect();
        out.sort();
        out.dedup();
        out
    }

    /// The changes below `c` in its stack that are still open and not
    /// landed: while any is, `c` waits. A lower change closed without
    /// landing no longer holds it, so closing the lower pull request is
    /// one way to land them together.
    #[must_use]
    pub fn holding(&self, c: &Change) -> Vec<String> {
        let open = self.open_heads(&c.head_sha);
        c.waits_for
            .iter()
            .filter(|h| open.contains(h))
            .cloned()
            .collect()
    }

    /// A lower change whose commits landed inside an upper one (`merge-next`
    /// on the upper): never queue it again, and close it with the note.
    fn record_carried(&mut self, head: &str, sha: &str) {
        for (forge, refs) in &self.open {
            if let Some(r) = refs.get(head).filter(|r| !r.is_empty()) {
                let item = (forge.clone(), r.clone(), sha.to_string());
                if !self.closing.contains(&item) {
                    self.closing.push(item);
                }
            }
        }
        self.queue.retain(|c| c.head_sha != head);
        self.landed.push((head.to_string(), sha.to_string()));
        if self.landed.len() > HISTORY {
            let cut = self.landed.len() - HISTORY;
            self.landed.drain(..cut);
        }
    }

    /// Stacked changes that haven't been told what they wait for, as
    /// (forge, reference, head, the lower changes' references): one note
    /// each per head, so Jim sees why an approved change isn't landing.
    #[must_use]
    pub fn to_tell_stacked(&self) -> Vec<(String, String, String, Vec<String>)> {
        let mut out = vec![];
        for c in &self.queue {
            let holding = self.holding(c);
            if holding.is_empty() {
                continue;
            }
            for s in c.seen.values() {
                let item = (s.forge.clone(), s.reference.clone(), c.head_sha.clone());
                if self.told_stacked.contains(&item) {
                    continue;
                }
                let lower: Vec<String> = holding
                    .iter()
                    .map(|h| self.reference_of(h, &s.forge))
                    .collect();
                out.push((item.0, item.1, item.2, lower));
            }
        }
        out
    }

    /// Holds a change until the LFS store has its objects. One the store
    /// lacks loses its place; a store that couldn't be asked is not the
    /// change's fault, so it keeps its wait and counts toward the page.
    fn hold_for_lfs(&mut self, head: &str, hold: Hold) {
        if let Some(c) = self.queue.iter_mut().find(|c| c.head_sha == head) {
            if hold.unasked.is_none() {
                c.ready_since = None;
            }
            c.lfs = Some(hold);
        }
    }

    /// Changes held for LFS objects, as (head, hold), for a landing run to
    /// ask the store about again: at most [`lfs::RECHECKED`], in turns.
    #[must_use]
    pub fn lfs_held(&self, turn: u64) -> Vec<(String, Hold)> {
        let held: Vec<(String, Hold)> = self
            .queue
            .iter()
            .filter_map(|c| Some((c.head_sha.clone(), c.lfs.clone()?)))
            .collect();
        pick(&held, |_| false, turn, lfs::RECHECKED)
    }

    /// The LFS store was asked again about `head`: `None` when it has every
    /// object the hold named, so the change may land (which checks all of
    /// its files once more).
    pub fn lfs_asked(&mut self, head: &str, hold: Option<Hold>, now: i64) -> Option<String> {
        if let Some(hold) = hold {
            self.hold_for_lfs(head, hold);
            return None;
        }
        let c = self
            .queue
            .iter_mut()
            .find(|c| c.head_sha == head && c.lfs.is_some())?;
        c.lfs = None;
        c.ready_since = c.ready_since.or(Some(now));
        Some(format!("{head}: the LFS store has its objects now"))
    }

    /// Changes whose missing LFS objects their author hasn't been told of,
    /// as (forge, reference, head, note): one note per head.
    #[must_use]
    pub fn to_tell_lfs(&self) -> Vec<(String, String, String, String)> {
        self.queue
            .iter()
            .filter(|c| !c.lfs_told)
            .filter_map(|c| {
                let hold = c.lfs.as_ref().filter(|h| h.unasked.is_none())?;
                let s = c.seen.values().find(|s| s.verdict.is_ok())?;
                Some((
                    s.forge.clone(),
                    s.reference.clone(),
                    c.head_sha.clone(),
                    lfs::missing_note(hold),
                ))
            })
            .collect()
    }

    /// Records that `head`'s author was told what is missing.
    pub fn told_lfs(&mut self, head: &str) {
        if let Some(c) = self.queue.iter_mut().find(|c| c.head_sha == head) {
            c.lfs_told = true;
        }
    }

    /// An open change's reference, preferring `forge`'s; its short SHA when
    /// no forge named it.
    fn reference_of(&self, head: &str, forge: &str) -> String {
        let named = |f: &str| {
            self.open
                .get(f)
                .and_then(|m| m.get(head))
                .filter(|r| !r.is_empty())
                .cloned()
        };
        named(forge)
            .or_else(|| self.open.keys().find_map(|f| named(f)))
            .unwrap_or_else(|| head.chars().take(8).collect())
    }

    /// Records that a stacked change was told what it waits for.
    pub fn told_stacked(&mut self, forge: &str, reference: &str, head: &str) {
        let item = (forge.to_string(), reference.to_string(), head.to_string());
        if !self.told_stacked.contains(&item) {
            self.told_stacked.push(item);
        }
        // Forget notes on heads that left the queue, so the list stays small.
        let heads: Vec<String> = self.queue.iter().map(|c| c.head_sha.clone()).collect();
        self.told_stacked.retain(|(_, _, h)| heads.contains(h));
    }

    fn record_landed(&mut self, head: &str, sha: &str) {
        // Close its pull requests and MRs on the next closing minute,
        // without waiting for a later read to see them still open.
        if let Some(c) = self.queue.iter().find(|c| c.head_sha == head) {
            for s in c.seen.values() {
                let item = (s.forge.clone(), s.reference.clone(), sha.to_string());
                if !self.closing.contains(&item) {
                    self.closing.push(item);
                }
            }
        }
        self.queue.retain(|c| c.head_sha != head);
        self.landed.push((head.to_string(), sha.to_string()));
        if self.landed.len() > HISTORY {
            let cut = self.landed.len() - HISTORY;
            self.landed.drain(..cut);
        }
    }

    /// Lifts a stop that a gate job's split report caused, once every forge
    /// has since read main at the ledger's commit: the split was a stale
    /// read, not a forge someone wrote by hand. Any other stop stays for a
    /// person.
    /// Break-glass: adopts `sha` as the ledger's main when merges stopped
    /// because a forge's main is exactly that commit, which the gate never
    /// landed. The commit is named in a reviewed deploy (`ADOPT_MAIN`), so a
    /// person chose it; forges still at the old main are then behind and get
    /// a catch-up lease. Any other stop, or another commit, is left alone.
    pub fn adopt(&mut self, sha: &str) -> Option<String> {
        let sha = sha.trim();
        let why = self.stopped.as_deref()?;
        if sha.is_empty() || !why.contains(&format!("main is {sha}, which the ledger never landed"))
        {
            return None;
        }
        let note = format!("adopted {sha} as main by break-glass deploy ({why})");
        self.advance(sha);
        self.stopped = None;
        self.stray_restore = None;
        Some(note)
    }

    fn lift_healed_split(&mut self) -> Option<String> {
        let why = self.stopped.as_deref()?;
        let main = self.main.as_deref()?;
        let healed = why.starts_with(SPLIT_STOP)
            && self.forge_main.len() >= 2
            && self.forge_main.values().all(|m| m == main);
        if !healed {
            return None;
        }
        let note = format!("stop lifted: every forge's main is {main} again ({why})");
        self.stopped = None;
        Some(note)
    }

    /// The change `head` is on main as `sha`, with the `carried` changes
    /// below it.
    pub(crate) fn take_landing(&mut self, head: &str, sha: &str, carried: &[String]) {
        self.advance(sha);
        self.record_landed(head, sha);
        self.forges_take_main_again();
        for lower in carried {
            self.record_carried(lower, sha);
        }
    }

    fn advance(&mut self, sha: &str) {
        if let Some(old) = self.main.replace(sha.to_string())
            && old != sha
        {
            self.history.push(old);
            self.landings += 1;
        }
        self.confirm_landing(sha);
        if self.history.len() > HISTORY {
            let cut = self.history.len() - HISTORY;
            self.history.drain(..cut);
        }
    }

    /// What to do next. Expires a stale lease first: a landing that never
    /// reported counts as landed if a forge's main is its commit
    /// ([`State::finish_unreported`]), else as one that couldn't finish, so
    /// the changes behind it get their turn.
    pub fn next(&mut self, now: i64) -> Next {
        if let Some(why) = &self.stopped {
            return Next::Stopped(why.clone());
        }
        // Running again: the next stop is told afresh.
        self.alerted.clear();
        if let Some(l) = self.lease.take_if(|l| now > l.expires_at)
            && l.kind == LeaseKind::Land
            && self.finish_unreported().is_none()
        {
            let why = format!("{UNFINISHED}lease {} ran out with no report", l.lease_id);
            self.block(&l, &why, now);
        }
        if let Some(l) = &self.lease {
            return Next::Wait(format!("lease {} is out to {}", l.lease_id, l.runner));
        }
        let Some(main) = self.main.clone() else {
            return Next::Wait("no ledger yet".into());
        };
        let Some(forge_runner) = RUNNERS.iter().find(|r| self.up(r, now)) else {
            return Next::Wait("no forge is up to run a gate job".into());
        };
        // Landing itself, the coordinator still needs a forge up to read
        // the head from.
        let runner = if self.push_self {
            SELF_RUNNER
        } else {
            forge_runner
        };
        let up: Vec<String> = RUNNERS
            .iter()
            .filter(|r| self.up(r, now))
            .map(|r| (*r).to_string())
            .collect();
        let behind: Vec<String> = up
            .iter()
            .filter(|f| self.forge_main.get(*f).is_some_and(|m| *m != main))
            .cloned()
            .collect();
        if !behind.is_empty() {
            if let Some(at) = self.catch_up_after.filter(|at| now < *at) {
                return Next::Wait(format!(
                    "catching up {} failed; next try in {} s",
                    behind.join(", "),
                    (at - now) / 1000
                ));
            }
            return Next::Dispatch(Box::new(self.lease_for(
                LeaseKind::CatchUp,
                runner,
                &main,
                None,
                behind,
                now,
            )));
        }
        let pick = self
            .queue
            .iter()
            .filter(|c| c.ready())
            .filter(|c| self.holding(c).is_empty())
            .min_by_key(|c| c.place())
            .cloned();
        match pick {
            Some(c) => Next::Dispatch(Box::new(self.lease_for(
                LeaseKind::Land,
                runner,
                &main,
                Some(&c),
                up,
                now,
            ))),
            None => Next::Wait("nothing is ready".into()),
        }
    }

    fn lease_for(
        &self,
        kind: LeaseKind,
        runner: &str,
        main: &str,
        c: Option<&Change>,
        forges: Vec<String>,
        now: i64,
    ) -> Lease {
        let (head, author_name, author_email, date, message) = match c {
            Some(c) => {
                let at = rfc3339(c.ready_since.unwrap_or(now));
                // A forge that read the change without its commit (GitHub,
                // when the approval is on GitLab) leaves the author empty.
                let first = c
                    .seen
                    .values()
                    .find(|s| !s.author_name.is_empty())
                    .or_else(|| c.seen.values().next());
                (
                    c.head_sha.clone(),
                    first.map(|s| s.author_name.clone()).unwrap_or_default(),
                    first.map(|s| s.author_email.clone()).unwrap_or_default(),
                    at,
                    landing_message(
                        c,
                        &format!(
                            "forge coordinator lease {} on {}",
                            self.next_lease + 1,
                            c.head_sha
                        ),
                    ),
                )
            }
            None => (
                main.to_string(),
                String::new(),
                String::new(),
                String::new(),
                String::new(),
            ),
        };
        Lease {
            lease_id: self.next_lease + 1,
            kind,
            runner: runner.to_string(),
            head_sha: head,
            main_sha: main.to_string(),
            author_name,
            author_email,
            author_date: date.clone(),
            committer_name: COMMITTER_NAME.into(),
            committer_email: COMMITTER_EMAIL.into(),
            committer_date: date,
            message,
            forge_main: forges
                .iter()
                .filter_map(|f| Some((f.clone(), self.forge_main.get(f)?.clone())))
                .collect(),
            branches: c.map(branches_of).unwrap_or_default(),
            approved_on: c.map(approved_on).unwrap_or_default(),
            open_heads: c.map(|c| self.open_heads(&c.head_sha)).unwrap_or_default(),
            landed: if c.is_some() {
                let skip = self.landed.len().saturating_sub(STACK_LANDED);
                self.landed[skip..].to_vec()
            } else {
                vec![]
            },
            fold: c.is_some_and(|c| c.front().is_some()),
            forges,
            taken_at: now,
            expires_at: now + LEASE_MS,
        }
    }

    /// A gate job on `runner` asks for work: the lease `next` proposes, if
    /// it is for that runner. `Err` says why there is none.
    pub fn hand_out(&mut self, runner: &str, now: i64) -> Result<Lease, String> {
        if self.follow {
            return Err("dry run: the coordinator follows main and hands out no leases".into());
        }
        if let Some((until, why)) = &self.git_wait {
            if now < *until {
                return Err(format!("{why}; no leases for {} s", (until - now) / 1000));
            }
            self.git_wait = None;
        }
        match self.next(now) {
            Next::Dispatch(l) if l.runner == runner => self.take(*l),
            Next::Dispatch(l) => Err(format!("lease {} goes to {}", l.lease_id, l.runner)),
            Next::Wait(why) | Next::Stopped(why) => Err(why),
        }
    }

    /// A forge rate limited the coordinator's git: hand out no lease
    /// until `until` (ms). A later wait already set is kept.
    pub fn wait_for_git(&mut self, until: i64, why: &str) {
        if self.git_wait.as_ref().is_none_or(|(u, _)| *u < until) {
            self.git_wait = Some((until, why.chars().take(200).collect()));
        }
    }

    /// The landed changes to close now: those whose landing every forge's
    /// main has ([`State::on_every_forge`]). The rest wait in `closing`
    /// for the catch-up, so a change that reached one forge alone is never
    /// closed as landed (2026-12-21, #1831).
    #[must_use]
    pub fn to_close_now(&self) -> Vec<(String, String, String)> {
        self.closing
            .iter()
            .filter(|(_, _, sha)| self.on_every_forge(sha))
            .cloned()
            .collect()
    }

    /// A landed change was closed on its forge.
    pub fn closed(&mut self, forge: &str, reference: &str) {
        self.closing
            .retain(|(f, r, _)| !(f == forge && r == reference));
    }

    /// While merges are stopped, the approved changes whose pull requests
    /// or MRs haven't been told yet, as (forge, reference): a stop is said
    /// out loud on what it holds up, once per stop, so the approver hears
    /// of it in minutes instead of finding the queue silent.
    #[must_use]
    pub fn to_alert(&self) -> Vec<(String, String)> {
        if self.stopped.is_none() {
            return vec![];
        }
        self.queue
            .iter()
            .filter(|c| c.seen.values().any(|s| s.verdict.is_ok()))
            .flat_map(|c| c.seen.values())
            .map(|s| (s.forge.clone(), s.reference.clone()))
            .filter(|(f, r)| !self.alerted.iter().any(|(af, ar)| af == f && ar == r))
            .collect()
    }

    /// The oldest ready change (approved, green, not blocked) that has
    /// waited [`PAGE_AFTER_MS`] or more, as (forge, reference, why): the
    /// gate is broken, whatever the cause (a stop, a forge that won't catch
    /// up, leases that keep failing), and Jim is paged once on it. On
    /// 2026-12-08 the gate couldn't land for an hour without ever being
    /// stopped, so stop alerts alone didn't fire. `None` once paged.
    #[must_use]
    pub fn to_page(&self, now: i64) -> Option<(String, String, String)> {
        if self.paged.is_some() {
            return None;
        }
        let c = self.waiting_too_long(now)?;
        let since = c.ready_since?;
        let s = c.seen.get("github").or_else(|| c.seen.values().next())?;
        let mut why = format!(
            "{} has been ready to land for {} minutes",
            s.reference,
            (now - since) / 60_000
        );
        if let Some(last) = &c.blocked {
            why.push_str("; its last try: ");
            why.push_str(last);
        }
        if let Some(stop) = &self.stopped {
            why.push_str("; merges are stopped: ");
            why.push_str(stop);
        }
        if let Some(hold) = &c.lfs {
            why.push_str("; ");
            why.push_str(&hold.why());
        }
        let main = self.main.clone().unwrap_or_default();
        let behind: Vec<&str> = self
            .forge_main
            .iter()
            .filter(|(_, m)| **m != main)
            .map(|(f, _)| f.as_str())
            .collect();
        if !behind.is_empty() {
            why.push_str("; ");
            why.push_str(&behind.join(", "));
            why.push_str(" can't catch up to the ledger's main ");
            why.push_str(&main);
        }
        Some((s.forge.clone(), s.reference.clone(), why))
    }

    fn waiting_too_long(&self, now: i64) -> Option<&Change> {
        self.queue
            .iter()
            .filter(|c| c.waiting())
            .filter(|c| self.holding(c).is_empty())
            .filter(|c| c.ready_since.is_some_and(|t| now - t >= PAGE_AFTER_MS))
            .min_by_key(|c| c.ready_since)
    }

    /// Records that Jim was paged on this pull request or MR.
    pub fn page_done(&mut self, forge: &str, reference: &str) {
        self.paged = Some((forge.to_string(), reference.to_string()));
    }

    /// Lets the next outage page again once this one is over.
    pub fn rearm_page(&mut self, now: i64) {
        if self.paged.is_some() && self.waiting_too_long(now).is_none() {
            self.paged = None;
        }
    }

    /// Pull requests and MRs whose `merge-next` label came from someone
    /// without a reviewer role and that haven't been told yet, as (forge,
    /// reference, login). Told once per person who added it.
    #[must_use]
    pub fn to_refuse(&self) -> Vec<(String, String, String)> {
        self.queue
            .iter()
            .flat_map(|c| c.seen.values())
            .filter_map(|s| {
                let who = s.front_refused.clone()?;
                Some((s.forge.clone(), s.reference.clone(), who))
            })
            .filter(|item| !self.refused.contains(item))
            .collect()
    }

    /// Records that a refused label was said on this pull request or MR.
    pub fn refused(&mut self, forge: &str, reference: &str, login: &str) {
        let item = (forge.to_string(), reference.to_string(), login.to_string());
        if !self.refused.contains(&item) {
            self.refused.push(item);
        }
    }

    /// Records that a stop was said on this pull request or MR.
    pub fn alerted(&mut self, forge: &str, reference: &str) {
        let item = (forge.to_string(), reference.to_string());
        if !self.alerted.contains(&item) {
            self.alerted.push(item);
        }
    }

    /// Hands out the lease `next` proposed. Refuses if one is already out.
    pub fn take(&mut self, lease: Lease) -> Result<Lease, String> {
        if self.lease.is_some() {
            return Err("a lease is already out".into());
        }
        self.next_lease = lease.lease_id;
        self.lease = Some(lease.clone());
        Ok(lease)
    }

    /// Unblocks what may be retried: changes refused by older builds
    /// (2026-12-01: the first live build refused every branch behind main as
    /// "more than 100 commits from main" instead of merging trees, and builds
    /// before line merge refused any file both sides changed; remove once no
    /// state carries them), changes whose landing couldn't finish, each after
    /// its own wait, and, once the backoff is over, the oldest change a forge
    /// refused to take on main.
    fn unblock_retryable(&mut self, now: i64, notes: &mut Vec<String>) {
        for c in &mut self.queue {
            if c.blocked.as_deref().is_some_and(retry_after_upgrade) {
                c.blocked = None;
                notes.push(format!(
                    "{} unblocked: retrying with the newer merge",
                    c.head_sha
                ));
            }
            if c.blocked.as_deref().is_some_and(unfinished)
                && c.retry_after.is_none_or(|t| now >= t)
            {
                c.blocked = None;
                notes.push(format!(
                    "{} unblocked: retrying a landing that didn't finish (try {})",
                    c.head_sha,
                    c.unfinished + 1
                ));
            }
        }
        if self.refused_retry_after.is_none_or(|t| now >= t)
            && let Some(c) = self
                .queue
                .iter_mut()
                .filter(|c| c.blocked.as_deref().is_some_and(forge_refused))
                .min_by_key(|c| c.ready_since)
        {
            c.blocked = None;
            self.refused_retry_after = Some(now + REFUSED_RETRY_MS);
            notes.push(format!(
                "{} unblocked: retrying a landing a forge refused",
                c.head_sha
            ));
        }
    }

    /// Blocks the change a failed landing lease was for. A forge refusing
    /// main is about the forge, not the change: it keeps its wait, so the
    /// 30-minute page counts it, and is retried after a backoff (2026-12-08:
    /// a new ruleset refused every landing for hours and nobody was paged).
    /// One that couldn't finish keeps its wait too, and is retried after
    /// [`unfinished_wait_ms`] from `at`.
    fn block(&mut self, lease: &Lease, why: &str, at: i64) {
        let Some(c) = self.queue.iter_mut().find(|c| c.head_sha == lease.head_sha) else {
            return;
        };
        c.blocked = Some(why.to_string());
        if unfinished(why) {
            c.unfinished = c.unfinished.saturating_add(1);
            c.retry_after = Some(at + unfinished_wait_ms(c.unfinished));
        } else if forge_refused(why) {
            self.refused_retry_after = Some(at + REFUSED_RETRY_MS);
        } else {
            c.ready_since = None;
        }
    }

    /// A change was pulled back while its landing ran: the approvals on
    /// those forges no longer count, and it leaves the line unless another
    /// forge's still does. Not a failure, so it isn't blocked: once it is
    /// out of draft again, the next read queues it afresh.
    fn forget_withdrawn(&mut self, lease: &Lease, withdrawn: &[Withdrawn]) -> String {
        if let Some(c) = self.queue.iter_mut().find(|c| c.head_sha == lease.head_sha) {
            for w in withdrawn {
                c.seen.remove(&w.forge);
            }
            if !c.waiting() {
                c.ready_since = None;
            }
        }
        self.queue.retain(|c| !c.seen.is_empty());
        let why: Vec<&str> = withdrawn.iter().map(|w| w.why.as_str()).collect();
        format!(
            "lease {}: {} was pulled back, nothing landed: {}",
            lease.lease_id,
            lease.head_sha,
            why.join(", ")
        )
    }

    /// A landing went through, so the forges take main again: retry every
    /// change they refused.
    fn forges_take_main_again(&mut self) {
        for c in &mut self.queue {
            if c.blocked.as_deref().is_some_and(forge_refused) {
                c.blocked = None;
            }
        }
        self.refused_retry_after = None;
    }

    /// The gate job's report. Only the current lease's report counts.
    pub fn report(&mut self, r: Report) -> Result<Vec<String>, String> {
        let Some(lease) = self.lease.clone() else {
            return Err("no lease is out".into());
        };
        if lease.lease_id != r.lease_id {
            return Err(format!(
                "lease {} is not the current lease {}",
                r.lease_id, lease.lease_id
            ));
        }
        self.lease = None;
        if lease.kind == LeaseKind::Land
            && let Some(sha) = &r.new_sha
        {
            self.record_landing(&lease, sha, lease.taken_at);
            if let Some(l) = self.outbox.iter_mut().find(|l| l.sha == *sha) {
                l.changed.clone_from(&r.changed);
            }
        }
        if let Some(why) = r.error.as_deref().filter(|e| e.starts_with("diverged")) {
            // A forge's main isn't a fast-forward from the ledger: never push
            // over it, stop and ask.
            let why = format!("{SPLIT_STOP}{}: {why}", lease.lease_id);
            self.stopped = Some(why.clone());
            if let Some(sha) = &r.new_sha {
                self.advance(sha);
                for f in &r.forges {
                    self.forge_main.insert(f.clone(), sha.clone());
                }
                // It landed on at least one forge: never land it again.
                if lease.kind == LeaseKind::Land {
                    self.record_landed(&lease.head_sha, sha);
                }
            }
            return Ok(vec![why]);
        }
        if lease.kind == LeaseKind::CatchUp {
            self.catch_up_after = r
                .new_sha
                .is_none()
                .then_some(lease.taken_at + CATCH_UP_BACKOFF_MS);
        }
        if lease.kind == LeaseKind::Land
            && r.new_sha.is_none()
            && !r.waits_for.is_empty()
            && let Some(c) = self.queue.iter_mut().find(|c| c.head_sha == lease.head_sha)
        {
            // Stacked: not a failure. It keeps its place and lands once the
            // changes below it have.
            c.waits_for.clone_from(&r.waits_for);
            return Ok(vec![format!(
                "lease {}: {} waits for the changes below it: {}",
                lease.lease_id,
                lease.head_sha,
                r.waits_for.join(", ")
            )]);
        }
        if lease.kind == LeaseKind::Land
            && r.new_sha.is_none()
            && let Some(hold) = r.lfs
        {
            let note = format!(
                "lease {}: {} waits: {}",
                lease.lease_id,
                lease.head_sha,
                hold.why()
            );
            self.hold_for_lfs(&lease.head_sha, hold);
            return Ok(vec![note]);
        }
        if lease.kind == LeaseKind::Land && r.new_sha.is_none() && !r.withdrawn.is_empty() {
            return Ok(vec![self.forget_withdrawn(&lease, &r.withdrawn)]);
        }
        let Some(sha) = r.new_sha else {
            let why = r.error.unwrap_or_else(|| "failed".into());
            if lease.kind == LeaseKind::Land {
                self.block(&lease, &why, lease.taken_at);
            }
            return Ok(vec![format!("lease {} failed: {why}", lease.lease_id)]);
        };
        if lease.kind == LeaseKind::Land {
            self.take_landing(&lease.head_sha, &sha, &r.carried);
        }
        for f in &r.forges {
            self.forge_main.insert(f.clone(), sha.clone());
        }
        Ok(vec![format!(
            "lease {}: main is {sha} on {}",
            lease.lease_id,
            r.forges.join(", ")
        )])
    }
}

fn one_line(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The change's source branch on each forge that read one, for
/// [`Lease::branches`].
#[must_use]
pub fn branches_of(c: &Change) -> BTreeMap<String, String> {
    c.seen
        .values()
        .filter(|s| !s.branch.is_empty())
        .map(|s| (s.forge.clone(), s.branch.clone()))
        .collect()
}

/// The pull request or MR on each forge whose approval passed the gate's
/// rules, for [`Lease::approved_on`].
#[must_use]
pub fn approved_on(c: &Change) -> BTreeMap<String, String> {
    c.seen
        .values()
        .filter(|s| s.verdict.is_ok())
        .map(|s| (s.forge.clone(), s.reference.clone()))
        .collect()
}

/// The landing commit's message: the title with every forge's reference,
/// then the audit record as trailers (forge decision 0001 point 7).
pub fn landing_message(c: &Change, gate_run: &str) -> String {
    let seen: Vec<&Seen> = c.seen.values().collect();
    let title = seen.first().map(|s| s.title.as_str()).unwrap_or("");
    let refs: Vec<&str> = seen.iter().map(|s| s.reference.as_str()).collect();
    let mut t: Vec<String> = seen
        .iter()
        .map(|s| format!("Merge-request: {}", one_line(&s.url)))
        .collect();
    let mut approvals: Vec<&Approval> = seen.iter().flat_map(|s| s.approvals.iter()).collect();
    approvals.sort_by(|a, b| a.at.cmp(&b.at));
    for a in approvals {
        let name = if a.name.is_empty() { &a.login } else { &a.name };
        t.push(format!(
            "Approved-by: {} <{}:{}> at {}",
            one_line(name),
            a.forge,
            one_line(&a.login),
            one_line(&a.at)
        ));
    }
    if let Some(v) = seen.iter().find_map(|s| s.verdict.as_ref().ok()) {
        t.push(format!("Gate: {}", one_line(v)));
    }
    if let Some(f) = c.front() {
        t.push(format!(
            "Gate-priority: front, {}, {}",
            one_line(&f.login),
            one_line(&f.at)
        ));
    }
    t.push(format!("Gate-run: {}", one_line(gate_run)));
    let mut co: Vec<String> = vec![];
    for who in seen.iter().flat_map(|s| s.co_authors.iter()) {
        let line = format!("Co-authored-by: {}", one_line(who));
        if !co.contains(&line) {
            co.push(line);
        }
    }
    t.extend(co);
    format!(
        "{} ({})\n\n{}\n",
        one_line(title),
        refs.join(", "),
        t.join("\n")
    )
}

/// The `Co-authored-by:` people in a commit message, once each.
pub fn co_authors(message: &str) -> Vec<String> {
    let mut out: Vec<String> = vec![];
    for l in message.lines().map(str::trim) {
        if l.len() > 15 && l.is_char_boundary(15) && l[..15].eq_ignore_ascii_case("co-authored-by:")
        {
            let who = one_line(&l[15..]);
            if !out.contains(&who) {
                out.push(who);
            }
        }
    }
    out
}

/// Unix milliseconds as `2026-11-29T19:14:38Z` (whole seconds, as git
/// stores them).
pub fn rfc3339(ms: i64) -> String {
    let secs = ms.div_euclid(1000);
    let days = secs.div_euclid(86_400);
    let rem = secs.rem_euclid(86_400);
    // Civil from days (Howard Hinnant's algorithm).
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!(
        "{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z",
        rem / 3600,
        rem % 3600 / 60,
        rem % 60
    )
}

/// Whether a GitHub timestamp (`2026-12-05T05:33:58Z`) is at or after
/// `since`, in the same form. Both are UTC with whole seconds, so they
/// compare as text.
#[must_use]
pub fn recently(at: &str, since: &str) -> bool {
    at.len() == since.len() && at >= since
}

/// The `n` items to read this run: those `first` picks, then the rest,
/// each group taken in turns of `n` from a different place each run
/// (`turn`), so every item is read and a long group can't starve the one
/// behind it. A turn moves a whole window on: with 85 open pull requests
/// and 5 reads a run, each is read every 17 runs, not every 85.
#[must_use]
pub fn pick<T: Clone>(items: &[T], first: impl Fn(&T) -> bool, turn: u64, n: usize) -> Vec<T> {
    fn window<T: Clone>(group: &[&T], turn: u64, n: usize) -> Vec<T> {
        if group.is_empty() || n == 0 {
            return vec![];
        }
        let at = turn.wrapping_mul(n as u64) % group.len() as u64;
        let start = usize::try_from(at).unwrap_or_default();
        group
            .iter()
            .cycle()
            .skip(start)
            .take(n.min(group.len()))
            .map(|x| (*x).clone())
            .collect()
    }
    let (top, rest): (Vec<&T>, Vec<&T>) = items.iter().partition(|x| first(x));
    let mut out = window(&top, turn, n);
    out.extend(window(&rest, turn, n - out.len()));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_git_rate_limit_holds_leases_until_it_ends() {
        let mut st = State::default();
        st.wait_for_git(10_000, "github.com rate limited git");
        st.wait_for_git(5_000, "earlier");
        let held = st.hand_out(SELF_RUNNER, 4_000);
        assert!(
            held.is_err_and(|e| e.starts_with("github.com rate limited git; no leases for 6 s"))
        );
        // Once it ends, leases follow the usual rules again.
        let after = st.hand_out(SELF_RUNNER, 10_001);
        assert!(after.is_err_and(|e| !e.contains("rate limited")));
        assert_eq!(st.git_wait, None);
        assert_eq!(git_wait_ms(Some("300")), 300_000);
        assert_eq!(git_wait_ms(Some("1")), 60_000);
        assert_eq!(git_wait_ms(Some("99999")), 3_600_000);
        assert_eq!(git_wait_ms(None), GIT_WAIT_DEFAULT_MS);
    }

    const T0: i64 = 1_795_978_000_000;

    fn seen(forge: &str, head: &str, ok: bool, checks: bool) -> Seen {
        Seen {
            forge: forge.into(),
            reference: if forge == "github" {
                "#12".into()
            } else {
                "!7".into()
            },
            url: format!("https://{forge}/x"),
            title: "Fix it".into(),
            head_sha: head.into(),
            author_name: "jimhillr-agt".into(),
            author_email: "agt@example.com".into(),
            approvals: vec![Approval {
                forge: forge.into(),
                login: if forge == "github" {
                    "jimhillr".into()
                } else {
                    "jim.hill.r".into()
                },
                name: "Jim Hill".into(),
                at: "2026-11-29T19:00:00Z".into(),
            }],
            checks_ok: checks,
            verdict: if ok {
                Ok("approved".into())
            } else {
                Err("needs Jim".into())
            },
            co_authors: vec!["Claude <noreply@anthropic.com>".into()],
            branch: if forge == "github" {
                "claude/fix-it".into()
            } else {
                String::new()
            },
            front: None,
            front_refused: None,
        }
    }

    fn snap(forge: &str, main: &str, changes: Vec<Seen>) -> Snapshot {
        let open = changes.iter().map(|c| c.head_sha.clone()).collect();
        let refs = changes
            .iter()
            .map(|c| (c.head_sha.clone(), c.reference.clone()))
            .collect();
        Snapshot {
            forge: forge.into(),
            main_sha: main.into(),
            changes,
            open,
            refs,
            withdrawn: vec![],
        }
    }

    #[test]
    fn parity_flags_a_forge_left_behind_or_unread() {
        const MIN: i64 = 60_000;
        let mut s = State::default();
        s.observe(snap("gitlab", "m0", vec![]), T0);
        s.observe(snap("github", "m0", vec![]), T0);
        assert!(s.parity(T0).is_empty());
        // GitLab moves on (a landing); GitHub trails until caught up.
        s.advance("m1");
        s.observe(snap("gitlab", "m1", vec![]), T0 + MIN);
        s.observe(snap("github", "m0", vec![]), T0 + MIN);
        assert!(s.parity(T0 + 10 * MIN).is_empty(), "within the grace");
        s.observe(snap("gitlab", "m1", vec![]), T0 + 20 * MIN);
        s.observe(snap("github", "m0", vec![]), T0 + 20 * MIN);
        let p = s.parity(T0 + 20 * MIN);
        assert_eq!(p.len(), 1, "{p:?}");
        assert!(p[0].starts_with("github's main m0 has differed"), "{p:?}");
        // Caught up: clean again. Then GitLab goes unread.
        s.observe(snap("github", "m1", vec![]), T0 + 21 * MIN);
        assert!(s.parity(T0 + 21 * MIN).is_empty());
        let p = s.parity(T0 + 40 * MIN);
        assert!(p.iter().any(|m| m.starts_with("gitlab not read")), "{p:?}");
    }

    #[test]
    fn co_authors_come_from_trailers_once() {
        let m = "x\n\nCo-Authored-By: Claude <a@b>\nco-authored-by:  Claude  <a@b>\nCo-authored-by: Pat <p@q>";
        assert_eq!(co_authors(m), ["Claude <a@b>", "Pat <p@q>"]);
    }

    #[test]
    fn rfc3339_formats_unix_ms() {
        assert_eq!(rfc3339(0), "1970-01-01T00:00:00Z");
        assert_eq!(rfc3339(951_782_400_000), "2000-02-29T00:00:00Z");
        assert_eq!(
            ci_gate::policy::parse_time(&rfc3339(T0)),
            Some(T0 / 1000 * 1000)
        );
    }

    #[test]
    fn one_change_on_two_forges_is_one_queue_entry() {
        let mut s = State::default();
        s.observe(
            snap("gitlab", "m0", vec![seen("gitlab", "h1", false, false)]),
            T0,
        );
        s.observe(
            snap("github", "m0", vec![seen("github", "h1", true, false)]),
            T0,
        );
        assert_eq!(s.queue.len(), 1);
        // Rules pass on GitHub, checks on GitLab: the change is ready.
        s.observe(
            snap("gitlab", "m0", vec![seen("gitlab", "h1", false, true)]),
            T0 + 1,
        );
        assert!(s.queue[0].ready());
        assert_eq!(s.queue[0].ready_since, Some(T0 + 1));
        // Gone from both forges: gone from the queue.
        s.observe(snap("gitlab", "m0", vec![]), T0 + 2);
        s.observe(snap("github", "m0", vec![]), T0 + 2);
        assert!(s.queue.is_empty());
    }

    #[test]
    fn an_open_change_left_unread_keeps_its_place() {
        let mut s = State::default();
        s.observe(
            snap("github", "m0", vec![seen("github", "h1", true, true)]),
            T0,
        );
        let mut later = snap("github", "m0", vec![]);
        later.open = vec!["h1".into()];
        s.observe(later, T0 + 1);
        assert_eq!(s.queue[0].ready_since, Some(T0));
    }

    #[test]
    fn lands_the_oldest_ready_change_with_fixed_metadata() {
        let mut s = State::default();
        s.observe(
            snap("github", "m0", vec![seen("github", "h2", true, true)]),
            T0 + 5,
        );
        s.observe(
            snap("gitlab", "m0", vec![seen("gitlab", "h1", true, true)]),
            T0 + 9,
        );
        let Next::Dispatch(l) = s.next(T0 + 10) else {
            panic!("dispatch")
        };
        assert_eq!(l.kind, LeaseKind::Land);
        assert_eq!(l.head_sha, "h2");
        assert_eq!(l.runner, "github");
        assert_eq!(l.main_sha, "m0");
        assert_eq!(l.author_date, rfc3339(T0 + 5));
        assert_eq!(l.committer_date, l.author_date);
        assert_eq!(l.committer_name, COMMITTER_NAME);
        assert_eq!(l.forges, ["github", "gitlab"]);
        assert!(l.message.starts_with("Fix it (#12)\n\n"), "{}", l.message);
        // Only the forge that read a branch names one (SHOW_MERGED).
        assert_eq!(
            l.branches,
            BTreeMap::from([("github".to_string(), "claude/fix-it".to_string())])
        );
        assert!(
            l.message
                .contains("Approved-by: Jim Hill <github:jimhillr> at 2026-11-29T19:00:00Z")
        );
        assert!(
            l.message
                .contains("Co-authored-by: Claude <noreply@anthropic.com>")
        );
        // The same state always proposes the same lease.
        assert_eq!(s.clone().next(T0 + 10), Next::Dispatch(l.clone()));
        let l = s.take(*l).expect("taken");
        assert!(matches!(s.next(T0 + 11), Next::Wait(_)));
        assert!(s.take(l.clone()).is_err());
        s.report(Report {
            lease_id: l.lease_id,
            new_sha: Some("m1".into()),
            forges: vec!["github".into(), "gitlab".into()],
            error: None,
            ..Default::default()
        })
        .expect("reported");
        assert_eq!(s.main.as_deref(), Some("m1"));
        assert_eq!(s.history, ["m0"]);
        assert_eq!(s.queue.len(), 1);
        assert!(
            s.report(Report {
                lease_id: l.lease_id,
                new_sha: Some("x".into()),
                forges: vec![],
                error: None,
                ..Default::default()
            })
            .is_err()
        );
    }

    #[test]
    fn a_reviewers_front_mark_lands_ahead_of_five_waiting_changes() {
        let mut s = State::default();
        let waiting: Vec<Seen> = (1..=5)
            .map(|i| Seen {
                reference: format!("#{i}"),
                ..seen("github", &format!("h{i}"), true, true)
            })
            .collect();
        s.observe(snap("github", "m0", waiting), T0);
        s.observe(snap("gitlab", "m0", vec![]), T0);
        let mut later = s.clone();
        // Jim's labelled change became ready last.
        let jims = Seen {
            reference: "#9".into(),
            front: Some(Front {
                login: "jimhillr".into(),
                at: "2026-12-06T11:00:00Z".into(),
            }),
            ..seen("github", "h9", true, true)
        };
        let mut all: Vec<Seen> = (1..=5)
            .map(|i| Seen {
                reference: format!("#{i}"),
                ..seen("github", &format!("h{i}"), true, true)
            })
            .collect();
        all.push(jims.clone());
        later.observe(snap("github", "m0", all.clone()), T0 + 60_000);
        let Next::Dispatch(l) = later.next(T0 + 60_001) else {
            panic!("dispatch")
        };
        assert_eq!(l.head_sha, "h9");
        assert!(
            l.message
                .contains("Gate-priority: front, jimhillr, 2026-12-06T11:00:00Z\nGate-run:"),
            "{}",
            l.message
        );
        // Without the mark it waits its turn, and an earlier mark wins.
        let mut plain = s.clone();
        all.pop();
        all.push(Seen {
            front: None,
            ..jims.clone()
        });
        plain.observe(snap("github", "m0", all.clone()), T0 + 60_000);
        let Next::Dispatch(l) = plain.next(T0 + 60_001) else {
            panic!("dispatch")
        };
        assert_eq!(l.head_sha, "h1");
        assert!(!l.message.contains("Gate-priority"));
        all[3].front = Some(Front {
            login: "jimhillr".into(),
            at: "2026-12-06T10:00:00Z".into(),
        });
        all[5].front = jims.front.clone();
        later.observe(snap("github", "m0", all), T0 + 120_000);
        let Next::Dispatch(l) = later.next(T0 + 120_001) else {
            panic!("dispatch")
        };
        assert_eq!(l.head_sha, "h4");
    }

    #[test]
    fn a_front_mark_never_skips_approval_or_a_landing_out() {
        let mut s = State::default();
        let mark = Some(Front {
            login: "jimhillr".into(),
            at: "2026-12-06T11:00:00Z".into(),
        });
        s.observe(
            snap(
                "github",
                "m0",
                vec![
                    seen("github", "h1", true, true),
                    Seen {
                        reference: "#9".into(),
                        front: mark.clone(),
                        ..seen("github", "h9", false, true)
                    },
                ],
            ),
            T0,
        );
        s.observe(snap("gitlab", "m0", vec![]), T0);
        let Next::Dispatch(l) = s.next(T0 + 1) else {
            panic!("dispatch")
        };
        assert_eq!(l.head_sha, "h1", "the gate's rules still decide");
        s.take(*l).expect("taken");
        s.observe(
            snap(
                "github",
                "m0",
                vec![
                    seen("github", "h1", true, true),
                    Seen {
                        reference: "#9".into(),
                        front: mark,
                        ..seen("github", "h9", true, true)
                    },
                ],
            ),
            T0 + 2,
        );
        assert!(
            matches!(s.next(T0 + 3), Next::Wait(_)),
            "a landing that started keeps its lease"
        );
    }

    #[test]
    fn a_refused_label_is_told_once_per_person() {
        let mut s = State::default();
        let agents = Seen {
            front_refused: Some("jimhillr-agt-app[bot]".into()),
            ..seen("github", "h1", true, true)
        };
        s.observe(snap("github", "m0", vec![agents.clone()]), T0);
        let told = s.to_refuse();
        assert_eq!(
            told,
            [(
                "github".to_string(),
                "#12".to_string(),
                "jimhillr-agt-app[bot]".to_string()
            )]
        );
        s.refused(&told[0].0, &told[0].1, &told[0].2);
        s.observe(snap("github", "m0", vec![agents]), T0 + 1);
        assert_eq!(s.to_refuse(), []);
        // The refused mark doesn't move the change: it has no front.
        assert!(s.queue[0].front().is_none());
    }

    #[test]
    fn a_forge_behind_gets_caught_up_first() {
        let mut s = State::default();
        s.observe(snap("gitlab", "m0", vec![]), T0);
        s.advance("m1");
        s.observe(snap("gitlab", "m1", vec![]), T0);
        s.observe(
            snap("github", "m0", vec![seen("github", "h1", true, true)]),
            T0,
        );
        assert!(s.stopped.is_none());
        let Next::Dispatch(l) = s.next(T0) else {
            panic!("dispatch")
        };
        assert_eq!(l.kind, LeaseKind::CatchUp);
        assert_eq!(l.forges, ["github"]);
        assert_eq!(l.main_sha, "m1");
        // A catch-up push names the behind forge's main as the old value.
        assert_eq!(l.forge_main.get("github").map(String::as_str), Some("m0"));
    }

    #[test]
    fn a_change_ready_for_30_minutes_pages_once_per_outage() {
        let mut s = State::default();
        s.observe(snap("gitlab", "m0", vec![]), T0);
        s.advance("m1");
        s.observe(snap("gitlab", "m1", vec![]), T0);
        // GitHub can't catch up, and a ready change waits behind it.
        s.observe(
            snap("github", "m0", vec![seen("github", "h1", true, true)]),
            T0,
        );
        assert_eq!(s.to_page(T0 + PAGE_AFTER_MS - 1), None);
        let (forge, reference, why) = s.to_page(T0 + PAGE_AFTER_MS).expect("page");
        assert_eq!((forge.as_str(), reference.as_str()), ("github", "#12"));
        assert!(why.contains("30 minutes"), "{why}");
        assert!(why.contains("github can't catch up"), "{why}");
        s.page_done(&forge, &reference);
        assert_eq!(s.to_page(T0 + PAGE_AFTER_MS + 60_000), None);
        // Still broken: no second page.
        s.rearm_page(T0 + PAGE_AFTER_MS + 120_000);
        assert!(s.paged.is_some());
        // The change lands (it leaves the queue): the next outage pages again.
        s.queue.clear();
        s.rearm_page(T0 + PAGE_AFTER_MS + 180_000);
        assert!(s.paged.is_none());
    }

    #[test]
    fn a_catch_up_that_reached_no_forge_waits_before_the_next() {
        let mut s = State {
            push_self: true,
            ..State::default()
        };
        s.observe(snap("gitlab", "m0", vec![]), T0);
        s.advance("m1");
        s.observe(snap("gitlab", "m1", vec![]), T0);
        s.observe(snap("github", "m0", vec![]), T0);
        let l = s.hand_out(SELF_RUNNER, T0).expect("lease");
        assert_eq!(l.kind, LeaseKind::CatchUp);
        s.report(Report {
            lease_id: l.lease_id,
            new_sha: None,
            forges: vec![],
            error: Some("catch-up reached no forge".into()),
            ..Default::default()
        })
        .unwrap();
        assert!(matches!(s.next(T0 + 5_000), Next::Wait(w) if w.contains("next try")));
        let l = s
            .hand_out(SELF_RUNNER, T0 + CATCH_UP_BACKOFF_MS)
            .expect("retried");
        s.report(Report {
            lease_id: l.lease_id,
            new_sha: Some("m1".into()),
            forges: vec!["github".into()],
            error: None,
            ..Default::default()
        })
        .unwrap();
        assert!(s.catch_up_after.is_none());
    }

    #[test]
    fn pushing_itself_the_coordinator_is_the_runner() {
        let mut s = State {
            push_self: true,
            ..State::default()
        };
        s.observe(
            snap("gitlab", "m0", vec![seen("gitlab", "h1", true, true)]),
            T0,
        );
        s.observe(snap("github", "m0", vec![]), T0);
        assert!(s.hand_out("github", T0).is_err());
        let l = s.hand_out(SELF_RUNNER, T0).expect("lease");
        assert_eq!((l.kind, l.head_sha.as_str()), (LeaseKind::Land, "h1"));
        assert_eq!(l.forges, ["github", "gitlab"]);
    }

    #[test]
    fn only_a_live_coordinator_pushing_itself_lands_by_alarm() {
        let ready = |follow, push_self| {
            let mut s = State {
                follow,
                push_self,
                ..State::default()
            };
            s.observe(
                snap("gitlab", "m0", vec![seen("gitlab", "h1", true, true)]),
                T0,
            );
            s.observe(snap("github", "m0", vec![]), T0);
            match s.next(T0) {
                Next::Dispatch(l) => lands_here(&s, &l),
                _ => false,
            }
        };
        assert!(ready(false, true));
        assert!(!ready(false, false), "a gate job's lease");
        assert!(!ready(true, true), "the dry run");
    }

    #[test]
    fn a_change_the_first_build_refused_as_too_deep_is_retried() {
        let mut s = State::default();
        s.observe(
            snap("gitlab", "m0", vec![seen("gitlab", "h1", true, true)]),
            T0,
        );
        s.queue[0].blocked = Some(OLD_TOO_DEEP.to_string());
        s.queue[0].ready_since = None;
        let notes = s.observe(
            snap("gitlab", "m0", vec![seen("gitlab", "h1", true, true)]),
            T0 + 60,
        );
        assert!(s.queue[0].blocked.is_none());
        assert!(s.queue[0].ready());
        assert!(notes.iter().any(|n| n.contains("unblocked")));
        // So does a file conflict from before line merge, once.
        s.queue[0].blocked = Some("this branch and main both changed a.md since m0: update".into());
        s.observe(
            snap("gitlab", "m0", vec![seen("gitlab", "h1", true, true)]),
            T0 + 90,
        );
        assert!(s.queue[0].blocked.is_none());
        // So does a line merge's refusal from before the merge-base fix.
        let old = format!("this branch and main both changed a.md since m0 {LINES_NOTE}: update");
        s.queue[0].blocked = Some(old);
        s.observe(
            snap("gitlab", "m0", vec![seen("gitlab", "h1", true, true)]),
            T0 + 95,
        );
        assert!(s.queue[0].blocked.is_none());
        // Today's own refusal stays.
        let lines = format!(
            "this branch and main both changed a.md since m0, {BASE_NOTE} {LINES_NOTE}: update"
        );
        s.queue[0].blocked = Some(lines.clone());
        s.observe(
            snap("gitlab", "m0", vec![seen("gitlab", "h1", true, true)]),
            T0 + 100,
        );
        assert_eq!(s.queue[0].blocked.as_deref(), Some(lines.as_str()));
        // A folder both sides added is merged now.
        s.queue[0].blocked = Some(format!(
            "this branch and main both changed docs (added on both sides) since m0, {BASE_NOTE}"
        ));
        s.observe(
            snap("gitlab", "m0", vec![seen("gitlab", "h1", true, true)]),
            T0 + 110,
        );
        assert!(s.queue[0].blocked.is_none());
        // Other refusals stay until the head changes.
        s.queue[0].blocked = Some("conflict".into());
        s.observe(
            snap("gitlab", "m0", vec![seen("gitlab", "h1", true, true)]),
            T0 + 120,
        );
        assert_eq!(s.queue[0].blocked.as_deref(), Some("conflict"));
    }

    #[test]
    fn the_author_comes_from_the_forge_that_read_the_commit() {
        let mut s = State {
            push_self: true,
            ..State::default()
        };
        let mut hub = seen("github", "h1", false, true);
        hub.author_name = String::new();
        hub.author_email = String::new();
        s.observe(snap("github", "m0", vec![hub]), T0);
        s.observe(
            snap("gitlab", "m0", vec![seen("gitlab", "h1", true, false)]),
            T0,
        );
        let l = s.hand_out(SELF_RUNNER, T0).expect("lease");
        assert_eq!(l.author_name, "jimhillr-agt");
        assert_eq!(l.author_email, "agt@example.com");
    }

    #[test]
    fn approved_changes_without_green_checks_are_wanted() {
        let mut s = State::default();
        s.observe(
            snap(
                "gitlab",
                "m0",
                vec![
                    seen("gitlab", "h1", true, false),
                    seen("gitlab", "h2", false, false),
                    seen("gitlab", "h3", true, true),
                ],
            ),
            T0,
        );
        assert_eq!(s.wanted(), ["h1"]);
        s.observe(
            snap("github", "m0", vec![seen("github", "h1", false, true)]),
            T0,
        );
        assert!(s.wanted().is_empty());
    }

    #[test]
    fn pick_reads_wanted_heads_first_then_rotates() {
        let items = ["a", "b", "c", "d", "e", "f"];
        let got = pick(&items, |x| *x == "e", 0, 3);
        assert_eq!(got, ["e", "a", "b"]);
        // Each turn moves a whole window: turns 0, 1, 2 read every item.
        assert_eq!(pick(&items, |_| false, 0, 2), ["a", "b"]);
        assert_eq!(pick(&items, |_| false, 1, 2), ["c", "d"]);
        assert_eq!(pick(&items, |_| false, 2, 2), ["e", "f"]);
        // More first items than reads: they rotate too, so none starves.
        assert_eq!(pick(&items, |_| true, 0, 2), ["a", "b"]);
        assert_eq!(pick(&items, |_| true, 1, 2), ["c", "d"]);
        assert_eq!(pick(&items, |x| *x != "f", 1, 4), ["e", "a", "b", "c"]);
    }

    #[test]
    fn an_unknown_main_stops_merges_unless_following() {
        let mut s = State::default();
        s.observe(snap("gitlab", "m0", vec![]), T0);
        s.observe(snap("github", "rogue", vec![]), T0);
        assert!(matches!(s.next(T0), Next::Stopped(_)));
        let mut f = State {
            follow: true,
            ..State::default()
        };
        f.observe(snap("gitlab", "m0", vec![]), T0);
        f.observe(snap("gitlab", "m1", vec![]), T0);
        assert_eq!(f.main.as_deref(), Some("m1"));
        assert!(f.stopped.is_none());
    }

    #[test]
    fn a_stop_is_told_once_on_each_held_up_change() {
        let mut s = State::default();
        s.observe(
            snap(
                "github",
                "m0",
                vec![
                    seen("github", "h1", true, true),
                    seen("github", "h2", false, true),
                ],
            ),
            T0,
        );
        assert!(s.to_alert().is_empty(), "nothing to tell while running");
        s.observe(snap("gitlab", "rogue", vec![]), T0);
        assert!(matches!(s.next(T0), Next::Stopped(_)));
        // Only the approved change is held up by the stop.
        let told = s.to_alert();
        assert_eq!(told, [("github".to_string(), "#12".to_string())]);
        s.alerted("github", "#12");
        assert!(s.to_alert().is_empty(), "told once per stop");
        // Once merges run again, a later stop is told afresh.
        s.stopped = None;
        let _ = s.next(T0);
        assert!(s.alerted.is_empty());
    }

    #[test]
    fn a_landing_queues_its_pull_request_to_close_at_once() {
        let mut s = State::default();
        s.observe(
            snap("github", "m0", vec![seen("github", "h1", true, true)]),
            T0,
        );
        s.record_landed("h1", "m1");
        assert_eq!(
            s.closing,
            [("github".to_string(), "#12".to_string(), "m1".to_string())]
        );
        // A later read that still sees it open doesn't queue it twice.
        let mut later = snap("github", "m1", vec![]);
        later.open = vec!["h1".into()];
        later.refs = [("h1".to_string(), "#12".to_string())].into();
        s.observe(later, T0 + 1);
        assert_eq!(s.closing.len(), 1);
    }

    #[test]
    fn recently_compares_github_times() {
        assert!(recently("2026-12-05T05:33:58Z", "2026-12-05T05:30:00Z"));
        assert!(!recently("2026-12-05T05:29:59Z", "2026-12-05T05:30:00Z"));
        assert!(!recently("", "2026-12-05T05:30:00Z"));
    }

    #[test]
    fn health_and_lease_timeouts() {
        let mut s = State::default();
        s.observe(
            snap("github", "m0", vec![seen("github", "h1", true, true)]),
            T0,
        );
        for i in 0..3 {
            s.read_failed("github", T0 + i);
        }
        assert!(!s.up("github", T0 + 3));
        let Next::Dispatch(l) = s.next(T0 + 3) else {
            panic!("dispatch")
        };
        assert_eq!(l.runner, "gitlab");
        assert_eq!(l.forges, ["gitlab"]);
        s.take(*l).expect("taken");
        assert!(matches!(s.next(T0 + LEASE_MS), Next::Wait(_)));
        // Past its timeout the lease is gone, and the change is offered again
        // after its wait.
        let out = T0 + 4 + LEASE_MS;
        assert!(matches!(s.next(out), Next::Wait(why) if why == "nothing is ready"));
        assert_eq!(
            s.queue[0].blocked.as_deref(),
            Some("not finished: lease 1 ran out with no report")
        );
        let again = out + unfinished_wait_ms(1);
        s.observe(
            snap("github", "m0", vec![seen("github", "h1", true, true)]),
            again,
        );
        assert!(matches!(s.next(again), Next::Dispatch(_)));
        assert!(s.up("github", T0 + 3 + DOWN_WINDOW_MS + 1));
    }

    #[test]
    fn a_diverged_forge_stops_merges_and_extra_report_fields_are_ignored() {
        let mut s = State::default();
        s.observe(
            snap("github", "m0", vec![seen("github", "h1", true, true)]),
            T0,
        );
        let Next::Dispatch(l) = s.next(T0) else {
            panic!("dispatch")
        };
        let id = s.take(*l).expect("taken").lease_id;
        let r: Report = serde_json::from_str(&format!(
            r#"{{"lease_id": {id}, "new_sha": "m1", "forges": ["github"], "error": "diverged: gitlab", "outcomes": [{{"forge": "gitlab", "outcome": "diverged"}}]}}"#
        ))
        .expect("parses");
        s.report(r).expect("reported");
        assert_eq!(s.main.as_deref(), Some("m1"));
        assert!(matches!(s.next(T0), Next::Stopped(_)));
        // It landed on github, so it's recorded and never leased again.
        assert!(s.landed.iter().any(|(h, m)| h == "h1" && m == "m1"));
        assert!(s.queue.iter().all(|c| c.head_sha != "h1"));
        // GitLab still behind keeps the stop; once it reads m1 too, the
        // split was only a stale read and the stop lifts.
        s.observe(snap("gitlab", "m0", vec![]), T0);
        assert!(matches!(s.next(T0), Next::Stopped(_)));
        let notes = s.observe(snap("gitlab", "m1", vec![]), T0);
        assert!(notes.iter().any(|n| n.starts_with("stop lifted")));
        assert!(!matches!(s.next(T0), Next::Stopped(_)));
    }

    #[test]
    fn break_glass_adopts_only_the_named_hand_written_main() {
        let mut s = State::default();
        s.observe(snap("github", "m0", vec![]), T0);
        s.observe(snap("gitlab", "m0", vec![]), T0);
        s.observe(snap("github", "x9", vec![]), T0);
        assert!(matches!(s.next(T0), Next::Stopped(_)));
        assert!(s.adopt("other").is_none());
        assert!(s.adopt("").is_none());
        assert!(s.adopt("x9").is_some());
        assert_eq!(s.main.as_deref(), Some("x9"));
        assert!(!matches!(s.next(T0), Next::Stopped(_)));
        // Adopting again, with nothing stopped, does nothing.
        assert!(s.adopt("x9").is_none());
        // GitLab at the old main is now behind, not a stop.
        let notes = s.observe(snap("gitlab", "m0", vec![]), T0);
        assert!(notes.iter().any(|n| n.contains("behind")));
        assert!(s.stopped.is_none());
    }

    #[test]
    fn a_landing_on_one_forge_alone_is_not_closed_until_the_catch_up() {
        // 2026-12-21, #1831: GitHub took main, GitLab didn't.
        let mut s = State::default();
        s.observe(
            snap("github", "m0", vec![seen("github", "h1", true, true)]),
            T0,
        );
        s.observe(snap("gitlab", "m0", vec![]), T0);
        let Next::Dispatch(l) = s.next(T0) else {
            panic!("dispatch")
        };
        s.take(*l.clone()).expect("taken");
        s.report(Report {
            lease_id: l.lease_id,
            new_sha: Some("m1".into()),
            forges: vec!["github".into()],
            error: None,
            ..Default::default()
        })
        .expect("reported");
        assert_eq!(s.closing.len(), 1, "remembered as landed");
        assert!(!s.on_every_forge("m1"));
        assert!(s.to_close_now().is_empty(), "GitLab's main lacks it");
        // GitLab is behind: the next lease is its catch-up.
        let Next::Dispatch(c) = s.next(T0 + 1) else {
            panic!("catch-up")
        };
        assert_eq!(c.kind, LeaseKind::CatchUp);
        assert_eq!(c.forges, ["gitlab"]);
        // Once GitLab reads at m1 (or a later main), it closes.
        s.observe(snap("gitlab", "m1", vec![]), T0 + 2);
        assert!(s.on_every_forge("m1"));
        assert_eq!(s.to_close_now().len(), 1);
        assert!(s.on_every_forge("m0"));
    }

    #[test]
    fn a_stop_for_a_hand_written_main_stays_for_a_person() {
        let mut s = State::default();
        s.observe(snap("github", "m0", vec![]), T0);
        s.observe(snap("gitlab", "m0", vec![]), T0);
        s.observe(snap("github", "x9", vec![]), T0);
        assert!(matches!(s.next(T0), Next::Stopped(_)));
        s.observe(snap("github", "m0", vec![]), T0);
        assert!(matches!(s.next(T0), Next::Stopped(_)));
    }

    #[test]
    fn hands_out_only_when_live_and_never_queues_a_landed_head_again() {
        let mut s = State {
            follow: true,
            ..State::default()
        };
        let both = |s: &mut State, main: &str, t: i64| {
            s.observe(
                snap("gitlab", main, vec![seen("gitlab", "h1", true, true)]),
                t,
            );
            s.observe(
                snap("github", main, vec![seen("github", "h1", true, true)]),
                t,
            );
        };
        both(&mut s, "m0", T0);
        assert!(s.hand_out("github", T0).unwrap_err().contains("dry run"));
        s.follow = false;
        assert!(
            s.hand_out("gitlab", T0)
                .unwrap_err()
                .contains("goes to github")
        );
        let l = s.hand_out("github", T0).expect("lease");
        assert_eq!(l.kind, LeaseKind::Land);
        assert!(s.hand_out("github", T0).is_err(), "one lease at a time");
        s.report(Report {
            lease_id: l.lease_id,
            new_sha: Some("m1".into()),
            forges: vec!["github".into(), "gitlab".into()],
            error: None,
            ..Default::default()
        })
        .expect("reported");
        // Both forges still show h1 open: it is closed, never landed twice.
        both(&mut s, "m1", T0 + 1);
        assert!(s.queue.is_empty());
        let open = snap("gitlab", "m1", vec![seen("gitlab", "h1", true, true)]);
        let refs: Vec<String> = s.to_close(&open).into_iter().map(|(r, _)| r).collect();
        assert_eq!(refs.len(), 1);
        assert_eq!(s.to_close(&open)[0].1, "m1");
        assert_eq!(s.closing.len(), 2, "one per forge");
        let gl = s
            .closing
            .iter()
            .find(|(f, _, _)| f == "gitlab")
            .expect("gitlab")
            .1
            .clone();
        s.closed("gitlab", &gl);
        assert_eq!(s.closing.len(), 1);
        assert!(
            s.hand_out("github", T0 + 1)
                .unwrap_err()
                .contains("nothing is ready")
        );
    }

    /// Leases the next change, `head`, and reports that GitHub refused main.
    fn refuse(s: &mut State, now: i64, head: &str) {
        let Next::Dispatch(l) = s.next(now) else {
            panic!("dispatch at {now}")
        };
        assert_eq!(l.head_sha, head);
        let id = s.take(*l).expect("taken").lease_id;
        s.report(Report {
            lease_id: id,
            new_sha: None,
            forges: vec![],
            error: Some("github refused main: GH013 \"CI result\" is expected".into()),
            ..Default::default()
        })
        .expect("reported");
    }

    /// GitHub shows two ready changes, h1 and h2.
    fn two_ready(s: &mut State, now: i64) -> Vec<String> {
        s.observe(
            snap(
                "github",
                "m0",
                vec![
                    seen("github", "h1", true, true),
                    seen("github", "h2", true, true),
                ],
            ),
            now,
        )
    }

    #[test]
    fn a_landing_github_refused_keeps_its_wait_and_pages() {
        let mut s = State::default();
        two_ready(&mut s, T0);
        refuse(&mut s, T0, "h1");
        refuse(&mut s, T0 + 1, "h2");
        // Both wait on the forge, not on themselves: nothing to lease yet.
        assert!(matches!(s.next(T0 + 2), Next::Wait(_)));
        assert!(s.queue.iter().all(|c| c.ready_since == Some(T0)));
        let (_, _, why) = s.to_page(T0 + PAGE_AFTER_MS).expect("paged");
        assert!(why.contains("30 minutes"), "{why}");
    }

    #[test]
    fn refused_landings_retry_one_at_a_time_until_one_lands() {
        let mut s = State::default();
        two_ready(&mut s, T0);
        refuse(&mut s, T0, "h1");
        refuse(&mut s, T0 + 1, "h2");
        assert!(
            two_ready(&mut s, T0 + 2)
                .iter()
                .all(|n| !n.contains("unblocked"))
        );
        let later = T0 + 1 + REFUSED_RETRY_MS;
        let notes = two_ready(&mut s, later);
        assert_eq!(
            notes.iter().filter(|n| n.contains("unblocked")).count(),
            1,
            "{notes:?}"
        );
        refuse(&mut s, later, "h1");
        // Once one lands, every refused change is retried.
        let last = later + REFUSED_RETRY_MS;
        two_ready(&mut s, last);
        let Next::Dispatch(l) = s.next(last) else {
            panic!("dispatch")
        };
        let id = s.take(*l).expect("taken").lease_id;
        s.report(Report {
            lease_id: id,
            new_sha: Some("m1".into()),
            forges: vec!["github".into(), "gitlab".into()],
            error: None,
            ..Default::default()
        })
        .expect("landed");
        assert!(s.queue.iter().all(|c| c.blocked.is_none()));
        assert!(s.refused_retry_after.is_none());
    }

    /// Leases the next change, `head`, whose landing can't finish.
    fn cut_short(s: &mut State, now: i64, head: &str) {
        let l = lease_out(s, now);
        assert_eq!(l.head_sha, head);
        s.report(crate::land::unfinished(&l, "out of calls"))
            .expect("reported");
    }

    #[test]
    fn a_landing_that_cant_finish_lets_the_next_change_land() {
        let mut s = State::default();
        two_ready(&mut s, T0);
        // 2026-12-23: #1996 failed like this, reported nothing, and held the
        // gate for 15 minutes.
        cut_short(&mut s, T0, "h1");
        let l = lease_out(&mut s, T0 + 1);
        assert_eq!(l.head_sha, "h2");
        s.report(Report {
            lease_id: l.lease_id,
            new_sha: Some("m1".into()),
            forges: vec!["github".into(), "gitlab".into()],
            ..Default::default()
        })
        .expect("landed");
        // Another change landing doesn't cut its wait short.
        let h1 = s.queue.iter().find(|c| c.head_sha == "h1").expect("h1");
        assert!(h1.blocked.as_deref().is_some_and(unfinished));
        assert!(matches!(s.next(T0 + 2), Next::Wait(_)));
    }

    #[test]
    fn a_change_that_keeps_failing_waits_longer_each_time_and_pages() {
        let mut s = State::default();
        two_ready(&mut s, T0);
        let mut at = T0;
        for minutes in [5, 10, 20, 40, 60, 60] {
            cut_short(&mut s, at, "h1");
            let wait = minutes * 60 * 1000;
            two_ready(&mut s, at + wait - 1);
            // Every turn until then is the other change's.
            assert!(matches!(s.next(at + wait - 1), Next::Dispatch(l) if l.head_sha == "h2"));
            at += wait;
            let notes = two_ready(&mut s, at);
            assert!(notes.iter().any(|n| n.contains("didn't finish")));
        }
        cut_short(&mut s, at, "h1");
        // Still waiting to land since it was first ready, so Jim is paged.
        assert_eq!(s.queue[0].ready_since, Some(T0));
        let (_, _, why) = s.to_page(at).expect("paged");
        assert!(
            why.contains("its last try: not finished: out of calls"),
            "{why}"
        );
    }

    #[test]
    fn a_landing_that_never_reports_loses_its_turn_when_it_runs_out() {
        let mut s = State::default();
        two_ready(&mut s, T0);
        assert_eq!(lease_out(&mut s, T0).head_sha, "h1");
        let out = T0 + LEASE_MS + 1;
        assert!(matches!(s.next(out - 1), Next::Wait(_)));
        assert_eq!(lease_out(&mut s, out).head_sha, "h2");
    }

    #[test]
    fn a_state_saved_before_unfinished_landings_still_loads() {
        let c: Change = serde_json::from_str(
            r#"{"head_sha": "h1", "seen": {}, "ready_since": 1, "blocked": null}"#,
        )
        .expect("loads");
        assert_eq!((c.unfinished, c.retry_after), (0, None));
    }

    #[test]
    fn a_conflict_blocks_the_change_until_its_head_moves() {
        let mut s = State::default();
        s.observe(
            snap("github", "m0", vec![seen("github", "h1", true, true)]),
            T0,
        );
        let Next::Dispatch(l) = s.next(T0) else {
            panic!("dispatch")
        };
        let id = s.take(*l).expect("taken").lease_id;
        s.report(Report {
            lease_id: id,
            new_sha: None,
            forges: vec![],
            error: Some("conflict".into()),
            ..Default::default()
        })
        .expect("reported");
        assert!(matches!(s.next(T0), Next::Wait(_)));
        s.observe(
            snap("github", "m0", vec![seen("github", "h2", true, true)]),
            T0 + 1,
        );
        assert!(matches!(s.next(T0 + 1), Next::Dispatch(l) if l.head_sha == "h2"));
    }

    /// A lower change "lo" (#12, not yet approved) and an upper change "up"
    /// (#13, approved and green) stacked on it.
    fn stacked(front: bool) -> State {
        let mut s = State::default();
        let lo = Seen {
            reference: "#12".into(),
            ..seen("github", "lo", false, true)
        };
        let up = Seen {
            reference: "#13".into(),
            front: front.then(|| Front {
                login: "jimhillr".into(),
                at: "2026-12-08T18:00:00Z".into(),
            }),
            ..seen("github", "up", true, true)
        };
        s.observe(snap("github", "m0", vec![lo, up]), T0);
        s
    }

    /// GitHub's read once #12 is back in draft: still open, not looked at.
    fn back_to_draft(head: &str) -> Snapshot {
        Snapshot {
            changes: vec![],
            withdrawn: vec![head.into()],
            ..snap("github", "m0", vec![seen("github", head, true, true)])
        }
    }

    #[test]
    fn an_approved_change_moved_back_to_draft_leaves_the_line() {
        // #1576, 2026-12-13: approved, then back to draft while it waited.
        let mut s = State::default();
        let ready = || snap("github", "m0", vec![seen("github", "h1", true, true)]);
        s.observe(ready(), T0);
        s.observe(back_to_draft("h1"), T0 + 1);
        assert!(matches!(s.next(T0 + 1), Next::Wait(_)));
        assert!(s.queue.is_empty());
        // Still open, so a change stacked on it keeps waiting for it.
        assert_eq!(s.open_heads("up"), ["h1"]);
        // Out of draft again: its approval is read afresh.
        s.observe(ready(), T0 + 2);
        assert_eq!(s.queue[0].ready_since, Some(T0 + 2));
        assert!(matches!(s.next(T0 + 2), Next::Dispatch(_)));
    }

    #[test]
    fn a_draft_on_one_forge_leaves_the_other_forges_approval() {
        let mut s = State::default();
        s.observe(
            snap("gitlab", "m0", vec![seen("gitlab", "h1", true, true)]),
            T0,
        );
        s.observe(back_to_draft("h1"), T0);
        assert!(s.queue[0].ready());
    }

    #[test]
    fn a_change_pulled_back_while_it_lands_ends_its_turn_and_is_not_blocked() {
        let mut s = State::default();
        let two = || {
            snap(
                "github",
                "m0",
                vec![
                    seen("github", "h1", true, true),
                    seen("github", "h2", true, true),
                ],
            )
        };
        s.observe(two(), T0);
        let l = lease_out(&mut s, T0);
        assert_eq!(l.head_sha, "h1");
        assert_eq!(l.approved_on, [("github".into(), "#12".into())].into());
        let notes = s
            .report(Report {
                lease_id: l.lease_id,
                withdrawn: vec![Withdrawn {
                    forge: "github".into(),
                    why: "#12 is a draft".into(),
                }],
                ..Default::default()
            })
            .expect("reported");
        assert!(notes[0].contains("nothing landed: #12 is a draft"));
        assert_eq!(s.main.as_deref(), Some("m0"));
        // The next change gets the turn at once, and nobody is paged.
        assert_eq!(lease_out(&mut s, T0 + 1).head_sha, "h2");
        assert!(s.queue.iter().all(|c| c.head_sha != "h1"));
    }

    #[test]
    fn a_lease_rests_only_on_the_approvals_that_passed() {
        let mut s = State::default();
        s.observe(
            snap("github", "m0", vec![seen("github", "h1", true, true)]),
            T0,
        );
        s.observe(
            snap("gitlab", "m0", vec![seen("gitlab", "h1", false, true)]),
            T0,
        );
        let l = lease_out(&mut s, T0);
        assert_eq!(l.approved_on, [("github".into(), "#12".into())].into());
    }

    fn lease_out(s: &mut State, now: i64) -> Lease {
        let Next::Dispatch(l) = s.next(now) else {
            panic!("dispatch")
        };
        s.take(*l).expect("taken")
    }

    #[test]
    fn an_upper_change_waits_for_the_one_below_then_lands_against_it() {
        let mut s = stacked(false);
        let l = lease_out(&mut s, T0);
        assert_eq!(l.head_sha, "up");
        assert_eq!(l.open_heads, vec!["lo".to_string()]);
        assert!(!l.fold);
        // The land finds "lo" in up's history: up waits, not blocked.
        s.report(Report {
            lease_id: l.lease_id,
            waits_for: vec!["lo".into()],
            ..Default::default()
        })
        .expect("reported");
        let up = s.queue.iter().find(|c| c.head_sha == "up").expect("up");
        assert!(up.blocked.is_none() && up.ready_since.is_some());
        assert!(matches!(s.next(T0), Next::Wait(_)));
        // Told once, naming the lower pull request; never paged for waiting.
        let tell = s.to_tell_stacked();
        assert_eq!(
            tell,
            [(
                "github".to_string(),
                "#13".to_string(),
                "up".to_string(),
                vec!["#12".to_string()]
            )]
        );
        s.told_stacked("github", "#13", "up");
        assert!(s.to_tell_stacked().is_empty());
        assert!(s.to_page(T0 + PAGE_AFTER_MS + 1).is_none());
        // Jim approves "lo": it lands first, then "up" with lo's landing.
        let lo = Seen {
            reference: "#12".into(),
            ..seen("github", "lo", true, true)
        };
        let up = Seen {
            reference: "#13".into(),
            ..seen("github", "up", true, true)
        };
        s.observe(snap("github", "m0", vec![lo, up.clone()]), T0 + 1);
        let l = lease_out(&mut s, T0 + 1);
        assert_eq!(l.head_sha, "lo");
        s.report(Report {
            lease_id: l.lease_id,
            new_sha: Some("m1".into()),
            forges: vec!["github".into()],
            ..Default::default()
        })
        .expect("reported");
        // The pull request for lo is still open until the gate closes it.
        let mut read = snap("github", "m1", vec![up]);
        read.open.push("lo".into());
        read.refs.insert("lo".into(), "#12".into());
        s.observe(read, T0 + 2);
        let l = lease_out(&mut s, T0 + 2);
        assert_eq!(l.head_sha, "up");
        assert!(l.open_heads.is_empty());
        assert_eq!(l.landed, [("lo".to_string(), "m1".to_string())]);
    }

    #[test]
    fn closing_the_lower_change_lets_the_upper_one_land() {
        let mut s = stacked(false);
        let l = lease_out(&mut s, T0);
        s.report(Report {
            lease_id: l.lease_id,
            waits_for: vec!["lo".into()],
            ..Default::default()
        })
        .expect("reported");
        let up = Seen {
            reference: "#13".into(),
            ..seen("github", "up", true, true)
        };
        s.observe(snap("github", "m0", vec![up]), T0 + 1);
        assert!(matches!(s.next(T0 + 1), Next::Dispatch(l) if l.head_sha == "up"));
    }

    #[test]
    fn merge_next_on_the_upper_change_lands_the_stack_and_closes_the_lower() {
        let mut s = stacked(true);
        let l = lease_out(&mut s, T0);
        assert!(l.fold);
        s.report(Report {
            lease_id: l.lease_id,
            new_sha: Some("m1".into()),
            forges: vec!["github".into()],
            carried: vec!["lo".into()],
            ..Default::default()
        })
        .expect("reported");
        assert!(s.queue.is_empty());
        assert!(s.landed.contains(&("lo".to_string(), "m1".to_string())));
        assert!(
            s.closing
                .contains(&("github".to_string(), "#12".to_string(), "m1".to_string()))
        );
        assert!(
            s.closing
                .contains(&("github".to_string(), "#13".to_string(), "m1".to_string()))
        );
    }

    fn lfs_file(path: &str) -> crate::lfs::File {
        crate::lfs::File {
            path: path.into(),
            oid: "ab".repeat(32),
            size: 5,
        }
    }

    /// A landing of "h1" that adds two LFS files, with the store's answers.
    fn landed_with(s: &mut State, now: i64, answers: Result<Vec<bool>, String>) {
        let l = lease_out(s, now);
        assert_eq!(l.head_sha, "h1");
        let hold = lfs::decide(&[lfs_file("a.pdf"), lfs_file("b.pdf")], answers);
        s.report(Report {
            lease_id: l.lease_id,
            new_sha: hold.is_none().then(|| "m1".into()),
            forges: hold
                .is_none()
                .then(|| "github".into())
                .into_iter()
                .collect(),
            lfs: hold,
            ..Default::default()
        })
        .expect("reported");
    }

    fn one_ready() -> State {
        let mut s = State::default();
        s.observe(
            snap("github", "m0", vec![seen("github", "h1", true, true)]),
            T0,
        );
        s
    }

    #[test]
    fn a_change_whose_lfs_objects_exist_lands() {
        let mut s = one_ready();
        landed_with(&mut s, T0, Ok(vec![true, true]));
        assert_eq!(s.main.as_deref(), Some("m1"));
        assert!(s.queue.is_empty());
    }

    #[test]
    fn a_change_with_a_missing_lfs_object_waits_for_it_and_then_lands() {
        let mut s = one_ready();
        landed_with(&mut s, T0, Ok(vec![true, false]));
        assert_eq!(s.main.as_deref(), Some("m0"));
        assert!(matches!(s.next(T0), Next::Wait(_)));
        // Its author is told once, naming only the missing file.
        let tell = s.to_tell_lfs();
        assert_eq!(tell.len(), 1);
        assert_eq!((tell[0].0.as_str(), tell[0].2.as_str()), ("github", "h1"));
        assert!(tell[0].3.contains("`b.pdf`") && !tell[0].3.contains("`a.pdf`"));
        s.told_lfs("h1");
        assert!(s.to_tell_lfs().is_empty());
        // Waiting for its author is not the gate being broken, and another
        // read of the same head keeps the hold; other changes still land.
        s.observe(
            snap(
                "github",
                "m0",
                vec![
                    seen("github", "h1", true, true),
                    seen("github", "h2", true, true),
                ],
            ),
            T0 + 1,
        );
        assert!(matches!(s.next(T0 + 1), Next::Dispatch(l) if l.head_sha == "h2"));
        assert_eq!(s.queue[0].ready_since, None);
        // The state survives the coordinator's storage.
        let mut s: State = serde_json::from_str(&serde_json::to_string(&s).unwrap()).unwrap();
        let held = s.lfs_held(0);
        assert_eq!(held.len(), 1);
        let still = held[0].1.asked_again(1, Ok(vec![false]));
        assert_eq!(s.lfs_asked("h1", still, T0 + 2), None);
        assert!(!s.queue[0].ready());
        let now_there = held[0].1.asked_again(1, Ok(vec![true]));
        assert!(s.lfs_asked("h1", now_there, T0 + 3).is_some());
        assert!(s.queue[0].ready() && s.lfs_held(0).is_empty());
        assert_eq!(s.queue[0].ready_since, Some(T0 + 3));
    }

    #[test]
    fn an_lfs_store_that_cannot_be_asked_holds_the_change_and_pages() {
        let mut s = one_ready();
        landed_with(&mut s, T0, Err("no LFS_STORE binding".into()));
        assert!(matches!(s.next(T0), Next::Wait(_)));
        assert!(s.to_tell_lfs().is_empty(), "nothing is known missing");
        assert_eq!(s.queue[0].ready_since, Some(T0));
        assert!(s.to_page(T0 + PAGE_AFTER_MS - 1).is_none());
        let (_, _, why) = s.to_page(T0 + PAGE_AFTER_MS).expect("paged");
        assert!(why.contains("no LFS_STORE binding"), "{why}");
        assert!(s.lfs_asked("h1", None, T0 + 1).is_some());
        assert!(matches!(s.next(T0 + 1), Next::Dispatch(l) if l.head_sha == "h1"));
    }

    #[test]
    fn stray_commit_records_restore_plan_and_stops_merges() {
        let mut s = State::default();
        s.observe(snap("github", "aaaa111122223333", vec![]), T0);
        s.observe(snap("github", "deadbeef01234567", vec![]), T0 + 60_000);
        assert!(s.stopped.is_some());
        assert_eq!(s.take_stray_restore("gitlab"), None);
        assert_eq!(
            s.take_stray_restore("github"),
            Some(StrayRestore {
                forge: "github".into(),
                stray_sha: "deadbeef01234567".into(),
                ledger_main: "aaaa111122223333".into(),
                backup_branch: "stray/deadbeef0123".into(),
            })
        );
        assert_eq!(s.take_stray_restore("github"), None);
        // Re-observing the same stray commit plans restore again until fixed or adopted.
        s.observe(snap("github", "deadbeef01234567", vec![]), T0 + 120_000);
        assert!(s.stray_restore.is_some());
        assert!(s.adopt("deadbeef01234567").is_some());
        assert!(s.stopped.is_none());
        assert!(s.stray_restore.is_none());
    }
}
