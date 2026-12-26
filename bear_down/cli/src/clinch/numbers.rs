//! Magic numbers: how many results a team still needs to clinch.
//!
//! A magic number against a rival counts two things together, the team's
//! own wins and that rival's losses, and any mix of that many clinches. A
//! game between the two counts twice, since it is both, and once more when
//! it also decides who wins a tie. For a division or
//! the No. 1 seed the team has to get past every rival, so there is one
//! number for each and all of them have to reach zero. For a playoff spot
//! one is enough.
//!
//! On records alone a rival's number is the half wins between its best
//! finish and the team's record now, in whole games. At that number the
//! rival can still finish level, and then the tiebreakers decide: every such
//! finish is played out ([`super::search`]), and the number goes up by one
//! when the team could lose the tie.

use bear_down_core::{Outcome, Team};

use super::field::{Allowed, Field, Goal};
use super::search::{Given, can_make, miss};

/// Numbers start once the team has at most this many games left. Before
/// that nothing is close, and the finishes are too many to play out.
pub const MOST_GAMES_LEFT: u32 = 4;

/// Where a team is on a goal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    Clinched,
    Open,
    /// It can't be reached in any finish.
    Out,
}

/// What a team still needs for one goal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Needs {
    pub goal: Goal,
    pub state: State,
    /// The fewest of its own wins that clinch whatever else happens, or
    /// `None` when winning out isn't enough (or it's too early to say).
    pub wins: Option<u32>,
    /// The magic number against each rival, biggest first. For a playoff
    /// spot these are choices: any one of them reaching zero clinches.
    pub rivals: Vec<(Team, u32)>,
    /// The rivals still on the schedule that one win over takes 3 off: the
    /// team's win, the rival's loss and the tiebreaker, which that game
    /// decides. Only for the division and the No. 1 seed.
    pub tiebreak_games: Vec<Team>,
}

/// What `team` needs for `goal`.
pub fn needs(field: &Field, team: Team, goal: Goal) -> Needs {
    let nothing = Given::nothing(field);
    let state = if miss(field, team, goal, &nothing).is_none() {
        State::Clinched
    } else if can_make(field, team, goal, &nothing) {
        State::Open
    } else {
        State::Out
    };
    let mut needs = Needs {
        goal,
        state,
        wins: None,
        rivals: Vec::new(),
        tiebreak_games: Vec::new(),
    };
    if state != State::Open || field.games_left(team) > MOST_GAMES_LEFT {
        return needs;
    }
    let ways = own_results(field, team);
    needs.wins = (1..=field.games_left(team)).find(|&wins| {
        ways.iter()
            .filter(|way| way.gained == 2 * wins)
            .all(|way| miss(field, team, goal, &way.given).is_none())
    });
    needs.rivals = match goal {
        Goal::Division | Goal::TopSeed => all_of(field, team, goal, &ways),
        Goal::Playoffs => any_of(field, team, needs.wins, &ways),
        // One or two division winners may finish ahead, so there is no one
        // number against a rival: which rivals have to lose depends on the
        // others. The team's own wins and the ways to clinch say it.
        Goal::ThirdSeed | Goal::SecondSeed => Vec::new(),
    };
    needs.tiebreak_games = tiebreak_games(field, team, goal, &needs.rivals);
    needs
}

/// The rivals in `rivals` whose number falls by 3 when `team` beats them.
fn tiebreak_games(field: &Field, team: Team, goal: Goal, rivals: &[(Team, u32)]) -> Vec<Team> {
    if goal == Goal::Playoffs {
        return Vec::new();
    }
    rivals
        .iter()
        .filter(|&&(rival, number)| {
            let Some(after) = field.after_win(team, rival) else {
                return false;
            };
            let left = all_of(&after, team, goal, &own_results(&after, team));
            // No numbers at all is either every rival passed or no answer.
            let answered =
                !left.is_empty() || miss(&after, team, goal, &Given::nothing(&after)).is_none();
            let then = left
                .iter()
                .find(|&&(other, _)| other == rival)
                .map_or(0, |&(_, number)| number);
            answered && number == then + 3
        })
        .map(|&(rival, _)| rival)
        .collect()
}

/// One way the team's own games can go.
struct Way {
    given: Given,
    /// The half wins it adds.
    gained: u32,
}

/// Every way `team`'s own games left can go.
fn own_results(field: &Field, team: Team) -> Vec<Way> {
    let mut ways = vec![Way {
        given: Given::nothing(field),
        gained: 0,
    }];
    for (index, game) in field.left.iter().enumerate() {
        if !game.has(team) {
            continue;
        }
        let win = game.win(team);
        let loss = game.win(game.opponent(team));
        ways = ways
            .iter()
            .flat_map(|way| {
                [(win, 2), (Outcome::Tie, 1), (loss, 0)].map(|(result, gained)| {
                    let mut given = way.given.clone();
                    given.allowed[index] = Allowed::only(result);
                    Way {
                        given,
                        gained: way.gained + gained,
                    }
                })
            })
            .collect();
    }
    ways
}

/// `way` with `rival` having done its part of `number`: the most it can
/// finish on once the team's wins and its losses add up to `number`.
fn cap(field: &Field, way: &Way, rival: Team, number: u32) -> u32 {
    let losses = (2 * number).saturating_sub(way.gained);
    field.most(rival).saturating_sub(losses)
}

/// The number at which `rival` can no longer finish ahead of `team`, only
/// level, or `None` when it is already behind for good.
fn on_records(field: &Field, team: Team, rival: Team) -> Option<u32> {
    let gap = field.most(rival).checked_sub(field.points[team.index()])?;
    Some(gap.div_ceil(2))
}

/// The numbers against every rival that all have to reach zero.
fn all_of(field: &Field, team: Team, goal: Goal, ways: &[Way]) -> Vec<(Team, u32)> {
    let mut numbers: Vec<(Team, u32)> = field
        .pool(team, goal)
        .into_iter()
        .filter_map(|rival| Some((rival, on_records(field, team, rival)?)))
        .collect();
    // Each round raises one rival that can win a tie, at most once each.
    while let Some(finish) = ways.iter().find_map(|way| {
        let mut given = way.given.clone();
        for &(rival, number) in &numbers {
            given.caps[rival.index()] = cap(field, way, rival, number);
        }
        miss(field, team, goal, &given)
    }) {
        if finish.unsure {
            return Vec::new();
        }
        let raised = numbers
            .iter_mut()
            .filter(|(rival, _)| finish.level.contains(rival) || finish.ahead.contains(rival))
            .filter(|(rival, number)| Some(*number) == on_records(field, team, *rival))
            // The rival that beats this team to a tie on its own, when
            // there is one, is the one that has to fall further behind.
            .max_by_key(|(rival, _)| beats_alone(field, team, *rival));
        match raised {
            Some((_, number)) => *number += 1,
            // Not a finish these numbers can rule out, so there are none.
            None => return Vec::new(),
        }
    }
    numbers.retain(|&(_, number)| number > 0);
    numbers.sort_by_key(|&(_, number)| std::cmp::Reverse(number));
    numbers
}

/// Whether `rival` has the better of `team` in the games they have played.
fn beats_alone(field: &Field, team: Team, rival: Team) -> u32 {
    let record = field.standings.record_against(rival, team);
    2 * record.wins + record.ties
}

/// The rivals whose losses count as much as this team's own wins toward a
/// playoff spot, or, when winning out isn't enough, the rivals one of whose
/// losses would make up the rest.
fn any_of(field: &Field, team: Team, wins: Option<u32>, ways: &[Way]) -> Vec<(Team, u32)> {
    let clinches = |rival: Team, number: u32| {
        ways.iter().all(|way| {
            let mut given = way.given.clone();
            given.caps[rival.index()] = cap(field, way, rival, number);
            miss(field, team, Goal::Playoffs, &given).is_none()
        })
    };
    let rivals: Vec<Team> = field
        .pool(team, Goal::Playoffs)
        .into_iter()
        .filter(|&rival| field.games_left(rival) > 0 && on_records(field, team, rival).is_some())
        .collect();
    let mut numbers: Vec<(Team, u32)> = match wins {
        Some(wins) => rivals
            .into_iter()
            .filter(|&rival| clinches(rival, wins))
            .map(|rival| (rival, wins))
            .collect(),
        None => rivals
            .into_iter()
            .filter_map(|rival| {
                let most = field.games_left(team) + field.games_left(rival);
                let number = (1..=most).find(|&number| clinches(rival, number))?;
                Some((rival, number))
            })
            .collect(),
    };
    if let Some(best) = numbers.iter().map(|&(_, number)| number).min() {
        numbers.retain(|&(_, number)| number == best);
    }
    numbers
}
