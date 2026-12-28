//! A pretend Cloudflare, and a Worker that can stop at any step.

use super::*;
use crate::run::{Action, Report, Step, Task};
use crate::target::Target;

#[derive(Default)]
pub struct Cloud {
    pub live: Option<VersionId>,
    pub uploads: u32,
    /// Every version made live, in order.
    pub switches: Vec<VersionId>,
    /// Commits whose smoke test fails.
    pub sick: Vec<Seq>,
    /// Versions Cloudflare won't make live.
    pub stuck: Vec<VersionId>,
}

impl Cloud {
    pub fn act(&mut self, action: &Action) -> Report {
        match action {
            Action::ReadLive => Report::Live(self.live.clone()),
            Action::Upload { seq, .. } => {
                self.uploads += 1;
                Report::Uploaded(version(&format!("v{seq}-{}", self.uploads)))
            }
            Action::Switch(to) => {
                if self.stuck.contains(to) {
                    return Report::Failed("stuck".into());
                }
                self.live = Some(to.clone());
                self.switches.push(to.clone());
                Report::Switched
            }
            Action::Smoke(of) => {
                let sick = |seq: &Seq| of.to_string().starts_with(&format!("v{seq}-"));
                if self.sick.iter().any(sick) {
                    Report::Failed("sick".into())
                } else {
                    Report::Healthy
                }
            }
        }
    }
}

/// How the Worker stops at one task.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stop {
    /// Before the call went out.
    Before,
    /// After it worked, before the answer was saved.
    After,
}

pub struct World {
    pub target: Target,
    pub cloud: Cloud,
    pub now: Millis,
    pub steps: Vec<Step>,
}

impl World {
    pub fn new() -> Self {
        Self {
            target: Target::default(),
            cloud: Cloud::default(),
            now: T0,
            steps: vec![],
        }
    }

    /// The next task, going forward in time to it. `None` when nothing is
    /// left to do.
    pub fn next(&mut self) -> Option<Task> {
        for _ in 0..100 {
            self.now = self.now.max(self.target.wake_at()?);
            self.target.start(&Needs::new(), PACE, self.now);
            if let Some(task) = self.target.next(PACE, self.now) {
                self.steps.push(task.step);
                return Some(task);
            }
        }
        panic!("never settles: {:?}", self.target);
    }

    pub fn act(&mut self, task: &Task) {
        let report = self.cloud.act(&task.action);
        self.now += 1000;
        let _ = self.target.report(task, report, PACE, self.now);
    }

    /// Runs until nothing is left to do. The Worker stops at task `at` and
    /// is back `away` later.
    pub fn settle(&mut self, stop: Option<(usize, Stop, Millis)>) {
        for n in 0..200 {
            let Some(task) = self.next() else { return };
            match stop {
                Some((at, how, away)) if at == n => {
                    if how == Stop::After {
                        let _ = self.cloud.act(&task.action);
                    }
                    self.now += away;
                }
                _ => self.act(&task),
            }
        }
        panic!("never settles: {:?}", self.target);
    }

    pub fn deploy(&mut self, seq: Seq) {
        self.target.want(wanted(seq), self.now);
        self.settle(None);
    }

    pub fn live_seq(&self) -> Option<Seq> {
        self.target.live.as_ref().map(|l| l.seq)
    }

    /// The record and what is really live agree.
    pub fn agrees(&self) -> bool {
        self.target.live.as_ref().map(|l| &l.version) == self.cloud.live.as_ref()
    }
}
