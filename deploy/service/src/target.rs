//! One target's lease, order and pin: every rule about who may put which
//! version live. One Durable Object keeps one [`Target`] and handles one
//! call at a time, and no call here waits on anything, so checking and
//! taking the lease is one step.

use std::collections::BTreeMap;

use events_envelope::CommitId;
use serde::{Deserialize, Serialize};

use crate::name::{Holder, Millis, Seq, TargetName, Token, VersionId};
use crate::run::Run;

/// The live version each dependency must have reached first.
pub type Needs = BTreeMap<TargetName, Seq>;

/// How many finished deploys a target remembers.
const REMEMBERED: usize = 20;

/// How long things take, so a test can use seconds for minutes.
#[derive(Debug, Clone, Copy)]
pub struct Pace {
    /// How long a lease lasts without a renewal.
    pub lease: Millis,
    /// How long to wait before trying again.
    pub retry: Millis,
}

impl Default for Pace {
    fn default() -> Self {
        Self {
            lease: 15 * 60_000,
            retry: 30_000,
        }
    }
}

/// One commit to put live.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Wanted {
    pub seq: Seq,
    pub commit: CommitId,
    /// Only the dependencies this change needs, each with the `seq` it needs.
    #[serde(default)]
    pub needs: Needs,
}

/// The version that serves people, and the commit it came from.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Live {
    pub seq: Seq,
    pub commit: CommitId,
    pub version: VersionId,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Lease {
    pub token: Token,
    pub holder: Holder,
    pub seq: Seq,
    pub commit: CommitId,
    pub until: Millis,
    /// The version its holder was cleared to make live.
    pub switching: Option<VersionId>,
}

/// Why nothing goes forward until Jim unpins the target.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Pin {
    pub why: String,
    pub at: Millis,
}

/// How a deploy ended.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Outcome {
    /// Live, and its smoke test passed.
    Live { version: VersionId },
    /// It never went live, so nothing changed.
    Failed { why: String },
    /// Its smoke test failed and the version before it is live again.
    RolledBack { why: String },
    /// What is live isn't known, or isn't a version this service put there.
    Broken { why: String },
    /// Its lease ran out. Only the target itself says this.
    Expired,
}

/// One finished deploy.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Past {
    pub token: Token,
    pub holder: Holder,
    pub seq: Seq,
    pub ended: Millis,
    pub outcome: Outcome,
}

/// The answer to `acquire`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Answer {
    Granted {
        token: Token,
        until: Millis,
        /// The last lease ran out, so read what is live before changing it.
        verify: bool,
    },
    /// This commit or a newer one is already live: nothing to do.
    Superseded,
    /// These dependencies haven't reached the `seq` it needs.
    Wait {
        on: Vec<TargetName>,
    },
    Pinned {
        why: String,
    },
    Held {
        by: Holder,
        until: Millis,
    },
}

/// The token isn't the current lease's: stop, and change nothing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stale;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Target {
    /// The last version that went live and passed its smoke test.
    pub live: Option<Live>,
    /// The version a lost lease was making live. It may be live or not, so
    /// the next deploy finds out before it changes anything.
    pub doubt: Option<Live>,
    /// What is live isn't known.
    pub unknown: bool,
    pub pin: Option<Pin>,
    /// The newest commit to put live, once nothing is in its way.
    pub wanted: Option<Wanted>,
    pub lease: Option<Lease>,
    /// The service's own deploy under that lease. A job elsewhere that holds
    /// the lease has none here.
    pub run: Option<Run>,
    tokens: Token,
    /// When to look at `wanted` again.
    retry_at: Millis,
    pub past: Vec<Past>,
}

impl Target {
    /// Asks for `wanted` to go live. Only the newest stays, so commits that
    /// land together deploy once; what the older ones needed still counts,
    /// because the newest carries their code too. Asking twice changes
    /// nothing.
    pub fn want(&mut self, new: Wanted, now: Millis) {
        self.expire(now);
        let live = self.live.as_ref().map_or(0, |l| l.seq);
        let running = self.run.as_ref().and(self.lease.as_ref());
        if new.seq <= live || running.is_some_and(|l| new.seq <= l.seq) {
            return;
        }
        let old = self.wanted.take();
        let (mut newest, other) = match old {
            Some(old) if old.seq >= new.seq => (old, Some(new)),
            old => (new, old),
        };
        for (target, seq) in other.into_iter().flat_map(|w| w.needs) {
            let need = newest.needs.entry(target).or_default();
            *need = seq.max(*need);
        }
        self.wanted = Some(newest);
        self.retry_at = now;
    }

    /// Takes the lease for `wanted`, or says why not. `reached` is the live
    /// `seq` of each dependency. The same holder asking again for the same
    /// commit gets the lease it has.
    pub fn acquire(
        &mut self,
        holder: Holder,
        wanted: &Wanted,
        reached: &Needs,
        pace: Pace,
        now: Millis,
    ) -> Answer {
        self.expire(now);
        if let Some(lease) = &self.lease {
            return if lease.holder == holder && lease.seq == wanted.seq {
                Answer::Granted {
                    token: lease.token,
                    until: lease.until,
                    verify: self.unknown,
                }
            } else {
                Answer::Held {
                    by: lease.holder.clone(),
                    until: lease.until,
                }
            };
        }
        // A version in doubt may be live, so nothing older than it goes.
        let live = self.live.as_ref().is_some_and(|l| wanted.seq <= l.seq);
        let doubted = self.doubt.as_ref().is_some_and(|d| wanted.seq < d.seq);
        if live || doubted {
            return Answer::Superseded;
        }
        if let Some(pin) = &self.pin {
            return Answer::Pinned {
                why: pin.why.clone(),
            };
        }
        let on: Vec<_> = wanted
            .needs
            .iter()
            .filter(|(target, seq)| reached.get(target).is_none_or(|at| at < *seq))
            .map(|(target, _)| target.clone())
            .collect();
        if !on.is_empty() {
            return Answer::Wait { on };
        }
        self.tokens += 1;
        let until = now + pace.lease;
        self.lease = Some(Lease {
            token: self.tokens,
            holder,
            seq: wanted.seq,
            commit: wanted.commit.clone(),
            until,
            switching: None,
        });
        Answer::Granted {
            token: self.tokens,
            until,
            verify: self.unknown,
        }
    }

    fn held(&mut self, token: Token, now: Millis) -> Result<&mut Lease, Stale> {
        self.expire(now);
        self.lease
            .as_mut()
            .filter(|l| l.token == token)
            .ok_or(Stale)
    }

    /// Whether `token` still holds the lease.
    ///
    /// # Errors
    ///
    /// [`Stale`] when it doesn't.
    pub fn holds(&mut self, token: Token, now: Millis) -> Result<(), Stale> {
        self.held(token, now).map(|_| ())
    }

    /// Gives the lease its full time again.
    ///
    /// # Errors
    ///
    /// [`Stale`] when the lease isn't this token's any more.
    pub fn renew(&mut self, token: Token, pace: Pace, now: Millis) -> Result<Millis, Stale> {
        let lease = self.held(token, now)?;
        lease.until = now + pace.lease;
        Ok(lease.until)
    }

    /// Clears the holder to make `version` live. Call it right before the
    /// switch: if the lease then runs out, the next deploy knows which
    /// version may be live.
    ///
    /// # Errors
    ///
    /// [`Stale`] when the lease isn't this token's any more. Don't switch.
    pub fn check(&mut self, token: Token, version: VersionId, now: Millis) -> Result<(), Stale> {
        self.held(token, now)?.switching = Some(version);
        Ok(())
    }

    /// Records how the deploy ended and gives the lease back.
    ///
    /// # Errors
    ///
    /// [`Stale`] when the lease isn't this token's any more, or it says a
    /// version is live that [`Target::check`] never cleared. Nothing is
    /// recorded.
    pub fn complete(&mut self, token: Token, outcome: Outcome, now: Millis) -> Result<(), Stale> {
        let lease = self.held(token, now)?.clone();
        match &outcome {
            Outcome::Live { version } => {
                if lease.switching.as_ref() != Some(version) {
                    return Err(Stale);
                }
                self.live = Some(Live {
                    seq: lease.seq,
                    commit: lease.commit.clone(),
                    version: version.clone(),
                });
                self.known();
            }
            Outcome::Failed { .. } => {
                // Whoever cleared a switch may have made it, so only a
                // deploy that never got there leaves the record certain.
                if let Some(version) = lease.switching.clone() {
                    self.doubted(&lease, version);
                }
            }
            Outcome::RolledBack { why } => {
                self.known();
                self.pin(why.clone(), now);
            }
            Outcome::Broken { why } => {
                self.unknown = true;
                self.pin(why.clone(), now);
            }
            Outcome::Expired => return Err(Stale),
        }
        self.end(lease, outcome, now);
        Ok(())
    }

    /// What is live is the recorded version for certain.
    pub(crate) fn known(&mut self) {
        self.unknown = false;
        self.doubt = None;
    }

    fn doubted(&mut self, lease: &Lease, version: VersionId) {
        self.unknown = true;
        self.doubt = Some(Live {
            seq: lease.seq,
            commit: lease.commit.clone(),
            version,
        });
    }

    fn end(&mut self, lease: Lease, outcome: Outcome, now: Millis) {
        self.lease = None;
        self.run = None;
        self.retry_at = now;
        self.past.push(Past {
            token: lease.token,
            holder: lease.holder,
            seq: lease.seq,
            ended: now,
            outcome,
        });
        let extra = self.past.len().saturating_sub(REMEMBERED);
        self.past.drain(..extra);
    }

    /// Ends a lease whose time is up. What is live is then unknown, and the
    /// service's own deploy is wanted again.
    pub fn expire(&mut self, now: Millis) {
        let Some(lease) = self.lease.take_if(|l| l.until <= now) else {
            return;
        };
        self.unknown = true;
        // A switch it was cleared for may still have happened. An earlier
        // doubt stays when this lease never got that far.
        if let Some(version) = lease.switching.clone() {
            self.doubted(&lease, version);
        }
        let again = self.run.take().map(|_| Wanted {
            seq: lease.seq,
            commit: lease.commit.clone(),
            // Met already, or the lease would not have been granted.
            needs: Needs::new(),
        });
        self.end(lease, Outcome::Expired, now);
        if let Some(again) = again {
            self.want(again, now);
        }
    }

    /// Holds the target where it is until [`Target::unpin`]. The first
    /// reason stays.
    pub fn pin(&mut self, why: String, now: Millis) {
        self.pin.get_or_insert(Pin { why, at: now });
    }

    /// Lets deploys go forward again. Only Jim's to call.
    pub fn unpin(&mut self, now: Millis) {
        self.pin = None;
        self.retry_at = now;
    }

    /// Starts the service's own deploy of what is wanted, if nothing is in
    /// its way.
    pub fn start(&mut self, reached: &Needs, pace: Pace, now: Millis) -> Option<Answer> {
        self.expire(now);
        if self.lease.is_some() || self.retry_at > now {
            return None;
        }
        let wanted = self.wanted.clone()?;
        let holder = Holder::try_from(format!("deploy:{}", wanted.seq)).ok()?;
        let answer = self.acquire(holder, &wanted, reached, pace, now);
        match &answer {
            Answer::Granted { token, .. } => {
                self.wanted = None;
                self.run = Some(Run::new(*token, now));
            }
            Answer::Superseded => self.wanted = None,
            _ => self.retry_at = now + pace.retry,
        }
        Some(answer)
    }

    /// When something here is next due, if anything is.
    #[must_use]
    pub fn wake_at(&self) -> Option<Millis> {
        let lease = self.lease.as_ref().map(|l| l.until);
        let run = self.run.as_ref().map(Run::due);
        // A pin ends by a call, not by time.
        let waiting = self.wanted.is_some() && self.lease.is_none() && self.pin.is_none();
        [lease, run, waiting.then_some(self.retry_at)]
            .into_iter()
            .flatten()
            .min()
    }
}
