//! Playing finishes: one result for every game left, one after the other or
//! all of them.

use bear_down_clinch::Field;
use bear_down_clinch::field::points;
use bear_down_core::{Outcome, Standings, Team};

/// The results a game can have when nothing is left out.
pub const WITH_TIES: [Outcome; 3] = [Outcome::HomeWin, Outcome::AwayWin, Outcome::Tie];

/// The two results nearly every game has.
pub const NO_TIES: [Outcome; 2] = [Outcome::HomeWin, Outcome::AwayWin];

/// A finish, or the part of one played so far.
#[derive(Clone)]
pub struct Finish {
    pub standings: Standings,
    /// The half wins each team took from the games left.
    pub gained: [u32; 32],
    /// The result of each game in [`Field::left`].
    pub results: Vec<Outcome>,
}

impl Finish {
    /// Nothing played yet. A game's result means nothing until it is.
    pub fn start(field: &Field) -> Finish {
        Finish {
            standings: field.standings.clone(),
            gained: [0; 32],
            results: vec![Outcome::Tie; field.left.len()],
        }
    }

    /// The finish with exactly these `results`.
    pub fn of(field: &Field, results: &[Outcome]) -> Finish {
        let mut finish = Finish::start(field);
        for (game, &outcome) in results.iter().enumerate() {
            finish.play(field, game, outcome);
        }
        finish
    }

    /// Plays one game that hasn't been.
    pub fn play(&mut self, field: &Field, game: usize, outcome: Outcome) {
        let left = &field.left[game];
        let (home, away) = points(outcome);
        self.standings.add_result(left.home, left.away, outcome);
        self.gained[left.home.index()] += home;
        self.gained[left.away.index()] += away;
        self.results[game] = outcome;
    }

    /// `team`'s half wins at the end.
    pub fn points(&self, field: &Field, team: Team) -> u32 {
        field.points[team.index()] + self.gained[team.index()]
    }

    /// The results, short enough to paste into a test: `PHI>NYG` for an
    /// Eagles win over the Giants, `KC=LAC` for a tie.
    pub fn words(&self, field: &Field) -> String {
        let games = field.left.iter().zip(&self.results);
        let words: Vec<String> = games
            .map(|(game, outcome)| match outcome {
                Outcome::HomeWin => format!("{}>{}", game.home, game.away),
                Outcome::AwayWin => format!("{}>{}", game.away, game.home),
                Outcome::Tie => format!("{}={}", game.home, game.away),
            })
            .collect();
        words.join(" ")
    }
}

/// Calls `visit` for every way the games in `order` can go from `from`, the
/// last of them changing fastest.
pub fn each(
    field: &Field,
    from: &Finish,
    order: &[usize],
    outcomes: &[Outcome],
    visit: &mut impl FnMut(&Finish),
) {
    let Some((&game, rest)) = order.split_first() else {
        visit(from);
        return;
    };
    for &outcome in outcomes {
        let mut next = from.clone();
        next.play(field, game, outcome);
        each(field, &next, rest, outcomes, visit);
    }
}

/// Which finishes to play, and how.
#[derive(Debug, Clone, Copy)]
pub struct How {
    /// The results each game can have.
    pub outcomes: &'static [Outcome],
    /// The most ways of tossing the coins; see [`crate::places::places`].
    pub tosses: usize,
}

/// A small xorshift, so every run draws the same finishes.
pub struct Dice(u64);

impl Dice {
    /// A run of its own for each `seed`.
    pub fn new(seed: u64) -> Dice {
        Dice(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1)
    }

    /// A number under `sides`.
    pub fn roll(&mut self, sides: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) % sides
    }

    /// A finish drawn at random, about one game in twenty a tie.
    pub fn finish(&mut self, field: &Field) -> Finish {
        let results: Vec<Outcome> = field
            .left
            .iter()
            .map(|_| match self.roll(40) {
                0 | 1 => Outcome::Tie,
                roll if roll % 2 == 0 => Outcome::HomeWin,
                _ => Outcome::AwayWin,
            })
            .collect();
        Finish::of(field, &results)
    }
}
