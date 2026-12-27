//! The rules every proof rests on, kept apart from the search: what a
//! result is worth, the records a team can still end on, when a goal is
//! missed on records alone, and the value of one finish. The search and the
//! checker both read them, and only the checker has to be right.

use bear_down_core::{Outcome, Procedure, Standings, Step, Team, Tiebreak};

use crate::field::{Allowed, DIVISION_SEEDS, Field, Goal, points};

/// Every result a game can have, in the order a split lists its branches.
pub const OUTCOMES: [Outcome; 3] = [Outcome::HomeWin, Outcome::AwayWin, Outcome::Tie];

/// What one finish means for a team's goal (decision 0026, point 1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Value {
    /// The team reaches the goal.
    In,
    /// It comes down to a step no list of results settles: points or a
    /// coin toss.
    Open,
    /// It doesn't.
    Out,
}

/// The fewest and most half wins (home, away) a game can still give.
pub fn range(allowed: Allowed) -> ((u32, u32), (u32, u32)) {
    let mut low = (2, 2);
    let mut high = (0, 0);
    for outcome in OUTCOMES {
        if allowed.allows(outcome) {
            let (home, away) = points(outcome);
            low = (low.0.min(home), low.1.min(away));
            high = (high.0.max(home), high.1.max(away));
        }
    }
    (low, high)
}

/// The fewest and most half wins each team can finish on (Lemma 1 reads
/// them).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Bounds {
    pub low: [u32; 32],
    pub high: [u32; 32],
}

impl Bounds {
    /// Before any game left is counted.
    pub fn start(now: [u32; 32]) -> Bounds {
        Bounds {
            low: now,
            high: now,
        }
    }

    /// Counts one game left between the teams at `home` and `away`. `false`
    /// for a game that is no game (no result allowed, a team against
    /// itself, a team that isn't one) or a count too big to hold, and the
    /// bounds are then not to be used.
    #[must_use]
    pub fn add(&mut self, home: usize, away: usize, allowed: Allowed) -> bool {
        if allowed.is_empty() || home == away || home >= 32 || away >= 32 {
            return false;
        }
        let (low, high) = range(allowed);
        let sums = [
            self.low[home].checked_add(low.0),
            self.low[away].checked_add(low.1),
            self.high[home].checked_add(high.0),
            self.high[away].checked_add(high.1),
        ];
        let [
            Some(low_home),
            Some(low_away),
            Some(high_home),
            Some(high_away),
        ] = sums
        else {
            return false;
        };
        self.low[home] = low_home;
        self.low[away] = low_away;
        self.high[home] = high_home;
        self.high[away] = high_away;
        true
    }

    /// The bounds over every game left in `field`, each with the results
    /// `allowed` leaves it, or `None` when they can't be added up.
    pub fn of(field: &Field, allowed: &[Allowed]) -> Option<Bounds> {
        if allowed.len() != field.left.len() {
            return None;
        }
        let mut bounds = Bounds::start(field.points);
        for (game, &allowed) in field.left.iter().zip(allowed) {
            if !bounds.add(game.home.index(), game.away.index(), allowed) {
                return None;
            }
        }
        Some(bounds)
    }
}

/// Whether `team` misses `goal` when exactly the teams `ahead` names finish
/// ahead of it. Naming more teams never turns a miss into a make, so naming
/// every team that could be level or ahead is the safe way to ask "can it
/// miss", and naming only the teams that are surely ahead the safe way to
/// ask "has it missed".
pub fn missed(team: Team, goal: Goal, wild_cards: usize, ahead: impl Fn(Team) -> bool) -> bool {
    let count = |division: bear_down_core::Division| {
        division
            .teams()
            .into_iter()
            .filter(|&other| other != team && ahead(other))
            .count()
    };
    let own = count(team.division()) > 0;
    let counts = || team.conference().divisions().into_iter().map(count);
    let seed = goal.seed(wild_cards);
    if seed <= DIVISION_SEEDS {
        // A division with a team ahead has its winner ahead, so each one
        // takes a seed before this team gets one.
        own || counts().filter(|&count| count > 0).count() >= seed
    } else {
        // Of the teams ahead in each division one is its winner, and the
        // rest need wild cards before this team gets one.
        let gone: usize = counts().map(|count| count.saturating_sub(1)).sum();
        own && gone >= seed - DIVISION_SEEDS
    }
}

/// Whether the records alone leave room for `team` to end on exactly
/// `seed`, when the teams `sure` names finish ahead of it and only the
/// teams `may` names can finish level with it or ahead. [`missed`] looks at
/// a seed and at the next better one each on its own, and a team that can
/// still lose its division may pass both in a way no one finish can. This
/// counts the seeds ahead of the team in one go: at least those of the
/// teams sure to be ahead, at most those that may be.
///
/// A division winner on `seed` has exactly `seed - 1` other division
/// winners ahead. A division with a team sure to be ahead has its winner
/// ahead, and a winner that is ahead is itself level or ahead. A wild card
/// on `seed` lost its division to a team level or ahead, and has exactly
/// `seed - 5` wild cards ahead: every team but one in each division that
/// is sure to be ahead is one of them, and each of them is a team that may
/// be ahead whose division winner may be too.
pub fn may_end_on(
    team: Team,
    seed: usize,
    sure: impl Fn(Team) -> bool,
    may: impl Fn(Team) -> bool,
) -> bool {
    if seed == 0 {
        return false;
    }
    let own = team.division();
    let wild_card = seed > DIVISION_SEEDS;
    let taken = |ahead: &dyn Fn(Team) -> bool| -> usize {
        let divisions = team.conference().divisions().into_iter();
        divisions
            .map(|division| {
                let teams = division.teams().into_iter();
                let count = teams.filter(|&t| t != team && ahead(t)).count();
                match (wild_card, division == own) {
                    // Each division's winner is ahead of every wild card.
                    (true, _) => count.saturating_sub(1),
                    // Winning the division puts the rest of it behind.
                    (false, true) => 0,
                    (false, false) => count.min(1),
                }
            })
            .sum()
    };
    let before = if wild_card {
        seed - DIVISION_SEEDS - 1
    } else {
        seed - 1
    };
    let loses = own.teams().into_iter().any(|t| t != team && may(t));
    (!wild_card || loses) && taken(&sure) <= before && taken(&may) >= before
}

/// Whether `team` reaches `goal` in these final `standings`, or `None` when
/// a tie it is in comes down to a step we can't settle: strength of victory
/// or schedule unless `decided` (every game has its real result), or the
/// steps after them.
pub fn reaches(
    standings: &Standings,
    team: Team,
    goal: Goal,
    wild_cards: usize,
    decided: bool,
) -> Option<bool> {
    let mut ties: Vec<Tiebreak> = Vec::new();
    let seeds = standings.seeds_traced(team.conference(), wild_cards, &mut |_| 0, &mut |tie| {
        ties.push(tie);
    });
    let unsettled = |tie: &Tiebreak| match tie.step {
        None => true,
        Some(Step::StrengthOfVictory | Step::StrengthOfSchedule) => !decided,
        Some(_) => false,
    };
    // Its own division first: who wins it is settled before any seeding.
    let mut winner_known = true;
    for tie in &ties {
        let own = tie.procedure == Procedure::Division && tie.group.contains(&team);
        if own && unsettled(tie) {
            winner_known = false;
        }
        if own && (tie.dropped(team) || tie.kept == [team]) {
            break;
        }
    }
    let wins_division = seeds.iter().take(4).any(|&seed| seed == team);
    let seed = goal.seed(wild_cards);
    if seed == DIVISION_SEEDS || (seed > DIVISION_SEEDS && wins_division) {
        return winner_known.then_some(wins_division);
    }
    let level = |other: Team| {
        standings.record(other).cmp_pct(standings.record(team)) == std::cmp::Ordering::Equal
    };
    if ties
        .iter()
        .any(|tie| unsettled(tie) && tie.group.first().is_some_and(|&other| level(other)))
    {
        return None;
    }
    Some(seeds.iter().take(seed).any(|&other| other == team))
}

/// The standings once every game left has the result `result` gives it.
pub fn played(field: &Field, result: impl Fn(usize) -> Outcome) -> Standings {
    let mut standings = field.standings.clone();
    for (index, game) in field.left.iter().enumerate() {
        standings.add_result(game.home, game.away, result(index));
    }
    standings
}

/// The value of one whole finish, a result for every game left, or `None`
/// when `results` isn't one.
pub fn value(field: &Field, team: Team, goal: Goal, results: &[Outcome]) -> Option<Value> {
    if results.len() != field.left.len() {
        return None;
    }
    let standings = played(field, |index| results[index]);
    Some(
        match reaches(&standings, team, goal, field.wild_cards, true) {
            Some(true) => Value::In,
            Some(false) => Value::Out,
            None => Value::Open,
        },
    )
}
