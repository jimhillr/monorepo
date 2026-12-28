//! A count of what the checker has verified and refused in this process,
//! so a build can report it (decision 0026, point 5: a fact whose
//! certificate fails is dropped and the build reports it).

use std::sync::Mutex;

use bear_down_core::Team;

use crate::certificate::Size;
use crate::check::Refusal;
use crate::claim::Kind;
use crate::field::Goal;

/// What has been checked since the last [`take`].
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Tally {
    /// Facts whose certificates verified.
    pub verified: u32,
    /// The size of those certificates, added up.
    pub size: Size,
    /// The biggest one.
    pub biggest: u32,
    /// Finishes that verified: proofs that a goal is not clinched, or not
    /// out of reach.
    pub finishes: u32,
    /// Goals the search called open without a finish to show for it.
    pub unshown: u32,
    /// The facts and finishes that were refused and so not published, one
    /// line each.
    pub dropped: Vec<String>,
}

impl Tally {
    /// One line for a build's log.
    pub fn line(&self) -> String {
        format!(
            "clinch: {} facts verified ({} steps, {} splits, biggest {}), {} finishes verified, {} open without a finish, {} dropped",
            self.verified,
            self.size.nodes,
            self.size.splits,
            self.biggest,
            self.finishes,
            self.unshown,
            self.dropped.len()
        )
    }
}

static TALLY: Mutex<Option<Tally>> = Mutex::new(None);

fn with(change: impl FnOnce(&mut Tally)) {
    // A count is still worth having after another thread panicked.
    let mut tally = TALLY
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    change(tally.get_or_insert_with(Tally::default));
}

/// Counts one fact's check.
pub fn count(team: Team, goal: Goal, kind: &Kind, checked: &Result<Size, Refusal>) {
    with(|tally| match checked {
        Ok(size) => {
            tally.verified += 1;
            tally.size = tally.size.plus(*size);
            tally.biggest = tally.biggest.max(size.nodes);
        }
        Err(refusal) => tally.dropped.push(format!(
            "{team} {}: {kind:?} dropped, {refusal}",
            goal.key()
        )),
    });
}

/// Counts one finish's check, or a goal left open without one.
pub fn count_finish(team: Team, goal: Goal, checked: Option<&Result<(), Refusal>>) {
    with(|tally| match checked {
        Some(Ok(())) => tally.finishes += 1,
        Some(Err(refusal)) => tally.dropped.push(format!(
            "{team} {}: a finish dropped, {refusal}",
            goal.key()
        )),
        None => tally.unshown += 1,
    });
}

/// Records a proof of a side in game `id` that the checker refused.
pub fn drop_side(team: Team, id: &str, refusal: &crate::side::Refusal) {
    with(|tally| {
        tally
            .dropped
            .push(format!("{team} {id}: a side dropped, {refusal}"));
    });
}

/// The count so far, which starts again from nothing.
pub fn take() -> Tally {
    TALLY
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .take()
        .unwrap_or_default()
}
