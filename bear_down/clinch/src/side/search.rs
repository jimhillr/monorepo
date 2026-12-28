//! Looks for a proof. Clever, and not trusted: [`crate::side::check`] adds
//! up whatever this hands over.
//!
//! It goes through our team's own games, then those of the teams that can
//! still finish level with it, until nothing but strength of victory is left
//! or the game can't matter. A branch less likely than the cut ends early on
//! what records say, which counts against the pick.

use std::cmp::Reverse;

use bear_down_core::Team;

use crate::field::Field;
use crate::side::check::Step;
use crate::side::level;
use crate::side::odds::Odds;
use crate::side::position::{Position, RESULTS, Race};
use crate::side::sum::SURE;

/// A proof.
#[derive(Debug, Clone)]
pub(crate) struct Found {
    pub proof: Vec<Step>,
    /// Whether a branch ended early.
    pub cut: bool,
    /// How likely the branches that did are, together.
    pub left_out: f64,
    /// How much work it took.
    pub work: usize,
}

/// A tree that ends branches less likely than `cut`, or `None` when that is
/// more than `most` work.
pub(crate) fn search(
    field: &Field,
    odds: &Odds,
    team: Team,
    game: usize,
    cut: f64,
    most: usize,
) -> Option<Found> {
    let mut hunt = Hunt {
        position: Position::new(field, team, game),
        odds,
        proof: Vec::new(),
        cut,
        most,
        work: 0,
        was_cut: false,
        left_out: 0.0,
    };
    hunt.below(1.0);
    (hunt.work < most).then_some(Found {
        cut: hunt.was_cut,
        left_out: hunt.left_out,
        work: hunt.work,
        proof: hunt.proof,
    })
}

struct Hunt<'a> {
    position: Position<'a>,
    odds: &'a Odds,
    proof: Vec<Step>,
    cut: f64,
    /// The most work to do, and how much is done: a step or a set of margins
    /// is one.
    most: usize,
    work: usize,
    was_cut: bool,
    left_out: f64,
}

#[allow(clippy::cast_precision_loss)]
fn likely(chance: i64) -> f64 {
    chance as f64 / SURE as f64
}

impl Hunt<'_> {
    /// Adds the steps below the position it is at, which is reached with
    /// `chance`.
    fn below(&mut self, chance: f64) {
        self.work += 1;
        let races = RESULTS.map(|outcome| self.position.race(outcome));
        let [home, away] = races.map(|race| race.seeds);
        if home.0 == home.1 && away.0 == away.1 {
            self.proof.push(Step::Records);
            return;
        }
        if self.position.is_out_of_reach(races) {
            self.proof.push(Step::OutOfReach);
            return;
        }
        if chance < self.cut || self.work >= self.most {
            self.was_cut = true;
            self.left_out += chance;
            self.proof.push(Step::Records);
            return;
        }
        let Some(game) = self.next(races) else {
            let most = level::MOST_SETS.min(self.most.saturating_sub(self.work));
            if let Some((_, sets)) = level::total(&mut self.position, self.odds, most, true) {
                self.work += sets;
                self.proof.push(Step::Level);
                return;
            }
            self.work += most;
            self.was_cut = true;
            self.left_out += chance;
            self.proof.push(Step::Records);
            return;
        };
        self.proof
            .push(Step::Split(u16::try_from(game).unwrap_or(u16::MAX)));
        let home = self.odds.home[game];
        let chances = [likely(home.high), 1.0 - likely(home.low)];
        for (outcome, likely) in RESULTS.into_iter().zip(chances) {
            self.position.give(game, outcome);
            self.below(chance * likely);
            self.position.take_back(game);
        }
    }

    /// The game to go through next: one of ours, then one between two teams
    /// that can still finish level with ours, division rivals before the
    /// rest and better records first.
    fn next(&self, races: [Race; 2]) -> Option<usize> {
        let position = &self.position;
        let left = &position.field.left;
        let open = || (0..left.len()).filter(|&game| position.is_open(game));
        if let Some(ours) = open().find(|&game| left[game].has(position.team)) {
            return Some(ours);
        }
        let undecided = races.iter().filter(|race| race.seeds.0 != race.seeds.1);
        let near: Vec<Team> = position
            .list(undecided.fold(0, |all, race| all | race.near))
            .filter(|&team| !position.is_fixed(team))
            .collect();
        let own = position.team.division();
        let weight = |team: Team| match near.contains(&team) {
            true if team.division() == own => 3,
            true => 2,
            false => 0,
        };
        let most = |game: usize| {
            let playing = near.iter().filter(|&&team| left[game].has(team));
            playing.map(|&team| position.most(team)).max()
        };
        open()
            .filter_map(|game| {
                let both = weight(left[game].home) + weight(left[game].away);
                Some((both, most(game)?, Reverse(game)))
            })
            .max()
            .map(|(_, _, Reverse(game))| game)
    }
}
