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
//! finish is played out ([`crate::search`]), and the number goes up by one
//! when the team could lose the tie.
//!
//! [`search`], [`state_search`] and [`seed_search`] are the part that isn't
//! trusted. They hand back each fact with its proof, and [`crate::verify`]
//! publishes only what the checker accepts.

use std::cell::RefCell;
use std::cmp::Reverse;

use bear_down_core::{Division, Outcome, Team};

use crate::certificate::Node;
use crate::check;
use crate::claim::{
    Claim, Fact, Given, Kind, MOST_GAMES_LEFT, Says, Way, cap, claims, own_results,
};
use crate::field::{DIVISION_SEEDS, Field, Goal};
use crate::rules::{OUTCOMES, Value};
use crate::search::{Finish, MOST_NODES, Proof, prove, prove_within};
use crate::tight::{Limit, Tight, adds, one_lower};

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
    /// Nothing certain.
    pub fn open(goal: Goal) -> Needs {
        Needs {
            goal,
            state: State::Open,
            wins: None,
            rivals: Vec::new(),
            help: Vec::new(),
        }
    }

    /// The goal's magic number: the biggest one that has to reach zero.
    pub fn number(&self) -> Option<u32> {
        let number = self.rivals.iter().map(|&(_, number)| number).max();
        number.or(self.wins)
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
    /// What the numbers were held against on the way, for [`limits`].
    pub asked: Asked,
}

/// The claims a search has asked for a proof of, each with the finish it
/// stopped at when there was none. Why a number isn't lower is mostly in
/// here already, so [`limits`] looks before it asks again.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Asked(Vec<(Given, Option<Finish>)>);

impl Asked {
    /// The finish the search for `given` stopped at, `Some(None)` when it
    /// was proven, and `None` when it wasn't asked.
    fn answer(&self, given: &Given) -> Option<Option<&Finish>> {
        let found = self.0.iter().find(|(asked, _)| asked == given);
        found.map(|(_, finish)| finish.as_ref())
    }
}

/// [`prove`], noted in `asked`.
fn ask(field: &Field, claim: &Claim, asked: &RefCell<Asked>) -> Result<Proof, Finish> {
    let proof = prove(field, claim);
    let finish = proof.as_ref().err().cloned();
    asked.borrow_mut().0.push((claim.given.clone(), finish));
    proof
}

/// How many positions [`limits`] looks at for each way left once one has
/// run out: by then only a finish can settle the number, and a finish is
/// found early or not at all.
const MOST_NODES_FOR_A_FINISH: u32 = 2_000;

/// Where `team` is on `goal`, with the proof, and with the finishes that
/// show an open goal is open when `finishes` asks for them. Not to be
/// published as it is: [`crate::verify::state`] checks it first.
pub fn state_search(field: &Field, team: Team, goal: Goal, finishes: bool) -> Answer {
    let claim = |says: Says| Claim {
        team,
        goal,
        says,
        given: Given::nothing(field),
    };
    let mut answer = Answer {
        needs: Needs::open(goal),
        facts: Vec::new(),
        witnesses: Witnesses::default(),
        asked: Asked::default(),
    };
    let missed = match prove(field, &claim(Says::In)) {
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
    let made = match prove(field, &claim(Says::Out)) {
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
    if !finishes {
        return answer;
    }
    let not = |value: Value| {
        move |results: &[Outcome]| check::finish(field, team, goal, results, value).is_ok()
    };
    answer.witnesses = Witnesses {
        not_in: witness(field, &missed, not(Value::In)),
        not_out: witness(field, &made, not(Value::Out)),
    };
    answer
}

/// What `team` needs for `goal`, with the proofs. Not to be published as
/// it is: [`crate::verify::needs`] checks it first.
pub fn search(field: &Field, team: Team, goal: Goal) -> Answer {
    let mut answer = state_search(field, team, goal, true);
    if answer.needs.state != State::Open || field.games_left(team) > MOST_GAMES_LEFT {
        return answer;
    }
    let ways = own_results(field, team);
    let asked = RefCell::new(Asked::default());
    let tree = |claim: &Claim| ask(field, claim, &asked).ok().map(|proof| proof.tree);
    let wins = (1..=field.games_left(team)).find_map(|wins| {
        let trees: Option<Vec<Node>> = ways
            .iter()
            .filter(|way| way.gained == 2 * wins)
            .map(|way| {
                let claim = Claim {
                    team,
                    goal,
                    says: Says::In,
                    given: way.given.clone(),
                };
                tree(&claim)
            })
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
    let seed = goal.seed(field.wild_cards);
    if seed > DIVISION_SEEDS {
        for (rival, number, trees) in any_of(field, team, goal, answer.needs.wins, &ways, &asked) {
            answer.needs.rivals.push((rival, number));
            answer.facts.push(Fact {
                kind: Kind::AnyOf(rival, number),
                trees,
            });
        }
        if answer.needs.wins.is_none() {
            answer.needs.help = one_rivals_help(field, team, &answer.needs.rivals);
        }
        answer.asked = asked.into_inner();
        return answer;
    }
    // Winning out, for the losses that has to come with.
    let best = 2 * field.games_left(team);
    let winning_out: Vec<Way> = ways.iter().filter(|w| w.gained == best).cloned().collect();
    let enough = answer.needs.wins.is_some();
    let choices = pools(team, DIVISION_SEEDS - seed)
        .into_iter()
        .filter_map(|pool| {
            let rivals = all_of(field, team, goal, &pool, &ways, &asked)?;
            let out = if enough {
                None
            } else {
                Some(all_of(field, team, goal, &pool, &winning_out, &asked)?)
            };
            let help = match &out {
                Some((numbers, _)) => every_rivals_help(field, team, numbers),
                None => Vec::new(),
            };
            Some((rivals, out, help))
        });
    let total = |list: &[(Team, u32)]| list.iter().map(|&(_, number)| number).sum::<u32>();
    let chosen = choices.min_by_key(|((rivals, _), _, help)| {
        let number = rivals.first().map_or(0, |&(_, number)| number);
        (number, total(help), total(rivals))
    });
    if let Some(((rivals, trees), out, help)) = chosen {
        if !rivals.is_empty() {
            answer.facts.push(Fact {
                kind: Kind::AllOf(rivals.clone()),
                trees,
            });
        }
        if let Some((numbers, trees)) = out
            && !numbers.is_empty()
        {
            answer.facts.push(Fact {
                kind: Kind::WinningOut(numbers),
                trees,
            });
        }
        answer.needs.rivals = rivals;
        answer.needs.help = help;
    }
    answer.asked = asked.into_inner();
    answer
}

/// What the search says about one seed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SeedAnswer {
    pub seed: usize,
    /// The proof that no finish ends on this seed, when the search has one.
    pub never: Option<Fact>,
    /// Otherwise a finish that may end on it, when the search found one.
    pub witness: Option<Vec<Outcome>>,
}

/// Which seeds `team` may still end on, best
/// first, with a proof for each one it can't. A seed is ruled out only when
/// no finish has it: one that rests on something we can't settle stays. Not
/// to be published as it is: [`crate::verify::possible_seeds`] checks it
/// first. With too many games left to list the team's own results nothing
/// is ruled out.
pub fn seed_search(field: &Field, team: Team) -> Vec<SeedAnswer> {
    let close = field.games_left(team) <= MOST_GAMES_LEFT;
    let ways = if close {
        own_results(field, team)
    } else {
        Vec::new()
    };
    (1..=DIVISION_SEEDS + field.wild_cards)
        .map(|seed| {
            let goal = Goal::seeded(seed, field.wild_cards);
            let mut answer = SeedAnswer {
                seed,
                never: None,
                witness: None,
            };
            if !close {
                return answer;
            }
            let proofs: Result<Vec<Node>, Finish> = ways
                .iter()
                .map(|way| {
                    let claim = Claim {
                        team,
                        goal,
                        says: Says::NotThisSeed,
                        given: way.given.clone(),
                    };
                    prove(field, &claim).map(|proof| proof.tree)
                })
                .collect();
            match proofs {
                Ok(trees) => {
                    answer.never = Some(Fact {
                        kind: Kind::NotThisSeed,
                        trees,
                    });
                }
                Err(finish) => {
                    answer.witness = witness(field, &finish, |results| {
                        check::seed_finish(field, team, goal, results).is_ok()
                    });
                }
            }
            answer
        })
        .collect()
}

/// A whole finish, built on what the search had fixed when it stopped,
/// that `shows` what the search stopped for.
fn witness(
    field: &Field,
    finish: &Finish,
    shows: impl Fn(&[Outcome]) -> bool,
) -> Option<Vec<Outcome>> {
    // The games the search left open, filled in three plain ways.
    let fills: [fn(usize) -> Outcome; 3] = [
        |_| Outcome::HomeWin,
        |_| Outcome::AwayWin,
        |index| OUTCOMES[index % 2],
    ];
    fills
        .into_iter()
        .map(|fill| filled(field, finish, fill))
        .find(|results| shows(results))
}

/// The results the search had fixed, and `fill`'s for the games it left.
fn filled(field: &Field, finish: &Finish, fill: impl Fn(usize) -> Outcome) -> Vec<Outcome> {
    (0..field.left.len())
        .map(|index| {
            let fixed = finish.fixed.get(index).copied().flatten();
            fixed.unwrap_or_else(|| fill(index))
        })
        .collect()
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

/// The help a goal with numbers that all have to reach zero needs: from
/// the numbers that hold when `team` wins out, the losses each rival still
/// owes, most first.
pub fn every_rivals_help(field: &Field, team: Team, numbers: &[(Team, u32)]) -> Vec<(Team, u32)> {
    let mut help: Vec<(Team, u32)> = numbers
        .iter()
        .map(|&rival| more_losses(field, team, rival))
        .filter(|&(_, losses)| losses > 0)
        .collect();
    help.sort_by_key(|&(_, losses)| Reverse(losses));
    help
}

/// The help a goal with numbers that are choices needs: the rival that
/// owes the fewest losses besides.
pub fn one_rivals_help(field: &Field, team: Team, numbers: &[(Team, u32)]) -> Vec<(Team, u32)> {
    numbers
        .iter()
        .map(|&rival| more_losses(field, team, rival))
        .min_by_key(|&(_, losses)| losses)
        .into_iter()
        .collect()
}

/// The number at which `rival` can no longer finish ahead of `team`, only
/// level, or `None` when it is already behind for good.
fn on_records(field: &Field, team: Team, rival: Team) -> Option<u32> {
    let gap = field.most(rival).checked_sub(field.points[team.index()])?;
    Some(gap.div_ceil(2))
}

/// Numbers that all have to reach zero.
type Numbers = Vec<(Team, u32)>;

/// The numbers against the rivals in `pool`, biggest first, that clinch
/// `goal` once all of them reach zero, with a proof for each of `ways`.
/// `None` when no numbers do.
///
/// Every rival starts one above its number on records, which puts it behind
/// for good. Then each gives that one back if the rest still clinch without
/// it, biggest number first.
fn all_of(
    field: &Field,
    team: Team,
    goal: Goal,
    pool: &[Team],
    ways: &[Way],
    asked: &RefCell<Asked>,
) -> Option<(Numbers, Vec<Node>)> {
    let clinches = |numbers: &Numbers| -> Result<Vec<Node>, Finish> {
        ways.iter()
            .map(|way| {
                let mut given = way.given.clone();
                for &(rival, number) in numbers {
                    given.caps[rival.index()] = cap(field, way, rival, number);
                }
                let claim = Claim {
                    team,
                    goal,
                    says: Says::In,
                    given,
                };
                ask(field, &claim, asked).map(|proof| proof.tree)
            })
            .collect()
    };
    let mut numbers: Numbers = pool
        .iter()
        .filter_map(|&rival| Some((rival, on_records(field, team, rival)? + 1)))
        .collect();
    // Of two level numbers, the rival that beats this team to a tie on its
    // own is the likelier one to need its one more.
    numbers.sort_by_key(|&(rival, n)| (Reverse(n), beats_alone(field, team, rival)));
    let mut trees = clinches(&numbers).ok()?;
    for place in 0..numbers.len() {
        numbers[place].1 -= 1;
        match clinches(&numbers) {
            Ok(fewer) => trees = fewer,
            Err(_) => numbers[place].1 += 1,
        }
    }
    // A tie on a team's record leaves half a win over in its number, and a
    // rival that no finish puts ahead, or level and winning the tie, needs no
    // number at all. So a number goes lower still while that says more. One
    // lower can make room for another, so it starts over after each.
    let mut place = 0;
    while place < numbers.len() {
        let lower = (numbers[place].1 > 0
            && adds(field, team, ways, &numbers, place) == Some(true))
        .then(|| {
            let mut lower = numbers.clone();
            lower[place].1 -= 1;
            let fewer = clinches(&lower).ok()?;
            Some((lower, fewer))
        });
        if let Some(Some((lower, fewer))) = lower {
            (numbers, trees) = (lower, fewer);
            place = 0;
        } else {
            place += 1;
        }
    }
    numbers.retain(|&(_, number)| number > 0);
    numbers.sort_by_key(|&(_, number)| Reverse(number));
    Some((numbers, trees))
}

/// Why each number in `answer`'s facts isn't lower, in the order of the
/// facts. Not to be trusted until [`crate::check::tight`] has played the
/// finishes.
pub fn limits(field: &Field, team: Team, goal: Goal, answer: &Answer) -> Vec<Limit> {
    let mut limits = Vec::new();
    for Fact { kind, .. } in &answer.facts {
        let places = match kind {
            Kind::AllOf(numbers) | Kind::WinningOut(numbers) => numbers.len(),
            Kind::AnyOf(..) | Kind::Wins(_) => 1,
            _ => 0,
        };
        limits.extend((0..places).map(|place| Limit {
            kind: kind.clone(),
            place,
            why: limit(field, team, goal, kind, place, &answer.asked),
        }));
    }
    limits
}

fn limit(field: &Field, team: Team, goal: Goal, kind: &Kind, place: usize, asked: &Asked) -> Tight {
    let claims = one_lower(kind, place).and_then(|lower| claims(field, team, goal, &lower));
    let Some(claims) = claims else {
        return Tight::Unknown;
    };
    // One fewer that covers the same finishes has no finish to show.
    let ways = own_results(field, team);
    let best = 2 * field.games_left(team);
    let same = match kind {
        Kind::AllOf(numbers) => adds(field, team, &ways, numbers, place),
        Kind::WinningOut(numbers) => {
            let ways: Vec<Way> = ways.into_iter().filter(|w| w.gained == best).collect();
            adds(field, team, &ways, numbers, place)
        }
        Kind::AnyOf(rival, number) => adds(field, team, &ways, &[(*rival, *number)], 0),
        _ => None,
    };
    if same == Some(false) {
        return Tight::SaysTheSame;
    }
    let shows = |results: &[Outcome]| check::tight(field, team, goal, kind, place, results).is_ok();
    let mut most = MOST_NODES;
    for claim in &claims {
        let found = match asked.answer(&claim.given) {
            Some(None) => continue,
            Some(Some(finish)) => finish.clone(),
            None => match prove_within(field, claim, most) {
                Ok(_) => continue,
                Err(finish) => finish,
            },
        };
        if let Some(results) = witness(field, &found, shows) {
            return Tight::Shown(results);
        }
        if found.unsure {
            most = MOST_NODES_FOR_A_FINISH;
        }
    }
    Tight::Unknown
}

/// Whether `rival` has the better of `team` in the games they have played.
fn beats_alone(field: &Field, team: Team, rival: Team) -> u32 {
    let record = field.standings.record_against(rival, team);
    2 * record.wins + record.ties
}

/// The rivals whose losses count as much as this team's own wins toward
/// `goal`, a playoff spot or a wild card's seed, or, when winning out isn't enough, the rivals one of whose
/// losses would make up the rest. Each comes with its proof.
fn any_of(
    field: &Field,
    team: Team,
    goal: Goal,
    wins: Option<u32>,
    ways: &[Way],
    asked: &RefCell<Asked>,
) -> Vec<(Team, u32, Vec<Node>)> {
    let clinches = |rival: Team, number: u32| -> Option<Vec<Node>> {
        ways.iter()
            .map(|way| {
                let mut given = way.given.clone();
                given.caps[rival.index()] = cap(field, way, rival, number);
                let claim = Claim {
                    team,
                    goal,
                    says: Says::In,
                    given,
                };
                ask(field, &claim, asked).ok().map(|proof| proof.tree)
            })
            .collect()
    };
    let rivals: Vec<Team> = field
        .pool(team, goal)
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
