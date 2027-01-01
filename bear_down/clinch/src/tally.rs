//! A count of what the checker has verified and refused in this process,
//! so a build can report it (decision 0026, point 5: a fact whose
//! certificate fails is dropped and the build reports it).

use std::sync::Mutex;

use bear_down_core::Team;

use crate::certificate::Size;
use crate::check::Refusal;
use crate::claim::Kind;
use crate::field::{DIVISION_SEEDS, Field, Goal};
use crate::side::Answer;
use crate::tight::{Limit, Tight};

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
    /// Why each number a page shows isn't lower.
    pub numbers: Numbers,
    /// The facts and finishes that were refused and so not published, one
    /// line each.
    pub dropped: Vec<String>,
    /// What came of each game asked about for a side.
    pub sides: Sides,
    /// Why no side was asked for, when the curve isn't for the season.
    pub no_sides: Option<String>,
}

/// Numbers a page shows, by why each isn't lower (decision 0026, point 7).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Numbers {
    /// A finish that verified reaches one fewer and isn't In.
    pub tight: u32,
    /// One fewer is about the same finishes, by the search's word.
    pub say_the_same: u32,
    /// The search ran out of time, or stopped at a tie it can't settle.
    pub unknown: u32,
    /// Of all of these, the numbers of a seed that takes some of the other
    /// divisions and not all: which ones is the search's choice, the one
    /// with the smallest magic number of every choice.
    pub chosen_divisions: u32,
}

/// Games asked about for a proven side, by answer (decision 0027).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Sides {
    pub every_finish: u32,
    pub curve: u32,
    pub cannot_matter: u32,
    pub not_proven: u32,
    pub out_of_time: u32,
}

impl Tally {
    /// One line for a build's log.
    pub fn line(&self) -> String {
        format!(
            "clinch: {} facts verified ({} steps, {} splits, biggest {}), {} finishes verified, {} open without a finish, {} numbers shown to go no lower, {} say the same one lower, {} may go lower ({} of the three are against divisions the search chose), {} dropped",
            self.verified,
            self.size.nodes,
            self.size.splits,
            self.biggest,
            self.finishes,
            self.unshown,
            self.numbers.tight,
            self.numbers.say_the_same,
            self.numbers.unknown,
            self.numbers.chosen_divisions,
            self.dropped.len()
        )
    }

    /// The line on the sides, when any game was asked about.
    pub fn sides_line(&self) -> Option<String> {
        let sides = self.sides;
        (sides != Sides::default()).then(|| {
            format!(
                "clinch: {} sides proven ({} right in every finish, {} on the curve), {} games can't matter, {} not proven, {} ran out of time",
                sides.every_finish + sides.curve,
                sides.every_finish,
                sides.curve,
                sides.cannot_matter,
                sides.not_proven,
                sides.out_of_time
            )
        })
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

/// Counts why one number isn't lower, with the check of the finish that
/// shows it.
pub fn count_limit(
    field: &Field,
    team: Team,
    goal: Goal,
    limit: &Limit,
    checked: Option<Result<(), Refusal>>,
) {
    let seed = goal.seed(field.wild_cards);
    with(|tally| {
        let numbers = &mut tally.numbers;
        let listed = matches!(limit.kind, Kind::AllOf(_) | Kind::WinningOut(_));
        numbers.chosen_divisions += u32::from(listed && (2..DIVISION_SEEDS).contains(&seed));
        match (checked, &limit.why) {
            (Some(Ok(())), _) => numbers.tight += 1,
            (None, Tight::SaysTheSame) => numbers.say_the_same += 1,
            (None, _) => numbers.unknown += 1,
            (Some(Err(refusal)), _) => {
                numbers.unknown += 1;
                tally.dropped.push(format!(
                    "{team} {}: a finish for {:?} dropped, {refusal}",
                    goal.key(),
                    limit.kind
                ));
            }
        }
    });
}

/// Counts what came of one game asked about for a side.
pub fn count_side(answer: &Answer) {
    with(|tally| {
        let sides = &mut tally.sides;
        *match answer {
            Answer::RootFor(side) if side.every_finish => &mut sides.every_finish,
            Answer::RootFor(_) => &mut sides.curve,
            Answer::CannotMatter => &mut sides.cannot_matter,
            Answer::NotProven => &mut sides.not_proven,
            Answer::OutOfTime => &mut sides.out_of_time,
        } += 1;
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

/// Records why no side can be proven this season.
pub fn no_sides(why: &str) {
    with(|tally| tally.no_sides = Some(why.to_string()));
}

/// The count so far, which starts again from nothing.
pub fn take() -> Tally {
    TALLY
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .take()
        .unwrap_or_default()
}
