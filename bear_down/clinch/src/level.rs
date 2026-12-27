//! Whether two teams' strength of victory can end exactly level, so that
//! strength of schedule decides between them (Jim, 2026-12-27: "Only when a
//! tie is possible for sure"). No likelihood and no overlap of ranges: it is
//! possible only when a whole finish is found in which the standings code
//! itself goes past strength of victory.
//!
//! With the two teams' own games fixed, the margin is a sum with one term
//! for each game left ([`crate::margin`]), so the sums the last games can
//! still reach are listed exactly, and a finish that ends on zero is built
//! by keeping to them. The search for that finish isn't trusted: the finish
//! is played out ([`crate::strength::decided_at`]).

use std::collections::BTreeSet;

use bear_down_core::{Outcome, Step, Team};

use crate::field::{Allowed, Field, Goal};
use crate::margin::{Margin, Range, Strength};
use crate::rules::{OUTCOMES, played};
use crate::strength::{decided_at, tie_step};
use crate::strength_range::{after, end};
use crate::week::Result;

/// The most games the two may have open between them.
const MOST_OPEN: usize = 6;

/// The finishes built for one way their own games can go before giving up on
/// showing one. A third team level with the two can spoil some.
const MOST_BUILT: usize = 200;

/// What happens when two teams' strength of victory ends level.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Level {
    /// It is level in every finish, not only in some.
    pub always: bool,
    /// How many more wins the teams `rival` beat need than the teams `team`
    /// beat, over the games neither plays in, for the two to end level: a
    /// team beaten twice counts twice, a tied game half. Below zero it is
    /// the teams `team` beat that need them. Level just when that is so.
    /// `None` when it isn't one whole number for every finish.
    pub gap: Option<i64>,
    /// Who then wins on strength of schedule in every such finish, or
    /// `None` when that can still go either way.
    pub winner: Option<Team>,
    /// Such a finish, for the games left once the results are in.
    pub finish: Vec<Outcome>,
}

/// Whether `team` and `rival`, level on record with `results` in, can end
/// level on strength of victory with `goal` at stake. `None` when no finish
/// shows it. Only finishes without a tied game are looked for, as in
/// [`crate::ways`]; `always`, `gap` and `winner` hold with tied games too.
pub fn level(
    field: &Field,
    team: Team,
    goal: Goal,
    rival: Team,
    results: &[Result],
) -> Option<Level> {
    let season = after(field, results)?;
    let open: Vec<usize> = (0..season.left.len())
        .filter(|&index| season.left[index].has(team) || season.left[index].has(rival))
        .collect();
    if open.len() > MOST_OPEN {
        return None;
    }
    let mut dice = 88_172_645_463_325_252;
    let mut finish = None;
    let mut always = true;
    let mut gaps = Vec::new();
    let mut winners = Vec::new();
    for picked in 0..3_usize.pow(u32::try_from(open.len()).ok()?) {
        let mut allowed = vec![Allowed::ANY; season.left.len()];
        let mut rest = picked;
        for &index in &open {
            allowed[index] = Allowed::only(OUTCOMES[rest % 3]);
            rest /= 3;
        }
        if end(&season, team, &allowed) != end(&season, rival, &allowed) {
            continue;
        }
        let race = Race::new(&season, team, rival, &allowed);
        if race.settled_before() {
            continue;
        }
        gaps.push(race.gap());
        let range = race.victory.range(&season, &allowed)?;
        always &= range == Range::LEVEL;
        if range.low > 0 || range.high < 0 {
            continue;
        }
        winners.push(race.winner());
        finish = finish.or_else(|| race.finish(goal, &mut dice));
    }
    Some(Level {
        always,
        gap: agreed(&gaps),
        winner: agreed(&winners),
        finish: finish?,
    })
}

/// What all of `found` say, when they say the same.
fn agreed<T: Copy + PartialEq>(found: &[Option<T>]) -> Option<T> {
    let first = found.first().copied().flatten()?;
    found.iter().all(|one| *one == Some(first)).then_some(first)
}

/// The two teams with one result for each of their own games.
struct Race<'a> {
    season: &'a Field,
    team: Team,
    rival: Team,
    allowed: &'a [Allowed],
    victory: Margin,
    schedule: Margin,
    /// The wins each ends on.
    wins: [u32; 2],
}

impl<'a> Race<'a> {
    fn new(season: &'a Field, team: Team, rival: Team, allowed: &'a [Allowed]) -> Self {
        // The margins read only the two teams' own games.
        let standings = played(season, |index| {
            allowed[index].single().unwrap_or(Outcome::HomeWin)
        });
        let margin = |kind| Margin::new(&standings, team, rival, kind);
        Race {
            season,
            team,
            rival,
            allowed,
            victory: margin(Strength::Victory),
            schedule: margin(Strength::Schedule),
            wins: [team, rival].map(|who| standings.record(who).wins),
        }
    }

    /// Whether a step before strength of victory separates the two. Those
    /// read only their own games, so one finish says it for all of them.
    fn settled_before(&self) -> bool {
        [Outcome::HomeWin, Outcome::AwayWin].iter().any(|&fill| {
            let results: Vec<Outcome> = self
                .allowed
                .iter()
                .map(|allowed| allowed.single().unwrap_or(fill))
                .collect();
            let step = tie_step(self.season, self.team, self.rival, &results);
            step.is_some_and(|step| {
                !matches!(
                    step,
                    None | Some(Step::StrengthOfVictory | Step::StrengthOfSchedule)
                )
            })
        })
    }

    /// [`Level::gap`]. With as many wins each, the margin is that many
    /// times the lead in wins of the teams beaten.
    fn gap(&self) -> Option<i64> {
        let [ours, theirs] = self.wins.map(i64::from);
        if ours != theirs || ours == 0 {
            return None;
        }
        let points = self.season.points.iter().map(|&points| i64::from(points));
        let now: i64 = self
            .victory
            .weights
            .iter()
            .zip(points)
            .map(|(w, p)| w * p)
            .sum();
        let fixed: i64 = (self.allowed.iter().enumerate())
            .filter_map(|(index, allowed)| Some((index, allowed.single()?)))
            .map(|(index, outcome)| self.victory.term(self.season, index, outcome))
            .sum();
        let halves = 2 * ours;
        let lead = now + fixed;
        (lead % halves == 0).then_some(lead / halves)
    }

    /// Who wins on strength of schedule whenever strength of victory is
    /// level. Any multiple of a margin that is then zero may be added to
    /// strength of schedule's, so one sum that stays above zero in every
    /// finish proves it. The multiples worth trying are those at which one
    /// game's best result changes sides.
    fn winner(&self) -> Option<Team> {
        let swing = |margin: &Margin, index: usize| {
            margin.term(self.season, index, Outcome::HomeWin)
                - margin.term(self.season, index, Outcome::AwayWin)
        };
        let open = (0..self.allowed.len()).filter(|&i| self.allowed[i].single().is_none());
        let tried: BTreeSet<(i64, i64)> = open
            .map(|index| (swing(&self.schedule, index), swing(&self.victory, index)))
            .filter(|&(_, victory)| victory != 0)
            .map(|(schedule, victory)| (victory.abs(), -schedule * victory.signum()))
            .chain([(1, 0)])
            .collect();
        tried.into_iter().find_map(|(times, victories)| {
            let mut sum = Margin { weights: [0; 32] };
            for (index, weight) in sum.weights.iter_mut().enumerate() {
                *weight =
                    times * self.schedule.weights[index] + victories * self.victory.weights[index];
            }
            let Range { low, high } = sum.range(self.season, self.allowed)?;
            match (low > 0, high < 0) {
                (true, _) => Some(self.team),
                (_, true) => Some(self.rival),
                _ => None,
            }
        })
    }

    /// A finish without another tied game in which the two end level on
    /// strength of victory and only one of them reaches `goal`.
    fn finish(&self, goal: Goal, dice: &mut u64) -> Option<Vec<Outcome>> {
        let count = self.allowed.len();
        let choices = |index: usize| {
            let single = self.allowed[index].single();
            let either = [Outcome::HomeWin, Outcome::AwayWin];
            either
                .into_iter()
                .filter(move |_| single.is_none())
                .chain(single)
        };
        let term = |index, outcome| self.victory.term(self.season, index, outcome);
        // What the games from each one on can still add up to the end from,
        // so that the whole margin ends on zero.
        let mut from: Vec<BTreeSet<i64>> = vec![BTreeSet::from([0])];
        for index in (0..count).rev() {
            let next = from.last()?;
            let sums = choices(index)
                .flat_map(|outcome| next.iter().map(move |sum| sum - term(index, outcome)))
                .collect();
            from.push(sums);
        }
        from.reverse();
        let points = self.season.points.iter().map(|&points| i64::from(points));
        let start: i64 = self
            .victory
            .weights
            .iter()
            .zip(points)
            .map(|(w, p)| w * p)
            .sum();
        if !from.first()?.contains(&start) {
            return None;
        }
        (0..MOST_BUILT).find_map(|_| {
            let mut sum = start;
            let mut results = Vec::with_capacity(count);
            for index in 0..count {
                let on: Vec<Outcome> = choices(index)
                    .filter(|&outcome| from[index + 1].contains(&(sum + term(index, outcome))))
                    .collect();
                *dice ^= *dice << 13;
                *dice ^= *dice >> 7;
                *dice ^= *dice << 17;
                let last = on.len().checked_sub(1)?;
                let outcome = on[if *dice >> 63 == 0 { 0 } else { last }];
                sum += term(index, outcome);
                results.push(outcome);
            }
            let past = |step| matches!(step, None | Some(Step::StrengthOfSchedule));
            let (team, rival) = (self.team, self.rival);
            decided_at(self.season, team, goal, rival, &results, past).then_some(results)
        })
    }
}
