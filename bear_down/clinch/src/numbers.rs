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
//! finish is played out ([`crate::search`]), and the number goes up by one
//! when the team could lose the tie.
//!
//! [`search`] is the part that isn't trusted. It hands back each fact with
//! its proof, and [`crate::verify`] publishes only what the checker accepts.

use bear_down_core::{Outcome, Team};

use crate::certificate::Node;
use crate::check;
use crate::claim::{Claim, Fact, Given, Kind, MOST_GAMES_LEFT, Way, cap, own_results};
use crate::field::{Field, Goal};
use crate::rules::{OUTCOMES, Value, value};
use crate::search::{Finish, prove};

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

impl Needs {
    /// Nothing certain.
    pub fn open(goal: Goal) -> Needs {
        Needs {
            goal,
            state: State::Open,
            wins: None,
            rivals: Vec::new(),
            tiebreak_games: Vec::new(),
        }
    }
}

/// Finishes that show a goal is still open, where the search found them.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Witnesses {
    /// A finish that isn't In, so the goal is not clinched.
    pub not_in: Option<Vec<Outcome>>,
    /// A finish that isn't Out, so the goal is not out of reach.
    pub not_out: Option<Vec<Outcome>>,
}

/// What the search says, before any of it is checked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Answer {
    pub needs: Needs,
    /// A proof for each thing `needs` states as certain.
    pub facts: Vec<Fact>,
    pub witnesses: Witnesses,
}

/// What `team` needs for `goal`, with the proofs. Not to be published as
/// it is: [`crate::verify::needs`] checks it first.
pub fn search(field: &Field, team: Team, goal: Goal) -> Answer {
    let claim = |value: Value, given: Given| Claim {
        team,
        goal,
        value,
        given,
    };
    let mut answer = Answer {
        needs: Needs::open(goal),
        facts: Vec::new(),
        witnesses: Witnesses::default(),
    };
    let clinched = prove(field, &claim(Value::In, Given::nothing(field)));
    let missed = match clinched {
        Ok(proof) => {
            answer.needs.state = State::Clinched;
            answer.facts.push(Fact {
                kind: Kind::Clinched,
                trees: vec![proof.tree],
            });
            return answer;
        }
        Err(finish) => finish,
    };
    let made = match prove(field, &claim(Value::Out, Given::nothing(field))) {
        Ok(proof) => {
            answer.needs.state = State::Out;
            answer.facts.push(Fact {
                kind: Kind::Out,
                trees: vec![proof.tree],
            });
            return answer;
        }
        Err(finish) => finish,
    };
    answer.witnesses = Witnesses {
        not_in: witness(field, team, goal, &missed, Value::In),
        not_out: witness(field, team, goal, &made, Value::Out),
    };
    if field.games_left(team) > MOST_GAMES_LEFT {
        return answer;
    }
    let ways = own_results(field, team);
    let wins = (1..=field.games_left(team)).find_map(|wins| {
        let trees: Option<Vec<Node>> = ways
            .iter()
            .filter(|way| way.gained == 2 * wins)
            .map(|way| tree(field, &claim(Value::In, way.given.clone())))
            .collect();
        Some((wins, trees?))
    });
    if let Some((wins, trees)) = wins {
        answer.needs.wins = Some(wins);
        answer.facts.push(Fact {
            kind: Kind::Wins(wins),
            trees,
        });
    }
    match goal {
        Goal::Division | Goal::TopSeed => {
            let (numbers, trees) = all_of(field, team, goal, &ways);
            if !numbers.is_empty() {
                answer.facts.push(Fact {
                    kind: Kind::AllOf(numbers.clone()),
                    trees,
                });
            }
            answer.needs.rivals = numbers;
        }
        Goal::Playoffs => {
            for (rival, number, trees) in any_of(field, team, answer.needs.wins, &ways) {
                answer.needs.rivals.push((rival, number));
                answer.facts.push(Fact {
                    kind: Kind::AnyOf(rival, number),
                    trees,
                });
            }
        }
    }
    answer.needs.tiebreak_games = tiebreak_games(field, team, goal, &answer.needs.rivals);
    answer
}

/// The proof of `claim`, when there is one.
fn tree(field: &Field, claim: &Claim) -> Option<Node> {
    prove(field, claim).ok().map(|proof| proof.tree)
}

/// A whole finish, built on what the search had fixed when it stopped,
/// whose value is not `not`.
fn witness(
    field: &Field,
    team: Team,
    goal: Goal,
    finish: &Finish,
    not: Value,
) -> Option<Vec<Outcome>> {
    // The games the search left open, filled in three plain ways.
    let fills: [fn(usize) -> Outcome; 3] = [
        |_| Outcome::HomeWin,
        |_| Outcome::AwayWin,
        |index| OUTCOMES[index % 2],
    ];
    fills.into_iter().find_map(|fill| {
        let results: Vec<Outcome> = (0..field.left.len())
            .map(|index| {
                finish
                    .fixed
                    .get(index)
                    .copied()
                    .flatten()
                    .unwrap_or_else(|| fill(index))
            })
            .collect();
        let found = value(field, team, goal, &results)?;
        (found != not).then_some(results)
    })
}

/// The rivals in `rivals` whose number falls by 3 when `team` beats them.
/// What is left after that win is proven and checked here, since it is
/// about another season than `field`.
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
            let (left, trees) = all_of(&after, team, goal, &own_results(&after, team));
            // No numbers at all is either every rival passed or no answer.
            let fact = if left.is_empty() {
                let clinched = Claim {
                    team,
                    goal,
                    value: Value::In,
                    given: Given::nothing(&after),
                };
                let Some(tree) = tree(&after, &clinched) else {
                    return false;
                };
                Fact {
                    kind: Kind::Clinched,
                    trees: vec![tree],
                }
            } else {
                Fact {
                    kind: Kind::AllOf(left.clone()),
                    trees,
                }
            };
            let then = left
                .iter()
                .find(|&&(other, _)| other == rival)
                .map_or(0, |&(_, number)| number);
            number == then + 3 && check::fact(&after, team, goal, &fact).is_ok()
        })
        .map(|&(rival, _)| rival)
        .collect()
}

/// The number at which `rival` can no longer finish ahead of `team`, only
/// level, or `None` when it is already behind for good.
fn on_records(field: &Field, team: Team, rival: Team) -> Option<u32> {
    let gap = field.most(rival).checked_sub(field.points[team.index()])?;
    Some(gap.div_ceil(2))
}

/// The numbers against every rival that all have to reach zero, with a
/// proof for each way the team's own games can go.
fn all_of(field: &Field, team: Team, goal: Goal, ways: &[Way]) -> (Vec<(Team, u32)>, Vec<Node>) {
    let nothing = || (Vec::new(), Vec::new());
    let mut numbers: Vec<(Team, u32)> = field
        .pool(team, goal)
        .into_iter()
        .filter_map(|rival| Some((rival, on_records(field, team, rival)?)))
        .collect();
    // Each round raises one rival that can win a tie, at most once each.
    let trees = loop {
        let mut trees = Vec::with_capacity(ways.len());
        let mut found = None;
        for way in ways {
            let mut given = way.given.clone();
            for &(rival, number) in &numbers {
                given.caps[rival.index()] = cap(field, way, rival, number);
            }
            let claim = Claim {
                team,
                goal,
                value: Value::In,
                given,
            };
            match prove(field, &claim) {
                Ok(proof) => trees.push(proof.tree),
                Err(finish) => {
                    found = Some(finish);
                    break;
                }
            }
        }
        let Some(finish) = found else {
            break trees;
        };
        if finish.unsure {
            return nothing();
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
            None => return nothing(),
        }
    };
    numbers.retain(|&(_, number)| number > 0);
    numbers.sort_by_key(|&(_, number)| std::cmp::Reverse(number));
    (numbers, trees)
}

/// Whether `rival` has the better of `team` in the games they have played.
fn beats_alone(field: &Field, team: Team, rival: Team) -> u32 {
    let record = field.standings.record_against(rival, team);
    2 * record.wins + record.ties
}

/// The rivals whose losses count as much as this team's own wins toward a
/// playoff spot, or, when winning out isn't enough, the rivals one of whose
/// losses would make up the rest. Each comes with its proof.
fn any_of(
    field: &Field,
    team: Team,
    wins: Option<u32>,
    ways: &[Way],
) -> Vec<(Team, u32, Vec<Node>)> {
    let clinches = |rival: Team, number: u32| -> Option<Vec<Node>> {
        ways.iter()
            .map(|way| {
                let mut given = way.given.clone();
                given.caps[rival.index()] = cap(field, way, rival, number);
                let claim = Claim {
                    team,
                    goal: Goal::Playoffs,
                    value: Value::In,
                    given,
                };
                tree(field, &claim)
            })
            .collect()
    };
    let rivals: Vec<Team> = field
        .pool(team, Goal::Playoffs)
        .into_iter()
        .filter(|&rival| field.games_left(rival) > 0 && on_records(field, team, rival).is_some())
        .collect();
    let mut numbers: Vec<(Team, u32, Vec<Node>)> = match wins {
        Some(wins) => rivals
            .into_iter()
            .filter_map(|rival| Some((rival, wins, clinches(rival, wins)?)))
            .collect(),
        None => rivals
            .into_iter()
            .filter_map(|rival| {
                let most = field.games_left(team) + field.games_left(rival);
                let (number, trees) =
                    (1..=most).find_map(|number| Some((number, clinches(rival, number)?)))?;
                Some((rival, number, trees))
            })
            .collect(),
    };
    if let Some(best) = numbers.iter().map(|&(_, number, _)| number).min() {
        numbers.retain(|&(_, number, _)| number == best);
    }
    numbers
}
