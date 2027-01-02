//! Whether any way the games left can go has a team miss, or reach, a goal.
//!
//! [`miss`] looks for a finish in which the team misses its goal; when there
//! is none the goal is clinched. [`can_make`] looks for a finish in which it
//! reaches it; when there is none the team is out. Both play the NFL's
//! tiebreakers on every finish that comes down to one, and both lean the
//! safe way on what our rules can't settle (the steps after strength of
//! schedule): where it can change the goal it counts against a clinch and
//! against an elimination. So a team is only ever called in or out when it
//! is certain.
//!
//! A tie that reaches strength of victory or of schedule while games are
//! left is settled by the exact range of its margin ([`crate::margin`]).
//! When the range crosses zero, the finish at its far end is played out: it
//! is usually the finish looked for. Only when it isn't does the search fix
//! one more game, the one that moves the margin most.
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

use bear_down_core::{Outcome, Standings, Team, Tiebreak};

use crate::certificate::{Leaf, Node};
use crate::claim::{Claim, Given, Says};
use crate::field::{Allowed, Field, Goal, points};
use crate::margin::{Margin, Open, Strength};
use crate::rules::{
    OUTCOMES, kept_under, may_end_on, missed, played, range, reaches_unless, unsettled,
};

/// How many positions one question may look at before giving up, which
/// counts as "not certain". Real questions from week 15 on use a few
/// hundred.
pub const MOST_NODES: u32 = 20_000;

/// How many games one question may fix only for a strength margin. Past it
/// the tie counts as unsettled, as if nothing were known about it.
const MOST_MARGIN_SPLITS: u32 = 300;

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
    hunt(field, claim).run()
}

/// [`prove`], giving up after `most` positions.
pub fn prove_within(field: &Field, claim: &Claim, most: u32) -> Result<Proof, Finish> {
    let mut hunt = hunt(field, claim);
    hunt.most = most;
    hunt.run()
}

/// [`prove`] with every tie that reaches strength of victory or schedule
/// left unsettled, for the tests to hold [`prove`] against.
#[cfg(test)]
pub fn prove_without_margins(field: &Field, claim: &Claim) -> Result<Proof, Finish> {
    let mut hunt = hunt(field, claim);
    hunt.margins = false;
    hunt.run()
}

fn hunt<'a>(field: &'a Field, claim: &Claim) -> Hunt<'a> {
    let want = match claim.says {
        Says::In => Want::Miss,
        Says::Out => Want::Make,
        Says::NotThisSeed => Want::Exactly(Says::better(claim.goal, field.wild_cards)),
    };
    Hunt::new(field, claim.team, claim.goal, &claim.given, want)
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

/// [`miss`] with every tie that reaches strength of victory still open while
/// games are left. The finish it hands back names only the results that
/// decide records, so a list built from it never pins down the games that
/// move strength of victory. A guide for [`crate::ways`].
pub fn miss_with_strength_open(
    field: &Field,
    team: Team,
    goal: Goal,
    given: &Given,
) -> Option<Finish> {
    let mut hunt = Hunt::new(field, team, goal, given, Want::Miss);
    hunt.margins = false;
    hunt.run().err()
}

/// [`miss_with_strength_open`] with those ties given to `team`. No finish
/// means that only such a tie can still cost it the goal.
pub fn miss_but_for_strength(
    field: &Field,
    team: Team,
    goal: Goal,
    given: &Given,
) -> Option<Finish> {
    let mut hunt = Hunt::new(field, team, goal, given, Want::Miss);
    hunt.margins = false;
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
    /// Whether strength margins are added up, or count as unsettled.
    margins: bool,
    /// The first finish that rests on a strength margin.
    doubt: Option<Finish>,
    /// The splits still allowed only for a strength margin.
    margin_splits: u32,
    /// A tie that can't be settled counts as won.
    lenient: bool,
    /// The positions it may look at.
    most: u32,
    /// The tiebreakers gave a finish further up that may break a cap, so
    /// from here the caps are played out and nothing else is asked.
    caps_only: bool,
}

/// What the standings say once only the tiebreakers are left.
enum Verdict {
    /// Proven, by this leaf.
    Holds(Leaf),
    /// This finish is the one looked for.
    Found(Finish),
    /// A strength margin can still go either way, and this game moves it.
    Split(usize),
    /// No finish was built that keeps every capped team that has to stay
    /// below this one there.
    Unkept,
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
            margins: true,
            doubt: None,
            margin_splits: MOST_MARGIN_SPLITS,
            lenient: false,
            most: MOST_NODES,
            caps_only: false,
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
    ///
    /// Settling strength margins opens parts of the tree that would
    /// otherwise end at the first such tie, and a big question can then run
    /// out of positions. The finish at that first tie is the answer then,
    /// as if strength were never settled, so knowing more never answers
    /// less.
    fn run(mut self) -> Result<Proof, Finish> {
        let mut tree = match self.step() {
            Ok(tree) => tree,
            Err(finish) if finish.unsure => return Err(self.doubt.take().unwrap_or(finish)),
            Err(finish) => return Err(finish),
        };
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

    /// `team` and its first game without a result.
    fn first_game(&self, team: Option<Team>) -> Option<(Team, usize)> {
        let team = team?;
        let game =
            |&index: &usize| self.results[index].is_none() && self.field.left[index].has(team);
        Some((team, (0..self.results.len()).find(game)?))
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
            unsure: self.nodes > self.most,
            fixed: self.results.clone(),
            positions: self.nodes,
        }
    }

    /// `Ok` with the proof that no finish from here is the one wanted, or
    /// `Err` with one that may be.
    fn step(&mut self) -> Result<Node, Finish> {
        self.nodes += 1;
        if self.nodes > self.most {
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
        let near = self
            .pool
            .iter()
            .copied()
            .filter(|&t| open(t) && self.low[t.index()] <= mark && self.top(t) >= mark)
            .max_by_key(|&t| self.top(t));
        let caps_only = self.caps_only;
        // With no team left that can finish level, the tiebreakers decide. A
        // team its cap keeps below this one is apart like any other, so a
        // proof ends here. A finish doesn't: the one the tiebreakers gave
        // may break a cap, and the caps are played out first.
        let judged = (near.is_none() && !(capped.is_some() && caps_only)).then(|| self.judge());
        let next = match (judged, capped) {
            (None, capped) => self.first_game(near.or(capped)),
            (Some(Verdict::Holds(leaf)), _) => return Ok(Node::Leaf(leaf)),
            (Some(Verdict::Found(finish)), None) => return Err(finish),
            (Some(Verdict::Split(index)), None) => {
                self.margin_splits -= 1;
                Some((self.field.left[index].home, index))
            }
            (Some(Verdict::Unkept), capped) => self.first_game(capped),
            (Some(Verdict::Found(_) | Verdict::Split(_)), capped) => {
                self.caps_only = true;
                self.first_game(capped)
            }
        };
        let Some((team, index)) = next else {
            // An open team always has a game without a result, so this
            // isn't reached. With nothing to split on nothing is proven.
            let mut finish = self.finish();
            finish.unsure = true;
            self.caps_only = caps_only;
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
            match found {
                Ok(node) => branches[place] = Some(Box::new(node)),
                Err(finish) => {
                    self.caps_only = caps_only;
                    return Err(finish);
                }
            }
        }
        self.caps_only = caps_only;
        Ok(Node::Split {
            game: index,
            branches,
        })
    }

    /// Every team that can finish level with this one has played all its
    /// games, so only the tiebreakers are left. The other games don't
    /// matter except to strength of victory and of schedule.
    fn judge(&mut self) -> Verdict {
        let allowed: Vec<Allowed> = self
            .results
            .iter()
            .zip(&self.allowed)
            .map(|(result, &allowed)| result.map_or(allowed, Allowed::only))
            .collect();
        let mark = self.mark();
        let under = |team: Team| {
            self.low[team.index()] <= mark
                && self.high[team.index()] >= mark
                && self.top(team) < mark
        };
        let Some(first) = kept_under(self.field, &allowed, under, mark) else {
            return Verdict::Unkept;
        };
        let standings = played(self.field, |index| first[index]);
        let open = Open {
            field: self.field,
            allowed: &allowed,
        };
        if !self.wanted(&standings, &|tie| unsettled(tie, false)) {
            return Verdict::Holds(Leaf::Settled);
        }
        if !self.margins {
            return Verdict::Found(self.finish());
        }
        if self.doubt.is_none() {
            self.doubt = Some(self.finish());
        }
        if !self.wanted(&standings, &|tie| !open.settled(&standings, tie)) {
            return Verdict::Holds(Leaf::Margin);
        }
        let shows = |results: &[Outcome]| {
            let standings = played(self.field, |index| results[index]);
            self.wanted(&standings, &|tie| tie.step.is_none())
        };
        let found = |results: Vec<Outcome>| {
            let mut finish = self.finish();
            finish.fixed = results.into_iter().map(Some).collect();
            Verdict::Found(finish)
        };
        if self.wanted(&standings, &|tie| tie.step.is_none()) {
            return found(first);
        }
        // The game that moves an unsettled margin the most.
        let mut widest: Option<(i64, usize)> = None;
        for (ahead, behind) in self.crossing(&standings, open) {
            let margins = [Strength::Victory, Strength::Schedule]
                .map(|kind| Margin::new(&standings, ahead, behind, kind));
            for sign in [-1, 1] {
                let results = far_end(open, &margins, sign);
                if shows(&results) {
                    return found(results);
                }
            }
            for index in (0..allowed.len()).filter(|&index| allowed[index].single().is_none()) {
                let moves = margins
                    .iter()
                    .map(|margin| spread(open, margin, index))
                    .find(|&moves| moves > 0);
                if let Some(moves) = moves
                    && widest.is_none_or(|(most, _)| moves > most)
                {
                    widest = Some((moves, index));
                }
            }
        }
        match widest {
            Some((_, index)) if self.margin_splits > 0 => Verdict::Split(index),
            // Not known, which both questions are safe with.
            _ => Verdict::Found(self.finish()),
        }
    }

    /// Whether `standings` may be the finish looked for. A tie that is
    /// `unsettled` may go either way, so it is never ruled out.
    fn wanted(&self, standings: &Standings, open_tie: &dyn Fn(&Tiebreak) -> bool) -> bool {
        let wild_cards = self.field.wild_cards;
        let reached = |goal| reaches_unless(standings, self.team, goal, wild_cards, open_tie);
        match self.want {
            Want::Miss => !reached(self.goal).unwrap_or(self.lenient),
            Want::Make => reached(self.goal) != Some(false),
            Want::Exactly(better) => {
                reached(self.goal) != Some(false)
                    && better.is_none_or(|goal| reached(goal) != Some(true))
            }
        }
    }

    /// The pairs of teams on this team's record whose tie still depends on
    /// other teams' games.
    fn crossing(&self, standings: &Standings, open: Open<'_>) -> Vec<(Team, Team)> {
        let mark = self.mark();
        let mut pairs = Vec::new();
        standings.seeds_traced(
            self.team.conference(),
            self.field.wild_cards,
            &mut |_| 0,
            &mut |tie| {
                let level = tie
                    .group
                    .iter()
                    .all(|&team| self.low[team.index()] == mark && self.high[team.index()] == mark);
                if level && unsettled(&tie, false) && !open.settled(standings, &tie) {
                    let first = tie.kept.first().copied();
                    let others = tie.group.iter().copied();
                    pairs.extend(first.into_iter().flat_map(|first| {
                        others
                            .clone()
                            .filter(move |&other| other != first)
                            .map(move |other| (first, other))
                    }));
                }
            },
        );
        pairs
    }
}

/// How far apart the results still allowed in the game at `index` move
/// `margin`.
fn spread(open: Open<'_>, margin: &Margin, index: usize) -> i64 {
    let terms = || {
        OUTCOMES
            .into_iter()
            .filter(|&outcome| open.allowed[index].allows(outcome))
            .map(|outcome| margin.term(open.field, index, outcome))
    };
    terms().max().unwrap_or(0) - terms().min().unwrap_or(0)
}

/// The finish at the high end of a tie's margins (the low end when `sign` is
/// -1): each game left goes the way that moves strength of victory most, or
/// strength of schedule when it can't move that.
fn far_end(open: Open<'_>, margins: &[Margin; 2], sign: i64) -> Vec<Outcome> {
    (0..open.allowed.len())
        .map(|index| {
            OUTCOMES
                .into_iter()
                .filter(|&outcome| open.allowed[index].allows(outcome))
                .max_by_key(|&outcome| {
                    let term = |margin: &Margin| sign * margin.term(open.field, index, outcome);
                    (term(&margins[0]), term(&margins[1]))
                })
                .unwrap_or(Outcome::Tie)
        })
        .collect()
}
