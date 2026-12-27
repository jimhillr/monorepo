//! Magic numbers: how many results a team still needs to clinch.
//!
//! A magic number against a rival counts two things together, the team's
//! own wins and that rival's losses, and any mix of that many puts the rival
//! behind. A game between the two counts twice, since it is both, and once
//! more when it also decides who wins a tie. To win its division a team has
//! to get past every rival in it, so there is one number for each, all of
//! them have to reach zero, and the biggest is the goal's magic number.
//!
//! A seed asks for more: the No. 1 seed for the other three divisions too,
//! the No. 2 seed for any two of them and the No. 3 seed for any one. Each
//! choice of divisions has its own numbers, and the choice with the smallest
//! magic number is the one shown. For a playoff spot, and for a seed that
//! goes to a wild card, passing one rival is enough.
//!
//! On records alone a rival's number is the half wins between its best
//! finish and the team's record now, in whole games. At that number the
//! rival can still finish level, and then the tiebreakers decide: every such
//! finish is played out ([`super::search`]), and the number goes up by one
//! when the team could lose the tie.

use bear_down_core::{Division, Outcome, Team};

use super::field::{Allowed, DIVISION_SEEDS, Field, Goal};
use super::search::{Given, can_end_on, can_make, miss};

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
    /// The magic number against each rival, biggest first. For the division
    /// and the seeds it brings, all of them have to reach zero; for any other
    /// goal they are choices, and one is enough.
    pub rivals: Vec<(Team, u32)>,
    /// When winning out isn't enough: how many games each rival has to lose
    /// besides, not counting a loss to this team. Empty when it is enough
    /// or there is no such list.
    pub help: Vec<(Team, u32)>,
}

impl Needs {
    /// The goal's magic number: the biggest one that has to reach zero.
    pub fn number(&self) -> Option<u32> {
        let number = self.rivals.iter().map(|&(_, number)| number).max();
        number.or(self.wins)
    }
}

/// The seeds `team` may still end on, best first. A seed
/// is left out only when no finish has it: one that rests on something we
/// can't settle stays.
pub fn possible_seeds(field: &Field, team: Team) -> Vec<usize> {
    let ways = own_results(field, team);
    (1..=DIVISION_SEEDS + field.wild_cards)
        .filter(|&seed| {
            ways.iter()
                .any(|way| can_end_on(field, team, seed, &way.given))
        })
        .collect()
}

/// Where `team` is on `goal`.
pub fn state(field: &Field, team: Team, goal: Goal) -> State {
    let nothing = Given::nothing(field);
    if miss(field, team, goal, &nothing).is_none() {
        State::Clinched
    } else if can_make(field, team, goal, &nothing) {
        State::Open
    } else {
        State::Out
    }
}

/// What `team` needs for `goal`.
pub fn needs(field: &Field, team: Team, goal: Goal) -> Needs {
    let state = state(field, team, goal);
    let mut needs = Needs {
        goal,
        state,
        wins: None,
        rivals: Vec::new(),
        help: Vec::new(),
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
    let seed = goal.seed(field.wild_cards);
    if seed > DIVISION_SEEDS {
        needs.rivals = any_of(field, team, goal, needs.wins, &ways);
        if needs.wins.is_none() {
            let numbers = needs.rivals.iter();
            needs.help = numbers
                .map(|&rival| more_losses(field, team, rival))
                .min_by_key(|&(_, losses)| losses)
                .into_iter()
                .collect();
        }
        return needs;
    }
    // Winning out, for the losses that has to come with.
    let best = 2 * field.games_left(team);
    let winning_out: Vec<Way> = ways.iter().filter(|w| w.gained == best).cloned().collect();
    let choices = pools(team, DIVISION_SEEDS - seed)
        .into_iter()
        .filter_map(|pool| {
            let rivals = all_of(field, team, goal, &pool, &ways)?;
            let help = if needs.wins.is_some() {
                Vec::new()
            } else {
                let mut help: Vec<(Team, u32)> = all_of(field, team, goal, &pool, &winning_out)?
                    .into_iter()
                    .map(|rival| more_losses(field, team, rival))
                    .filter(|&(_, losses)| losses > 0)
                    .collect();
                help.sort_by_key(|&(_, losses)| std::cmp::Reverse(losses));
                help
            };
            Some((rivals, help))
        });
    let total = |list: &[(Team, u32)]| list.iter().map(|&(_, number)| number).sum::<u32>();
    if let Some((rivals, help)) = choices.min_by_key(|(rivals, help)| {
        let number = rivals.first().map_or(0, |&(_, number)| number);
        (number, total(help), total(rivals))
    }) {
        needs.rivals = rivals;
        needs.help = help;
    }
    needs
}

/// The rivals `team` can choose to get past for a seed that takes `others`
/// divisions besides its own.
fn pools(team: Team, others: usize) -> Vec<Vec<Team>> {
    let rest: Vec<Division> = team
        .conference()
        .divisions()
        .into_iter()
        .filter(|&division| division != team.division())
        .collect();
    (0_u32..1 << rest.len())
        .filter(|picked| picked.count_ones() as usize == others)
        .map(|picked| {
            let chosen = rest
                .iter()
                .enumerate()
                .filter(|(index, _)| picked & (1 << index) != 0)
                .map(|(_, &division)| division);
            std::iter::once(team.division())
                .chain(chosen)
                .flat_map(|division| division.teams())
                .filter(|&other| other != team)
                .collect()
        })
        .collect()
}

/// `rival`'s `number` as the games it has to lose to others while `team`
/// wins out.
fn more_losses(field: &Field, team: Team, (rival, number): (Team, u32)) -> (Team, u32) {
    let left = field.left.iter().filter(|game| game.has(team));
    let sure: u32 = left.map(|game| 1 + u32::from(game.has(rival))).sum();
    (rival, number.saturating_sub(sure))
}

/// One way the team's own games can go.
#[derive(Clone)]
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

/// The numbers against the rivals in `pool`, biggest first, that clinch
/// `goal` once all of them reach zero, over `ways`. `None` when no numbers
/// do.
fn all_of(
    field: &Field,
    team: Team,
    goal: Goal,
    pool: &[Team],
    ways: &[Way],
) -> Option<Vec<(Team, u32)>> {
    let mut numbers: Vec<(Team, u32)> = pool
        .iter()
        .filter_map(|&rival| Some((rival, on_records(field, team, rival)?)))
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
            return None;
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
            None => return None,
        }
    }
    numbers.retain(|&(_, number)| number > 0);
    numbers.sort_by_key(|&(_, number)| std::cmp::Reverse(number));
    Some(numbers)
}

/// Whether `rival` has the better of `team` in the games they have played.
fn beats_alone(field: &Field, team: Team, rival: Team) -> u32 {
    let record = field.standings.record_against(rival, team);
    2 * record.wins + record.ties
}

/// The rivals whose losses count as much as this team's own wins toward
/// `goal`, a playoff spot or a wild card's seed, or, when winning out isn't enough, the rivals one of whose
/// losses would make up the rest.
fn any_of(
    field: &Field,
    team: Team,
    goal: Goal,
    wins: Option<u32>,
    ways: &[Way],
) -> Vec<(Team, u32)> {
    let clinches = |rival: Team, number: u32| {
        ways.iter().all(|way| {
            let mut given = way.given.clone();
            given.caps[rival.index()] = cap(field, way, rival, number);
            miss(field, team, goal, &given).is_none()
        })
    };
    let rivals: Vec<Team> = field
        .pool(team, goal)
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
