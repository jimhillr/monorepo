//! What a published fact means, as claims about every finish. The search
//! proves these claims and the checker works them out again from the fact,
//! so a certificate can't prove something other than what the page says.

use bear_down_core::{Outcome, Team};

use crate::certificate::Node;
use crate::field::{Allowed, Field, Goal};
use crate::week;

/// Numbers start once the team has at most this many games left. Before
/// that nothing is close, and the ways its own games can go are too many
/// to list.
pub const MOST_GAMES_LEFT: u32 = 4;

/// What to assume about the games left.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Given {
    /// The results each game in [`Field::left`] may have.
    pub allowed: Vec<Allowed>,
    /// The most half wins each team may finish on.
    pub caps: [u32; 32],
}

impl Given {
    /// Nothing assumed.
    pub fn nothing(field: &Field) -> Given {
        Given {
            allowed: vec![Allowed::ANY; field.left.len()],
            caps: [u32::MAX; 32],
        }
    }
}

/// What a claim says of every finish it covers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Says {
    /// The team reaches the goal.
    In,
    /// The team misses the goal.
    Out,
    /// The team does not end on exactly the goal's seed: it misses the goal
    /// or reaches the next better one.
    NotThisSeed,
}

impl Says {
    /// The goal a finish has to reach to end past `goal`'s seed, when there
    /// is a better seed than it.
    pub fn better(goal: Goal, wild_cards: usize) -> Option<Goal> {
        let seed = goal.seed(wild_cards);
        (seed > 1).then(|| Goal::seeded(seed - 1, wild_cards))
    }
}

/// "Every finish that keeps `given` is as `says` for `team`'s `goal`."
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Claim {
    pub team: Team,
    pub goal: Goal,
    pub says: Says,
    pub given: Given,
}

/// One way the team's own games can go.
#[derive(Debug, Clone)]
pub struct Way {
    pub given: Given,
    /// The half wins it adds.
    pub gained: u32,
}

/// Every way `team`'s own games left can go.
pub fn own_results(field: &Field, team: Team) -> Vec<Way> {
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
pub fn cap(field: &Field, way: &Way, rival: Team, number: u32) -> u32 {
    let losses = (2 * number).saturating_sub(way.gained);
    field.most(rival).saturating_sub(losses)
}

/// A fact the page states about one team's goal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Kind {
    /// Every finish is In.
    Clinched,
    /// Every finish is Out.
    Out,
    /// This many of its own wins clinch, whatever else happens.
    Wins(u32),
    /// Magic numbers that all have to reach zero: once the team's wins and
    /// each rival's losses reach that rival's number, every finish is In.
    AllOf(Vec<(Team, u32)>),
    /// A magic number that is enough alone: once the team's wins and this
    /// rival's losses reach it, every finish is In.
    AnyOf(Team, u32),
    /// A list of results that clinches.
    Results(Vec<week::Result>),
    /// [`Kind::AllOf`] for the finishes in which the team wins every game it
    /// has left: what else it takes when winning out isn't enough.
    WinningOut(Vec<(Team, u32)>),
    /// No finish ends on exactly the goal's seed.
    NotThisSeed,
}

/// A fact and its proof: one tree for each claim [`claims`] lists for it,
/// in that order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fact {
    pub kind: Kind,
    pub trees: Vec<Node>,
}

/// The claims about every finish that together are `kind`, or `None` for a
/// fact that can't be stated here (numbers with too many games left, a
/// result in a game that isn't one).
pub fn claims(field: &Field, team: Team, goal: Goal, kind: &Kind) -> Option<Vec<Claim>> {
    let claim = |says: Says, given: Given| Claim {
        team,
        goal,
        says,
        given,
    };
    let close = field.games_left(team) <= MOST_GAMES_LEFT;
    // A number against the team itself would cap the team, not a rival.
    let own = match kind {
        Kind::AllOf(numbers) | Kind::WinningOut(numbers) => {
            numbers.iter().any(|&(rival, _)| rival == team)
        }
        Kind::AnyOf(rival, _) => *rival == team,
        _ => false,
    };
    if own {
        return None;
    }
    // "Every finish is In" once each rival has done its part of its number.
    let numbered = |way: Way, numbers: &[(Team, u32)]| {
        let mut given = way.given.clone();
        for &(rival, number) in numbers {
            given.caps[rival.index()] = cap(field, &way, rival, number);
        }
        claim(Says::In, given)
    };
    let ways = || own_results(field, team).into_iter();
    let best = 2 * field.games_left(team);
    Some(match kind {
        Kind::Clinched => vec![claim(Says::In, Given::nothing(field))],
        Kind::Out => vec![claim(Says::Out, Given::nothing(field))],
        Kind::Wins(wins) if close => ways()
            .filter(|way| way.gained == 2 * wins)
            .map(|way| claim(Says::In, way.given))
            .collect(),
        Kind::AllOf(numbers) if close => ways().map(|way| numbered(way, numbers)).collect(),
        Kind::WinningOut(numbers) if close => ways()
            .filter(|way| way.gained == best)
            .map(|way| numbered(way, numbers))
            .collect(),
        Kind::AnyOf(rival, number) if close => ways()
            .map(|way| numbered(way, &[(*rival, *number)]))
            .collect(),
        Kind::NotThisSeed if close => ways()
            .map(|way| claim(Says::NotThisSeed, way.given))
            .collect(),
        Kind::Results(results) => vec![claim(Says::In, week::given(field, results)?)],
        Kind::Wins(_)
        | Kind::AllOf(_)
        | Kind::WinningOut(_)
        | Kind::AnyOf(..)
        | Kind::NotThisSeed => return None,
    })
}
