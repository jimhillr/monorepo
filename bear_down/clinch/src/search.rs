//! Whether any way the games left can go has a team miss, or reach, a goal.
//!
//! [`miss`] looks for a finish in which the team misses its goal; when there
//! is none the goal is clinched. [`can_make`] looks for a finish in which it
//! reaches it; when there is none the team is out. Both play the NFL's
//! tiebreakers on every finish that comes down to one, and both lean the
//! safe way on what our rules can't settle (strength of victory while games
//! are left, and the steps after strength of schedule): where it can change
//! the goal it counts against a clinch and against an elimination. So a team
//! is only ever called in or out when it is certain.
//!
//! The team's own games are fixed first, at the worst (or best) results
//! allowed: another win never costs it a place, since every team level with
//! it would then be behind (Lemma 5). That fixes its final record, and only
//! teams that could still finish level with or ahead of that record need
//! playing out (Lemma 1), which keeps the search small.
//!
//! [`can_end_on`] asks the same of one exact seed, and for that the team's
//! own games have to be given: another win can take it past the seed.
//!
//! When there is no such finish the search hands back why: a [`Node`] tree
//! with a step for each thing it did. [`crate::check`] verifies that tree
//! and trusts nothing in this file.

use bear_down_core::{Outcome, Team};

use crate::certificate::{Leaf, Node};
use crate::claim::{Claim, Given, Says};
use crate::field::{Allowed, Field, Goal, points};
use crate::rules::{OUTCOMES, may_end_on, missed, played, range, reaches};

/// How many positions one question may look at before giving up, which
/// counts as "not certain". Real questions from week 15 on use a few
/// hundred.
const MOST_NODES: u32 = 20_000;

/// A finish in which the team misses its goal: the teams that finish level
/// with it or ahead of it.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Finish {
    pub ahead: Vec<Team>,
    pub level: Vec<Team>,
    /// The search gave up, so this finish may not be a real one.
    pub unsure: bool,
    /// The results the search had fixed when it stopped, game by game.
    pub fixed: Vec<Option<Outcome>>,
    /// The positions the search looked at.
    pub positions: u32,
}

/// A proof and the positions the search looked at to find it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Proof {
    pub tree: Node,
    pub positions: u32,
}

/// A proof that every finish `claim` covers has its value, or a finish that
/// may not have it. The proof is not to be trusted until
/// [`crate::check::claim`] has verified it.
pub fn prove(field: &Field, claim: &Claim) -> Result<Proof, Finish> {
    let want = match claim.says {
        Says::In => Want::Miss,
        Says::Out => Want::Make,
        Says::NotThisSeed => Want::Exactly(Says::better(claim.goal, field.wild_cards)),
    };
    Hunt::new(field, claim.team, claim.goal, &claim.given, want).run()
}

/// Whether there may be a finish in which `team` ends on exactly `seed`.
/// `given` has to fix the team's own games.
pub fn can_end_on(field: &Field, team: Team, seed: usize, given: &Given) -> bool {
    let goal = Goal::seeded(seed, field.wild_cards);
    let better = Says::better(goal, field.wild_cards);
    Hunt::new(field, team, goal, given, Want::Exactly(better))
        .run()
        .is_err()
}

/// A finish in which `team` misses `goal`, if there may be one.
pub fn miss(field: &Field, team: Team, goal: Goal, given: &Given) -> Option<Finish> {
    Hunt::new(field, team, goal, given, Want::Miss).run().err()
}

/// [`miss`], with every tie our rules can't settle yet (strength of victory
/// and the steps after it) given to `team`. No finish means that only such a
/// tie can still cost it the goal. A guide for [`crate::ways`], not a proof.
pub fn miss_but_for_strength(
    field: &Field,
    team: Team,
    goal: Goal,
    given: &Given,
) -> Option<Finish> {
    let mut hunt = Hunt::new(field, team, goal, given, Want::Miss);
    hunt.lenient = true;
    hunt.run().err()
}

/// Whether there may be a finish in which `team` reaches `goal`.
pub fn can_make(field: &Field, team: Team, goal: Goal, given: &Given) -> bool {
    Hunt::new(field, team, goal, given, Want::Make)
        .run()
        .is_err()
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Want {
    Miss,
    Make,
    /// The goal and not the better one: one exact seed. The team's own games
    /// have to be fixed first, since another win can take it past the seed.
    Exactly(Option<Goal>),
}

struct Hunt<'a> {
    field: &'a Field,
    team: Team,
    goal: Goal,
    want: Want,
    caps: [u32; 32],
    allowed: Vec<Allowed>,
    pool: Vec<Team>,
    /// The team's own games that were set without a branch, in order.
    own: Vec<(usize, Outcome)>,
    results: Vec<Option<Outcome>>,
    /// The fewest and most half wins each team can finish on, given the
    /// results fixed so far.
    low: [u32; 32],
    high: [u32; 32],
    nodes: u32,
    /// A tie that can't be settled counts as won.
    lenient: bool,
}

impl<'a> Hunt<'a> {
    fn new(field: &'a Field, team: Team, goal: Goal, given: &Given, want: Want) -> Self {
        let mut hunt = Hunt {
            field,
            team,
            goal,
            want,
            caps: given.caps,
            allowed: given.allowed.clone(),
            // Which seed a division winner gets is between all of them.
            pool: match want {
                Want::Exactly(_) => field.pool(team, Goal::Playoffs),
                Want::Miss | Want::Make => field.pool(team, goal),
            },
            own: Vec::new(),
            results: vec![None; field.left.len()],
            low: field.points,
            high: field.points,
            nodes: 0,
            lenient: false,
        };
        for (index, (game, allowed)) in field.left.iter().zip(&mut hunt.allowed).enumerate() {
            if game.has(team) {
                let win = game.win(team);
                let loss = game.win(game.opponent(team));
                let order = match want {
                    Want::Miss => [loss, Outcome::Tie, win],
                    Want::Make | Want::Exactly(_) => [win, Outcome::Tie, loss],
                };
                if let Some(result) = order.into_iter().find(|&o| allowed.allows(o)) {
                    if allowed.single().is_none() {
                        hunt.own.push((index, result));
                    }
                    *allowed = Allowed::only(result);
                }
            }
            let (low, high) = range(*allowed);
            hunt.low[game.home.index()] += low.0;
            hunt.low[game.away.index()] += low.1;
            hunt.high[game.home.index()] += high.0;
            hunt.high[game.away.index()] += high.1;
        }
        for index in 0..field.left.len() {
            hunt.results[index] = hunt.allowed[index].single();
        }
        hunt
    }

    /// The proof starts with the own-game steps, the first game outermost.
    fn run(mut self) -> Result<Proof, Finish> {
        let mut tree = self.step()?;
        for &(game, result) in self.own.iter().rev() {
            tree = Node::Own {
                game,
                result,
                then: Box::new(tree),
            };
        }
        Ok(Proof {
            tree,
            positions: self.nodes,
        })
    }

    /// The team's final half wins.
    fn mark(&self) -> u32 {
        self.low[self.team.index()]
    }

    /// The most `team` can finish on, its cap included.
    fn top(&self, team: Team) -> u32 {
        self.high[team.index()].min(self.caps[team.index()])
    }

    /// Whether `goal` is missed when exactly `ahead` finish ahead.
    fn missed(&self, goal: Goal, ahead: impl Fn(Team) -> bool) -> bool {
        missed(self.team, goal, self.field.wild_cards, ahead)
    }

    /// Whether the records alone still let the team end on exactly its seed.
    fn may_end_there(&self) -> bool {
        let mark = self.mark();
        may_end_on(
            self.team,
            self.goal.seed(self.field.wild_cards),
            |t| self.low[t.index()] > mark,
            |t| self.top(t) >= mark,
        )
    }

    fn finish(&self) -> Finish {
        let mark = self.mark();
        let pool = || self.pool.iter().copied();
        Finish {
            ahead: pool().filter(|t| self.low[t.index()] > mark).collect(),
            level: pool()
                .filter(|&t| self.low[t.index()] <= mark && self.top(t) >= mark)
                .collect(),
            unsure: self.nodes > MOST_NODES,
            fixed: self.results.clone(),
            positions: self.nodes,
        }
    }

    /// `Ok` with the proof that no finish from here is the one wanted, or
    /// `Err` with one that may be.
    fn step(&mut self) -> Result<Node, Finish> {
        self.nodes += 1;
        if self.nodes > MOST_NODES {
            // Not certain, which is the answer both questions are safe with.
            return Err(self.finish());
        }
        if let Some(over) = Team::all().find(|t| self.low[t.index()] > self.caps[t.index()]) {
            return Ok(Node::Leaf(Leaf::Capped(over)));
        }
        let mark = self.mark();
        if matches!(self.want, Want::Exactly(_)) && !self.may_end_there() {
            return Ok(Node::Leaf(Leaf::Records));
        }
        let miss = self.missed(self.goal, |t| self.low[t.index()] > mark);
        let make = !self.missed(self.goal, |t| self.top(t) >= mark);
        // A cap still to be kept is played out, so the finish is a real one.
        let capped = Team::all().find(|t| self.high[t.index()] > self.caps[t.index()]);
        match self.want {
            Want::Miss if make => return Ok(Node::Leaf(Leaf::Records)),
            Want::Make | Want::Exactly(_) if miss => return Ok(Node::Leaf(Leaf::Records)),
            Want::Exactly(Some(better)) if !self.missed(better, |t| self.top(t) >= mark) => {
                return Ok(Node::Leaf(Leaf::Records));
            }
            Want::Exactly(better)
                if make
                    && capped.is_none()
                    && better
                        .is_none_or(|goal| self.missed(goal, |t| self.low[t.index()] > mark)) =>
            {
                return Err(self.finish());
            }
            Want::Miss if miss && capped.is_none() => return Err(self.finish()),
            Want::Make if make && capped.is_none() => return Err(self.finish()),
            _ => {}
        }
        let open = |team: Team| self.high[team.index()] > self.low[team.index()];
        let next = self
            .pool
            .iter()
            .copied()
            .filter(|&t| open(t) && self.low[t.index()] <= mark && self.top(t) >= mark)
            .max_by_key(|&t| self.top(t))
            .or(capped);
        let Some(team) = next else {
            return self.judge();
        };
        let Some(index) = (0..self.results.len())
            .find(|&i| self.results[i].is_none() && self.field.left[i].has(team))
        else {
            // An open team always has a game without a result, so this
            // isn't reached. With nothing to split on nothing is proven.
            let mut finish = self.finish();
            finish.unsure = true;
            return Err(finish);
        };
        let game = &self.field.left[index];
        let win = game.win(team);
        let loss = game.win(game.opponent(team));
        let order = match self.want {
            Want::Miss => [win, loss, Outcome::Tie],
            Want::Make | Want::Exactly(_) => [loss, win, Outcome::Tie],
        };
        let (home, away) = (game.home.index(), game.away.index());
        let was = self.allowed[index];
        let (low, high) = range(was);
        let mut branches: [Option<Box<Node>>; 3] = [None, None, None];
        for outcome in order.into_iter().filter(|&o| was.allows(o)) {
            let (h, a) = points(outcome);
            let before = [
                self.low[home],
                self.low[away],
                self.high[home],
                self.high[away],
            ];
            self.low[home] += h - low.0;
            self.low[away] += a - low.1;
            self.high[home] -= high.0 - h;
            self.high[away] -= high.1 - a;
            self.results[index] = Some(outcome);
            let found = self.step();
            self.results[index] = None;
            [
                self.low[home],
                self.low[away],
                self.high[home],
                self.high[away],
            ] = before;
            let place = match outcome {
                Outcome::HomeWin => 0,
                Outcome::AwayWin => 1,
                Outcome::Tie => 2,
            };
            branches[place] = Some(Box::new(found?));
        }
        Ok(Node::Split {
            game: index,
            branches,
        })
    }

    /// Every team that can finish level with this one has played all its
    /// games, so only the tiebreakers are left. The other games don't
    /// matter except to strength of victory and of schedule, which count as
    /// unsettled unless the whole season is decided.
    fn judge(&self) -> Result<Node, Finish> {
        let decided = self.results.iter().all(Option::is_some);
        let standings = played(self.field, |index| {
            self.results[index]
                .or_else(|| {
                    OUTCOMES
                        .into_iter()
                        .find(|&o| self.allowed[index].allows(o))
                })
                .unwrap_or(Outcome::Tie)
        });
        let reached = |goal| {
            let wild_cards = self.field.wild_cards;
            reaches(&standings, self.team, goal, wild_cards, decided)
        };
        // What isn't settled may go either way, so it is never ruled out.
        let wanted = match self.want {
            Want::Miss => !reached(self.goal).unwrap_or(self.lenient),
            Want::Make => reached(self.goal) != Some(false),
            Want::Exactly(better) => {
                reached(self.goal) != Some(false)
                    && better.is_none_or(|goal| reached(goal) != Some(true))
            }
        };
        if wanted {
            Err(self.finish())
        } else {
            Ok(Node::Leaf(Leaf::Settled))
        }
    }
}
