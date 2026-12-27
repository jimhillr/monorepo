//! What one game can do to a goal, as claims about pairs of finishes that
//! differ in that game alone (decision 0026, points 1 and 5), and the
//! checker for them. Like [`crate::check`] it has no search in it.
//!
//! "The goal is never worse off with this result than with that one" is a
//! tree over the other games. Its leaves prove one side of the pair with the
//! lemmas [`crate::check`] already tests, or show that the two finishes can't
//! come out the wrong way round. "This result can matter" is two finishes.

use bear_down_core::{Outcome, Team};

use crate::certificate::{Leaf, Node, Size};
use crate::check::{Judge, Refusal, Rules, gain, walk};
use crate::claim::{Claim, Given, Says};
use crate::field::{Allowed, Field, Goal};
use crate::margin::{Margin, Open, Strength};
use crate::pair_ties::Hangs;
use crate::rules::{Bounds, OUTCOMES, Value, played, value};

/// "In every finish, `team`'s `goal` is at least as well off with `better`
/// as the result of `game` as with `worse`."
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PairClaim {
    pub team: Team,
    pub goal: Goal,
    /// The game's place in [`Field::left`].
    pub game: usize,
    pub better: Outcome,
    pub worse: Outcome,
}

/// How good a value is: In beats Open beats Out.
pub fn rank(value: Value) -> u8 {
    match value {
        Value::In => 2,
        Value::Open => 1,
        Value::Out => 0,
    }
}

/// What two finishes that differ in one game can be told apart by, for
/// claims about one team's goal.
pub(crate) struct Pairs<'a> {
    pub field: &'a Field,
    pub team: Team,
    pub goal: Goal,
    /// The teams that count for the goal, ours left out.
    pool: Vec<Team>,
    is_in: Claim,
    is_out: Claim,
}

/// The teams that can still finish level with ours.
pub(crate) struct Near {
    pub teams: Vec<Team>,
    pub bounds: Bounds,
}

impl Near {
    /// Whether they and ours have one result left in every game.
    pub fn all_fixed(&self, team: Team) -> bool {
        let fixed = |team: &Team| self.bounds.low[team.index()] == self.bounds.high[team.index()];
        fixed(&team) && self.teams.iter().all(fixed)
    }
}

/// The teams level with ours at a leaf, their strength margins and how the
/// goal hangs on them.
pub(crate) struct Level {
    pub teams: Vec<Team>,
    margins: Vec<[Margin; 2]>,
    hangs: Option<Hangs>,
}

impl<'a> Pairs<'a> {
    pub fn new(field: &'a Field, team: Team, goal: Goal) -> Pairs<'a> {
        let one = |says: Says| Claim {
            team,
            goal,
            says,
            given: Given::nothing(field),
        };
        Pairs {
            field,
            team,
            goal,
            pool: field.pool(team, goal),
            is_in: one(Says::In),
            is_out: one(Says::Out),
        }
    }

    /// `allowed` with `result` as what `game` may have.
    fn with(allowed: &[Allowed], game: usize, result: Allowed) -> Vec<Allowed> {
        let mut allowed = allowed.to_vec();
        allowed[game] = result;
        allowed
    }

    /// The teams near ours over the finishes `allowed` leaves.
    pub fn near(&self, allowed: &[Allowed]) -> Option<Near> {
        let bounds = Bounds::of(self.field, allowed)?;
        let ours = self.team.index();
        let teams = self
            .pool
            .iter()
            .copied()
            .filter(|team| {
                bounds.low[team.index()] <= bounds.high[ours]
                    && bounds.high[team.index()] >= bounds.low[ours]
            })
            .collect();
        Some(Near { teams, bounds })
    }

    fn rules(&self, claim: &'a Claim) -> Rules<'a> {
        Rules {
            field: self.field,
            claim,
        }
    }

    /// One value in every finish, on records alone.
    pub fn records(&'a self, bounds: &Bounds) -> bool {
        self.rules(&self.is_in).records(bounds) || self.rules(&self.is_out).records(bounds)
    }

    /// One value in every finish, with the tiebreakers of teams whose games
    /// are all fixed played out.
    pub fn settled(&'a self, bounds: &Bounds, allowed: &[Allowed]) -> bool {
        [&self.is_in, &self.is_out]
            .into_iter()
            .any(|claim| self.rules(claim).settled(bounds, allowed, true).is_ok())
    }

    /// The goal is reached with the better result, or missed with the worse
    /// one, in every finish.
    pub fn one_side(&'a self, claim: PairClaim, allowed: &[Allowed], ties: bool) -> bool {
        [(&self.is_in, claim.better), (&self.is_out, claim.worse)]
            .into_iter()
            .any(|(says, result)| {
                let allowed = Self::with(allowed, claim.game, Allowed::only(result));
                let rules = self.rules(says);
                Bounds::of(self.field, &allowed).is_some_and(|bounds| {
                    rules.records(&bounds)
                        || (ties && rules.settled(&bounds, &allowed, true).is_ok())
                })
            })
    }

    /// Theorem A, and a little more: no team near ours plays in the game,
    /// and each of them (and ours) ends with as many wins over its home team
    /// as over its away team, and as many games against each. Then no
    /// result of it moves one of their strengths against another's.
    pub fn untouched(&self, game: usize, near: &Near, allowed: &[Allowed]) -> bool {
        near.teams
            .iter()
            .chain([&self.team])
            .all(|&team| !self.field.left[game].has(team) && self.even(team, game, allowed))
    }

    /// Whether `team` surely ends with as many wins over, and games against,
    /// the game's home team as its away team.
    fn even(&self, team: Team, game: usize, allowed: &[Allowed]) -> bool {
        let game = &self.field.left[game];
        let count = |other: Team| {
            let record = self.field.standings.record_against(team, other);
            let mut count = (record.wins, record.games());
            for (left, allowed) in self.field.left.iter().zip(allowed) {
                if left.has(team) && left.has(other) {
                    count.0 += u32::from(allowed.single()? == left.win(team));
                    count.1 += 1;
                }
            }
            Some(count)
        };
        match (count(game.home), count(game.away)) {
            (Some(home), Some(away)) => home == away,
            _ => false,
        }
    }

    /// The teams level with ours, once they all have their games fixed.
    pub fn level(&self, allowed: &[Allowed]) -> Option<Level> {
        let near = self.near(allowed)?;
        if !near.all_fixed(self.team) {
            return None;
        }
        let finish = first(allowed);
        let standings = played(self.field, |index| finish[index]);
        let margins = near.teams.iter().map(|&other| {
            [Strength::Victory, Strength::Schedule]
                .map(|kind| Margin::new(&standings, self.team, other, kind))
        });
        let open = Open {
            field: self.field,
            allowed,
        };
        Some(Level {
            margins: margins.collect(),
            hangs: Hangs::of(open, self.team, self.goal, &finish),
            teams: near.teams,
        })
    }

    /// Lemma 3 for a pair. Every team that can finish level with ours has its
    /// games fixed, and none of them (nor ours) plays in the game. So the
    /// same teams are level after both results, only strength can tell the
    /// two finishes apart, and either of these is enough:
    ///
    /// - the game moves no two of them apart at all;
    /// - the goal hangs on ties of two ([`Hangs`]), winning one is never
    ///   worse, and the better result moves our strength of victory in each
    ///   up, or leaves it and does not move strength of schedule down.
    pub fn shift(&self, claim: PairClaim, level: &Level) -> bool {
        let game = &self.field.left[claim.game];
        if game.has(self.team) || level.teams.iter().any(|&other| game.has(other)) {
            return false;
        }
        // Level by level with ours is level with each other.
        level
            .margins
            .iter()
            .all(|both| self.moved(claim, both) == [0, 0])
            || level.hangs.as_ref().is_some_and(|hangs| {
                hangs.monotone() && self.ties_move_up(claim, level, &hangs.rivals)
            })
    }

    /// [`Pairs::shift`] when a team that may be near plays in the game. The
    /// same teams are level after both results, and however their ties go,
    /// the goal is reached with the better result if it is with the worse.
    pub fn shift_apart(&self, claim: PairClaim, allowed: &[Allowed]) -> bool {
        let level = |result| self.level(&Self::with(allowed, claim.game, Allowed::only(result)));
        let (Some(better), Some(worse)) = (level(claim.better), level(claim.worse)) else {
            return false;
        };
        let game = &self.field.left[claim.game];
        let playing = |team: Team| game.has(team);
        let (Some(with), Some(without)) = (&better.hangs, &worse.hangs) else {
            return false;
        };
        better.teams == worse.teams
            && !playing(self.team)
            && !better.teams.iter().copied().any(playing)
            && with.monotone()
            && without.monotone()
            && with.agrees(without)
            && (0..8).all(|ways: usize| with.reached[ways] || !without.reached[ways])
            && self.ties_move_up(claim, &better, &with.rivals)
            && self.ties_move_up(claim, &better, &without.rivals)
    }

    fn ties_move_up(&self, claim: PairClaim, level: &Level, rivals: &[Option<Team>]) -> bool {
        rivals.iter().flatten().all(|rival| {
            let place = level.teams.iter().position(|other| other == rival);
            place.is_some_and(|place| self.moved(claim, &level.margins[place]) >= [0, 0])
        })
    }

    /// How far the better result moves two margins past the worse one.
    fn moved(&self, claim: PairClaim, margins: &[Margin; 2]) -> [i64; 2] {
        [0, 1].map(|kind: usize| {
            let term = |result| margins[kind].term(self.field, claim.game, result);
            term(claim.better) - term(claim.worse)
        })
    }

    /// Lemma 5: it is our team's own game, and `better` is no worse for it.
    pub fn own(&self, claim: PairClaim) -> bool {
        let game = &self.field.left[claim.game];
        let ours = |result| gain(game, self.team, result);
        game.has(self.team) && ours(claim.better) >= ours(claim.worse)
    }
}

/// The first finish `allowed` leaves.
pub(crate) fn first(allowed: &[Allowed]) -> Vec<Outcome> {
    let first = |allowed: &Allowed| {
        OUTCOMES
            .into_iter()
            .find(|&outcome| allowed.allows(outcome))
    };
    allowed
        .iter()
        .map(|allowed| first(allowed).unwrap_or(Outcome::Tie))
        .collect()
}

/// The claims one tree proves together: all about one team's goal.
struct Together<'a> {
    pairs: Pairs<'a>,
    claims: &'a [PairClaim],
}

impl Judge for Together<'_> {
    /// No game is set without a branch: a pair of finishes is compared, and
    /// the worst case for one is not the worst for the other.
    fn own(&self, game: usize, _: Outcome, _: &[Allowed]) -> Result<(), Refusal> {
        Err(Refusal::NotOwnResult(game))
    }

    fn leaf(&self, leaf: Leaf, allowed: &[Allowed]) -> Result<(), Refusal> {
        // A claim is about a game with every result still possible.
        if let Some(claim) = self
            .claims
            .iter()
            .find(|claim| allowed[claim.game] != Allowed::ANY)
        {
            return Err(Refusal::SplitOnClaimed(claim.game));
        }
        let pairs = &self.pairs;
        let near = pairs.near(allowed).ok_or(Refusal::Bounds)?;
        let every = |holds: &dyn Fn(PairClaim) -> bool| self.claims.iter().all(|&one| holds(one));
        let holds = match leaf {
            Leaf::Records => {
                pairs.records(&near.bounds) || every(&|one| pairs.one_side(one, allowed, false))
            }
            Leaf::Margin => pairs.settled(&near.bounds, allowed),
            Leaf::Untouched => every(&|one| pairs.untouched(one.game, &near, allowed)),
            Leaf::Shift => {
                let level = pairs.level(allowed);
                every(&|one| holds_at(pairs, one, allowed, level.as_ref()))
            }
            Leaf::OwnGame => every(&|one| pairs.own(one)),
            Leaf::Settled | Leaf::Capped(_) => false,
        };
        if holds {
            Ok(())
        } else {
            Err(Refusal::PairLeaf(leaf))
        }
    }
}

/// Whether one claim holds at a [`Leaf::Shift`].
pub(crate) fn holds_at(
    pairs: &Pairs<'_>,
    claim: PairClaim,
    allowed: &[Allowed],
    level: Option<&Level>,
) -> bool {
    let shift = match level {
        Some(level) => pairs.shift(claim, level),
        None => pairs.shift_apart(claim, allowed),
    };
    shift || pairs.one_side(claim, allowed, true)
}

/// Whether `tree` proves every one of `claims`, which are all about one
/// team's goal.
pub fn check(field: &Field, claims: &[PairClaim], tree: &Node) -> Result<Size, Refusal> {
    let Some(&PairClaim { team, goal, .. }) = claims.first() else {
        return Err(Refusal::NotAClaim);
    };
    for claim in claims {
        if (claim.team, claim.goal) != (team, goal) {
            return Err(Refusal::NotAClaim);
        }
        if claim.game >= field.left.len() {
            return Err(Refusal::NoSuchGame(claim.game));
        }
    }
    let mut allowed = vec![Allowed::ANY; field.left.len()];
    let mut size = Size::default();
    let judge = Together {
        pairs: Pairs::new(field, team, goal),
        claims,
    };
    walk(tree, &mut allowed, &judge, &mut size)?;
    Ok(size)
}

/// Whether `results`, a finish, breaks `claim`: with the same results
/// everywhere else, the goal is worse off with the better result than with
/// the worse one. It is the proof that the game can matter.
pub fn breaks(field: &Field, claim: PairClaim, results: &[Outcome]) -> bool {
    match ends(field, claim, results) {
        Some((better, worse)) => rank(better) < rank(worse),
        None => false,
    }
}

/// The goal's value in `results` with the claim's better and worse result.
pub fn ends(field: &Field, claim: PairClaim, results: &[Outcome]) -> Option<(Value, Value)> {
    let mut results = results.to_vec();
    let mut with = |result| {
        *results.get_mut(claim.game)? = result;
        value(field, claim.team, claim.goal, &results)
    };
    Some((with(claim.better)?, with(claim.worse)?))
}
