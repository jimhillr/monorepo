//! One deploy, step by step: read what is live, upload, switch, confirm,
//! smoke test, and undo when that fails. It says what to do next and is told
//! what came back, so `cargo test` runs every path and a Worker that stops
//! half way goes on from the step it saved.

use events_envelope::CommitId;
use serde::{Deserialize, Serialize};

use crate::name::{Millis, Seq, Token, VersionId};
use crate::target::{Live, Outcome, Pace, Stale, Target};

/// How often a step is tried before the deploy gives up on it.
const TRIES: u32 = 3;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Step {
    /// Read what is live before changing it.
    Verify,
    /// Upload the new version, not live yet.
    Upload,
    /// Make it live.
    Switch,
    /// Read back that it is live.
    Confirm,
    Smoke,
    /// Make the version before it live again.
    Undo,
    ConfirmUndo,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Run {
    token: Token,
    pub step: Step,
    /// How often this step was tried.
    tries: u32,
    due: Millis,
    /// How often it switched, in the direction it is going.
    switches: u32,
    /// The new version, once uploaded.
    version: Option<VersionId>,
    /// What was live when this deploy began.
    found: Option<VersionId>,
    /// The last good version, to go back to.
    before: Option<VersionId>,
    /// Why the smoke test failed.
    why: Option<String>,
}

/// One thing to do outside. Each may be done twice without harm.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    ReadLive,
    Upload { seq: Seq, commit: CommitId },
    Switch(VersionId),
    Smoke(VersionId),
}

/// What came of an [`Action`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Report {
    /// The version that is live, if any.
    Live(Option<VersionId>),
    Uploaded(VersionId),
    Switched,
    Healthy,
    /// It didn't work, or no answer came.
    Failed(String),
}

/// An action, and the step it belongs to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Task {
    pub token: Token,
    pub step: Step,
    pub action: Action,
}

/// Where a report takes the run.
enum Next {
    Go(Step),
    Again,
    End(Outcome),
}

fn failed(why: impl Into<String>) -> Next {
    Next::End(Outcome::Failed { why: why.into() })
}

fn broken(why: impl Into<String>) -> Next {
    Next::End(Outcome::Broken { why: why.into() })
}

impl Run {
    pub(crate) fn new(token: Token, now: Millis) -> Self {
        Self {
            token,
            step: Step::Verify,
            tries: 0,
            due: now,
            switches: 0,
            version: None,
            found: None,
            before: None,
            why: None,
        }
    }

    pub(crate) fn due(&self) -> Millis {
        self.due
    }

    /// A last try has failed.
    fn spent(&self) -> bool {
        self.tries >= TRIES
    }

    /// Compares what is live with the record, before anything changes.
    fn read(
        &mut self,
        found: Option<VersionId>,
        live: Option<&Live>,
        doubt: Option<&Live>,
        seq: Seq,
    ) -> Next {
        let recorded = live.map(|l| l.version.clone());
        self.found.clone_from(&found);
        self.before.clone_from(&recorded);
        match doubt {
            // The lost deploy did switch. The same commit goes on to its
            // smoke test; a newer one replaces it.
            Some(d) if found.as_ref() == Some(&d.version) => {
                if d.seq == seq {
                    self.version = found;
                    return Next::Go(Step::Smoke);
                }
            }
            // Its first deploy here: what is live now is what to go back to.
            _ if live.is_none() => self.before = found,
            _ if found == recorded => {}
            _ => return broken("a version this service didn't put there is live"),
        }
        Next::Go(Step::Upload)
    }

    fn confirm(&self, live: Option<&VersionId>) -> Next {
        if live == self.version.as_ref() {
            Next::Go(Step::Smoke)
        } else if live != self.found.as_ref() {
            broken("another version went live during the deploy")
        } else if self.switches >= TRIES {
            failed("the switch didn't take")
        } else {
            Next::Go(Step::Switch)
        }
    }

    fn confirm_undo(&self, live: Option<&VersionId>) -> Next {
        if live == self.before.as_ref() {
            Next::End(Outcome::RolledBack {
                why: self.why.clone().unwrap_or_default(),
            })
        } else if live != self.version.as_ref() {
            broken("another version went live during the rollback")
        } else if self.switches >= TRIES {
            broken("the smoke test failed and the rollback didn't take")
        } else {
            Next::Go(Step::Undo)
        }
    }

    fn error(&mut self, why: String) -> Next {
        match self.step {
            // Whether a switch that gave no good answer happened is read back.
            Step::Switch => Next::Go(Step::Confirm),
            Step::Undo => Next::Go(Step::ConfirmUndo),
            _ if !self.spent() => Next::Again,
            Step::Verify | Step::Upload => failed(why),
            Step::Smoke => {
                let undo = self.before.is_some();
                self.why = Some(why);
                if undo {
                    self.switches = 0;
                    Next::Go(Step::Undo)
                } else {
                    broken("the smoke test failed and there is no earlier version to go back to")
                }
            }
            Step::Confirm | Step::ConfirmUndo => broken(why),
        }
    }

    fn go(&mut self, step: Step, now: Millis) {
        self.step = step;
        self.tries = 0;
        self.due = now;
    }
}

impl Target {
    /// The next thing the deploy does, if one is due. Renews the lease, and
    /// right before a switch clears it with [`Target::check`]. `None` also
    /// when the lease ran out: then the deploy is over.
    ///
    /// The step is due again after `pace.lease` / 3, in case the Worker
    /// stops before it reports.
    pub fn next(&mut self, pace: Pace, now: Millis) -> Option<Task> {
        self.expire(now);
        let run = self.run.clone().filter(|r| r.due <= now)?;
        self.renew(run.token, pace, now).ok()?;
        let action = match run.step {
            Step::Verify | Step::Confirm | Step::ConfirmUndo => Action::ReadLive,
            Step::Upload => {
                let lease = self.lease.as_ref()?;
                Action::Upload {
                    seq: lease.seq,
                    commit: lease.commit.clone(),
                }
            }
            Step::Switch => {
                let version = run.version.clone()?;
                self.check(run.token, version.clone(), now).ok()?;
                Action::Switch(version)
            }
            Step::Smoke => {
                let version = run.version.clone()?;
                self.check(run.token, version.clone(), now).ok()?;
                Action::Smoke(version)
            }
            Step::Undo => Action::Switch(run.before.clone()?),
        };
        let task = Task {
            token: run.token,
            step: run.step,
            action,
        };
        if run.spent() {
            // Every try stopped before it answered.
            let why = Report::Failed("it stopped before it answered".into());
            self.report(&task, why, pace, now).ok()?;
            return None;
        }
        let saved = self.run.as_mut()?;
        saved.due = now + pace.lease / 3;
        saved.tries += 1;
        if matches!(task.action, Action::Switch(_)) {
            saved.switches += 1;
        }
        Some(task)
    }

    /// Takes in what came of `task`. `Some` when that ends the deploy.
    ///
    /// # Errors
    ///
    /// [`Stale`] when the deploy has since lost its lease or moved on.
    pub fn report(
        &mut self,
        task: &Task,
        report: Report,
        pace: Pace,
        now: Millis,
    ) -> Result<Option<Outcome>, Stale> {
        self.holds(task.token, now)?;
        let seq = self.lease.as_ref().ok_or(Stale)?.seq;
        let (live, doubt) = (self.live.clone(), self.doubt.clone());
        let run = self
            .run
            .as_mut()
            .filter(|r| r.token == task.token && r.step == task.step)
            .ok_or(Stale)?;
        let next = match (task.step, report) {
            (Step::Verify, Report::Live(found)) => {
                run.read(found, live.as_ref(), doubt.as_ref(), seq)
            }
            (Step::Upload, Report::Uploaded(version)) => {
                run.version = Some(version);
                Next::Go(Step::Switch)
            }
            (Step::Switch, Report::Switched) => Next::Go(Step::Confirm),
            (Step::Confirm, Report::Live(found)) => run.confirm(found.as_ref()),
            (Step::Smoke, Report::Healthy) => match run.version.clone() {
                Some(version) => Next::End(Outcome::Live { version }),
                None => broken("no version to record"),
            },
            (Step::Undo, Report::Switched) => Next::Go(Step::ConfirmUndo),
            (Step::ConfirmUndo, Report::Live(found)) => run.confirm_undo(found.as_ref()),
            (_, Report::Failed(why)) => run.error(why),
            (step, _) => run.error(format!("the wrong answer to {step:?}")),
        };
        match next {
            Next::Go(step) => run.go(step, now),
            Next::Again => run.due = now + pace.retry,
            Next::End(outcome) => {
                self.complete(task.token, outcome.clone(), now)?;
                return Ok(Some(outcome));
            }
        }
        Ok(None)
    }
}
