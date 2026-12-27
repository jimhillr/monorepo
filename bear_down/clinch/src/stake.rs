//! What a game can do to a goal, proven (decision 0026, point 1): it can't
//! matter, one side never hurts, or it depends on other games. Anything
//! else is "ran out of time" and says so.

use std::sync::Arc;

use bear_down_core::{Outcome, Team};

use crate::field::{Field, Goal, Left};
use crate::numbers::search;
use crate::pair::{PairClaim, breaks, check};
use crate::pair_sample::Sample;
use crate::pair_search::{MOST_POSITIONS, MOST_TOGETHER, build, edges as edges_of, prove};

/// What is proven of one game and one goal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stake {
    /// The goal's value is the same after every result, in every finish.
    Never,
    /// This team's win is never worse for the goal than its loss, and in
    /// some finish it is better.
    Helps(Team),
    /// In some finish a home win is better, in another an away win.
    Depends,
    /// It can matter: this team's win is better in some finish. Whether it
    /// is ever worse ran out of time.
    AtLeast(Team),
    /// Only a tie is worth anything else.
    OnlyATie,
    /// Ran out of time.
    Unknown,
}

impl Stake {
    /// Whether some finish shows that the game matters.
    pub fn matters(self) -> bool {
        !matches!(self, Stake::Never | Stake::Unknown)
    }
}

/// What each of this week's games can do to one goal.
pub struct Stakes<'a> {
    field: &'a Field,
    team: Team,
    goal: Goal,
    sample: Arc<Sample>,
    /// Finishes at the goal's edge, to build others from.
    edges: Vec<Vec<Outcome>>,
    most: u32,
}

impl<'a> Stakes<'a> {
    pub fn new(field: &'a Field, team: Team, goal: Goal) -> Stakes<'a> {
        Stakes::within(field, team, goal, MOST_POSITIONS)
    }

    pub fn within(field: &'a Field, team: Team, goal: Goal, most: u32) -> Stakes<'a> {
        let sample = Sample::of(field);
        let known = search(field, team, goal).witnesses;
        let known: Vec<Vec<Outcome>> = known.not_in.into_iter().chain(known.not_out).collect();
        let mut edges = sample.at_the_edge(field, team, goal);
        edges.extend(edges_of(field, team, goal, &known, sample.finishes()));
        Stakes {
            field,
            team,
            goal,
            sample,
            edges,
            most,
        }
    }

    /// What each of this week's games can do, by its place in
    /// [`Field::left`].
    pub fn all(&self) -> Vec<(usize, Stake)> {
        let left = &self.field.left;
        let games: Vec<usize> = (0..left.len())
            .filter(|&game| Some(left[game].week) == self.field.week)
            .collect();
        self.of(&games)
    }

    /// What each of `games` can do.
    pub fn of(&self, games: &[usize]) -> Vec<(usize, Stake)> {
        let field = self.field;
        let mut known: Vec<Known> = games.iter().map(|_| Known::default()).collect();
        // The games of teams that can finish level with ours are asked about
        // one by one, the rest together: the same tree serves them all.
        let near = |game: &Left| {
            game.has(self.team)
                || field.pool(self.team, self.goal).into_iter().any(|other| {
                    game.has(other)
                        && field.points[other.index()] <= field.most(self.team)
                        && field.most(other) >= field.points[self.team.index()]
                })
        };
        let (alone, together): (Vec<usize>, Vec<usize>) =
            (0..games.len()).partition(|&place| near(&field.left[games[place]]));
        let batches = alone
            .into_iter()
            .flat_map(|place| [vec![(place, 0)], vec![(place, 1)]])
            .chain([together
                .iter()
                .flat_map(|&place| [0, 1, 2, 3].map(|ask| (place, ask)))
                .collect()]);
        for batch in batches {
            self.ask(games, &batch, &mut known);
        }
        // Whether a tie is worth something else, once neither side is.
        for (place, &game) in games.iter().enumerate() {
            let even = known[place].0[..2] == [Some(true), Some(true)];
            if even && near(&field.left[game]) {
                self.ask(games, &[(place, 2), (place, 3)], &mut known);
            }
        }
        let read = |(&game, known): (&usize, &Known)| (game, known.stake(&field.left[game]));
        games.iter().zip(&known).map(read).collect()
    }

    /// Finds what it can of `asked`: a game's place in `games` and which of
    /// [`ASKED`].
    fn ask(&self, games: &[usize], asked: &[(usize, usize)], known: &mut [Known]) {
        let field = self.field;
        let claim = |&(place, ask): &(usize, usize)| {
            let (better, worse) = ASKED[ask];
            PairClaim {
                team: self.team,
                goal: self.goal,
                game: games[place],
                better,
                worse,
            }
        };
        let find = |one: PairClaim| asked.iter().copied().find(|other| claim(other) == one);
        let mut open = Vec::new();
        for asked in asked {
            let drawn = (asked.1 < 2)
                .then(|| self.sample.breaks(field, claim(asked)))
                .flatten();
            match drawn {
                Some(_) => known[asked.0].0[asked.1] = Some(false),
                None => open.push(claim(asked)),
            }
        }
        // A tie only counts once neither side does.
        open.retain(|one| match find(*one) {
            Some((place, ask)) => ask < 2 || !known[place].0[..2].contains(&Some(false)),
            None => false,
        });
        let most = if asked.len() > 2 {
            MOST_TOGETHER
        } else {
            self.most
        };
        let found = prove(field, &open, most);
        let holds = found
            .tree
            .as_ref()
            .is_some_and(|tree| check(field, &found.hold, tree).is_ok());
        let mut set = |one: PairClaim, answer: bool| {
            if let Some((place, ask)) = find(one) {
                known[place].0[ask] = Some(answer);
            }
        };
        if holds {
            found.hold.iter().for_each(|&one| set(one, true));
        }
        for (one, finish) in &found.broken {
            if breaks(field, *one, finish) {
                set(*one, false);
            }
        }
        for &one in &found.left {
            if build(field, one, &self.edges).is_some_and(|finish| breaks(field, one, &finish)) {
                set(one, false);
            }
        }
    }
}

/// The pairs of results asked about: whether the first is never worse than
/// the second.
const ASKED: [(Outcome, Outcome); 4] = [
    (Outcome::HomeWin, Outcome::AwayWin),
    (Outcome::AwayWin, Outcome::HomeWin),
    (Outcome::Tie, Outcome::HomeWin),
    (Outcome::HomeWin, Outcome::Tie),
];

/// The answers to [`ASKED`] for one game, `None` where time ran out.
#[derive(Debug, Clone, Copy, Default)]
struct Known([Option<bool>; 4]);

impl Known {
    fn stake(&self, game: &Left) -> Stake {
        let [home, away, tie, side] = self.0;
        match (home, away) {
            (Some(false), Some(false)) => Stake::Depends,
            (Some(true), Some(false)) => Stake::Helps(game.home),
            (Some(false), Some(true)) => Stake::Helps(game.away),
            (None, Some(false)) => Stake::AtLeast(game.home),
            (Some(false), None) => Stake::AtLeast(game.away),
            (Some(true), Some(true)) => match (tie, side) {
                (Some(true), Some(true)) => Stake::Never,
                (Some(false), _) | (_, Some(false)) => Stake::OnlyATie,
                _ => Stake::Unknown,
            },
            _ => Stake::Unknown,
        }
    }
}
