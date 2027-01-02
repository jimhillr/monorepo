//! The checker: whether a certificate proves its claim. There is no search
//! in it. It walks the tree it is given, tests the condition of the lemma
//! each step names, and plays leaves through the standings code. Nothing
//! the search does is trusted: a tree with a missing branch, a wrong leaf
//! or a step whose condition fails is refused, and the fact it came with
//! is not published (decision 0026, point 5, Theorem B).

use std::fmt;

use bear_down_core::{Outcome, Team, Tiebreak};

use crate::certificate::{Leaf, Node, Size};
use crate::claim::{Claim, Fact, Kind, Says, claims};
use crate::field::{Allowed, Field, Goal, Left};
use crate::margin::Open;
use crate::rules::{
    Bounds, OUTCOMES, Value, kept_under, may_end_on, missed, played, reaches_unless, unsettled,
    value,
};
use crate::tight::one_lower;

/// Why a certificate proves nothing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Refusal {
    /// The fact can't be stated as claims about every finish here.
    NotAClaim,
    /// The fact has a different number of proofs than claims.
    WrongCount { claims: usize, trees: usize },
    /// The claim's results don't line up with the games left.
    WrongGames,
    /// A step names a game that isn't left.
    NoSuchGame(usize),
    /// A split leaves out a result the claim allows.
    MissingBranch { game: usize, outcome: Outcome },
    /// A split covers a result the claim rules out.
    ExtraBranch { game: usize, outcome: Outcome },
    /// A split on a game with one result left.
    NothingToSplit(usize),
    /// An own-game step on a game the team doesn't play, or to a result
    /// that isn't the one Lemma 5 allows.
    NotOwnResult(usize),
    /// An own-game step that would break a cap the claim sets.
    OwnStepUnderCap(usize),
    /// The records can't be added up.
    Bounds,
    /// A records leaf where records alone don't decide it.
    RecordsDontDecide,
    /// A settled or margin leaf where this team can still finish level and has a
    /// game open.
    StillOpen(Team),
    /// A settled or margin leaf whose finish doesn't have the claimed value, or
    /// rests on a tie that can come out more than one way.
    WrongValue,
    /// A capped leaf whose team is still inside its cap.
    InsideCap(Team),
    /// A leaf of a claim about pairs of finishes whose condition fails, or
    /// one that only such a claim can use.
    PairLeaf(Leaf),
    /// A claim about pairs of finishes whose own game the tree splits on.
    SplitOnClaimed(usize),
    /// A finish that isn't a result for every game left.
    NotAFinish,
    /// A finish that has the value it was meant to rule out.
    FinishProvesNothing,
    /// A finish that doesn't reach the number one lower.
    FallsShort,
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Refusal::NotAClaim => write!(f, "not a claim about every finish"),
            Refusal::WrongCount { claims, trees } => {
                write!(f, "{trees} proofs for {claims} claims")
            }
            Refusal::WrongGames => write!(f, "the claim doesn't fit the games left"),
            Refusal::NoSuchGame(game) => write!(f, "no game {game} is left"),
            Refusal::MissingBranch { game, outcome } => {
                write!(f, "game {game} has no branch for {outcome:?}")
            }
            Refusal::ExtraBranch { game, outcome } => {
                write!(
                    f,
                    "game {game} has a branch for {outcome:?}, which is ruled out"
                )
            }
            Refusal::NothingToSplit(game) => write!(f, "game {game} has one result left"),
            Refusal::NotOwnResult(game) => {
                write!(
                    f,
                    "game {game} is not the team's own game at the result Lemma 5 allows"
                )
            }
            Refusal::OwnStepUnderCap(game) => {
                write!(f, "fixing game {game} would break a cap")
            }
            Refusal::Bounds => write!(f, "the records can't be added up"),
            Refusal::RecordsDontDecide => write!(f, "records alone don't decide it"),
            Refusal::StillOpen(team) => {
                write!(f, "{team} can finish level and has a game open")
            }
            Refusal::WrongValue => write!(f, "the finish at a leaf has another value"),
            Refusal::InsideCap(team) => write!(f, "{team} is still inside its cap"),
            Refusal::PairLeaf(leaf) => write!(f, "{leaf:?} doesn't hold there"),
            Refusal::SplitOnClaimed(game) => {
                write!(f, "it splits on game {game}, which it is about")
            }
            Refusal::NotAFinish => write!(f, "not a result for every game left"),
            Refusal::FinishProvesNothing => {
                write!(f, "the finish has the value it should rule out")
            }
            Refusal::FallsShort => write!(f, "the finish doesn't reach one fewer"),
        }
    }
}

/// What a walk asks at the steps that aren't its own.
pub(crate) trait Judge {
    /// Whether the team's own `game` may be set to `result` without a
    /// branch, with `allowed` as it stands at this step.
    fn own(&self, game: usize, result: Outcome, allowed: &[Allowed]) -> Result<(), Refusal>;
    /// Whether `leaf` holds with `allowed` as it stands there.
    fn leaf(&self, leaf: Leaf, allowed: &[Allowed]) -> Result<(), Refusal>;
}

/// Walks `node`, narrowing `allowed` step by step. It is `Ok` only when
/// every finish `allowed` lets through ends at a leaf the judge accepts:
/// each split has a branch for every result still allowed, and no other.
pub(crate) fn walk(
    node: &Node,
    allowed: &mut [Allowed],
    judge: &impl Judge,
    size: &mut Size,
) -> Result<(), Refusal> {
    size.nodes += 1;
    match node {
        Node::Own { game, result, then } => {
            let Some(&was) = allowed.get(*game) else {
                return Err(Refusal::NoSuchGame(*game));
            };
            judge.own(*game, *result, allowed)?;
            allowed[*game] = Allowed::only(*result);
            let rest = walk(then, allowed, judge, size);
            allowed[*game] = was;
            rest
        }
        Node::Split { game, branches } => {
            let Some(&was) = allowed.get(*game) else {
                return Err(Refusal::NoSuchGame(*game));
            };
            let has = [
                branches[0].is_some(),
                branches[1].is_some(),
                branches[2].is_some(),
            ];
            cover(*game, was, has)?;
            size.splits += 1;
            // `cover` accepted, so the branches are the results allowed.
            for (outcome, branch) in OUTCOMES.into_iter().zip(branches) {
                if let Some(branch) = branch {
                    allowed[*game] = Allowed::only(outcome);
                    let rest = walk(branch, allowed, judge, size);
                    allowed[*game] = was;
                    rest?;
                }
            }
            Ok(())
        }
        Node::Leaf(leaf) => {
            size.leaves += 1;
            judge.leaf(*leaf, allowed)
        }
    }
}

/// The rule of a split, on its own so that it can be proven (see
/// `verification.rs`): the game has more than one result left, and the
/// split has a branch (`has`, in the order of [`OUTCOMES`]) for each of
/// them and for no other.
pub(crate) fn cover(game: usize, was: Allowed, has: [bool; 3]) -> Result<(), Refusal> {
    if was.is_empty() || was.single().is_some() {
        return Err(Refusal::NothingToSplit(game));
    }
    let allows = [was.home, was.away, was.tie];
    let mut place = 0;
    while place < 3 {
        let outcome = OUTCOMES[place];
        if allows[place] && !has[place] {
            return Err(Refusal::MissingBranch { game, outcome });
        }
        if has[place] && !allows[place] {
            return Err(Refusal::ExtraBranch { game, outcome });
        }
        place += 1;
    }
    Ok(())
}

/// The half wins `outcome` gives `team` in `game`.
pub(crate) fn gain(game: &Left, team: Team, outcome: Outcome) -> u32 {
    let (home, away) = crate::field::points(outcome);
    if game.home == team { home } else { away }
}

/// The lemmas' conditions, for one claim.
pub(crate) struct Rules<'a> {
    pub field: &'a Field,
    pub claim: &'a Claim,
}

impl Rules<'_> {
    fn team(&self) -> Team {
        self.claim.team
    }

    fn goal(&self) -> Goal {
        self.claim.goal
    }

    fn cap(&self, team: Team) -> u32 {
        self.claim.given.caps[team.index()]
    }

    /// Lemma 1. For "every finish is In": no team that can still finish
    /// level with or ahead of ours at its worst is enough to keep it out.
    /// For "every finish is Out": the teams already past its best are. For
    /// "no finish has this seed": it is Out for the seed, or it is In for
    /// the next better one, or the seeds ahead of it can't add up to the
    /// seed ([`may_end_on`]).
    pub(crate) fn records(&self, bounds: &Bounds) -> bool {
        let ours = self.team().index();
        let wild_cards = self.field.wild_cards;
        let surely_in = |goal: Goal| {
            let mark = bounds.low[ours];
            let reach = |team: Team| bounds.high[team.index()].min(self.cap(team));
            !missed(self.team(), goal, wild_cards, |team| reach(team) >= mark)
        };
        let surely_out = |goal: Goal| {
            let mark = bounds.high[ours];
            missed(self.team(), goal, wild_cards, |team| {
                bounds.low[team.index()] > mark
            })
        };
        match self.claim.says {
            Says::In => surely_in(self.goal()),
            Says::Out => surely_out(self.goal()),
            Says::NotThisSeed => {
                let (worst, best) = (bounds.low[ours], bounds.high[ours]);
                let reach = |team: Team| bounds.high[team.index()].min(self.cap(team));
                surely_out(self.goal())
                    || Says::better(self.goal(), wild_cards).is_some_and(surely_in)
                    || !may_end_on(
                        self.team(),
                        self.goal().seed(wild_cards),
                        |team| bounds.low[team.index()] > best,
                        |team| reach(team) >= worst,
                    )
            }
        }
    }

    /// Lemma 2. Our team and every team that can finish level with it
    /// have all their games fixed, so through conference record the value
    /// is the same however the games still open go. One such finish is
    /// played through the standings code. Where a tie goes further than
    /// that, the claim has to hold at the best and at the worst seed it can
    /// leave our team ([`crate::rules::seed_range`]). With `strength`, a tie
    /// may go on to strength of victory or of schedule when the range of its
    /// margin, added up here again, gives it one outcome (Lemma 3).
    pub(crate) fn settled(
        &self,
        bounds: &Bounds,
        allowed: &[Allowed],
        strength: bool,
    ) -> Result<(), Refusal> {
        let fixed = |team: Team| bounds.low[team.index()] == bounds.high[team.index()];
        if !fixed(self.team()) {
            return Err(Refusal::StillOpen(self.team()));
        }
        let mark = bounds.low[self.team().index()];
        let between =
            |team: Team| bounds.low[team.index()] <= mark && bounds.high[team.index()] >= mark;
        // A team the claim's own condition keeps below our record is apart
        // in every finish the claim covers, so its games may stay open.
        let reach = |team: Team| bounds.high[team.index()].min(self.cap(team));
        let near = |team: Team| between(team) && reach(team) >= mark;
        let under = |team: Team| between(team) && reach(team) < mark;
        // Which seed a division winner gets is between all of them.
        let pool = match self.claim.says {
            Says::In | Says::Out => self.field.pool(self.team(), self.goal()),
            Says::NotThisSeed => self.field.pool(self.team(), Goal::Playoffs),
        };
        if let Some(open) = pool.into_iter().find(|&team| near(team) && !fixed(team)) {
            return Err(Refusal::StillOpen(open));
        }
        // The finish played has those teams below our record too.
        let Some(results) = kept_under(self.field, allowed, under, mark) else {
            let open = Team::all().find(|&team| under(team));
            return Err(Refusal::StillOpen(open.unwrap_or(self.team())));
        };
        let first = |index: usize| results[index];
        let standings = played(self.field, first);
        let wild_cards = self.field.wild_cards;
        let open = Open {
            field: self.field,
            allowed,
        };
        let open_tie = |tie: &Tiebreak| {
            if strength {
                !open.settled(&standings, tie)
            } else {
                unsettled(tie, false)
            }
        };
        let reached =
            |goal: Goal| reaches_unless(&standings, self.team(), goal, wild_cards, &open_tie);
        let holds = match self.claim.says {
            Says::In => reached(self.goal()) == Some(true),
            Says::Out => reached(self.goal()) == Some(false),
            Says::NotThisSeed => {
                reached(self.goal()) == Some(false)
                    || Says::better(self.goal(), wild_cards)
                        .is_some_and(|better| reached(better) == Some(true))
            }
        };
        if holds {
            Ok(())
        } else {
            Err(Refusal::WrongValue)
        }
    }
}

impl Judge for Rules<'_> {
    /// Lemma 5. The game is our team's, and no result still allowed is
    /// worse for it (for "every finish is In") or better (for "Out"). The
    /// lemma moves a finish to one with another result in this game, which
    /// has to stay inside the claim's caps: the opponent's when our result
    /// gets worse, our own when it gets better.
    fn own(&self, game: usize, result: Outcome, allowed: &[Allowed]) -> Result<(), Refusal> {
        let (Some(left), Some(&now)) = (self.field.left.get(game), allowed.get(game)) else {
            return Err(Refusal::NoSuchGame(game));
        };
        let team = self.team();
        if !left.has(team) || !now.allows(result) {
            return Err(Refusal::NotOwnResult(game));
        }
        let ours = gain(left, team, result);
        let others = OUTCOMES
            .into_iter()
            .filter(|&outcome| now.allows(outcome))
            .map(|outcome| gain(left, team, outcome));
        let (extreme, capped) = match self.claim.says {
            Says::In => (others.min(), left.opponent(team)),
            Says::Out => (others.max(), team),
            // Another win can take the team past the seed, so no result of
            // its own is the worst one: the claim has to fix its games.
            Says::NotThisSeed => return Err(Refusal::NotOwnResult(game)),
        };
        if extreme != Some(ours) {
            return Err(Refusal::NotOwnResult(game));
        }
        if now.single().is_none() && self.cap(capped) != u32::MAX {
            return Err(Refusal::OwnStepUnderCap(game));
        }
        Ok(())
    }

    fn leaf(&self, leaf: Leaf, allowed: &[Allowed]) -> Result<(), Refusal> {
        let Some(bounds) = Bounds::of(self.field, allowed) else {
            return Err(Refusal::Bounds);
        };
        match leaf {
            Leaf::Records if self.records(&bounds) => Ok(()),
            Leaf::Records => Err(Refusal::RecordsDontDecide),
            Leaf::Settled => self.settled(&bounds, allowed, false),
            Leaf::Margin => self.settled(&bounds, allowed, true),
            Leaf::Capped(team) if bounds.low[team.index()] > self.cap(team) => Ok(()),
            Leaf::Capped(team) => Err(Refusal::InsideCap(team)),
            Leaf::Untouched | Leaf::Shift | Leaf::OwnGame => Err(Refusal::PairLeaf(leaf)),
        }
    }
}

/// Whether `tree` proves `claim`: every finish that keeps the claim's
/// condition has its value.
pub fn claim(field: &Field, claim: &Claim, tree: &Node) -> Result<Size, Refusal> {
    if claim.given.allowed.len() != field.left.len() {
        return Err(Refusal::WrongGames);
    }
    let mut allowed = claim.given.allowed.clone();
    let mut size = Size::default();
    walk(tree, &mut allowed, &Rules { field, claim }, &mut size)?;
    Ok(size)
}

/// Whether `fact`'s trees prove everything it says about `team`'s `goal`.
pub fn fact(field: &Field, team: Team, goal: Goal, fact: &Fact) -> Result<Size, Refusal> {
    let claims = claims(field, team, goal, &fact.kind)
        .filter(|claims| !claims.is_empty())
        .ok_or(Refusal::NotAClaim)?;
    if claims.len() != fact.trees.len() {
        return Err(Refusal::WrongCount {
            claims: claims.len(),
            trees: fact.trees.len(),
        });
    }
    let mut size = Size::default();
    for (one, tree) in claims.iter().zip(&fact.trees) {
        size = size.plus(claim(field, one, tree)?);
    }
    Ok(size)
}

/// Whether `results` is a finish in which `team`'s `goal` does not have the
/// value `not`: the proof of a claim about some finish, such as "not
/// clinched" (a finish that isn't In).
pub fn finish(
    field: &Field,
    team: Team,
    goal: Goal,
    results: &[Outcome],
    not: Value,
) -> Result<(), Refusal> {
    match value(field, team, goal, results) {
        None => Err(Refusal::NotAFinish),
        Some(found) if found == not => Err(Refusal::FinishProvesNothing),
        Some(_) => Ok(()),
    }
}

/// Whether `results` is a finish in which `team` may end on exactly
/// `goal`'s seed: the goal is not Out and the next better one is not In.
pub fn seed_finish(
    field: &Field,
    team: Team,
    goal: Goal,
    results: &[Outcome],
) -> Result<(), Refusal> {
    finish(field, team, goal, results, Value::Out)?;
    match Says::better(goal, field.wild_cards) {
        Some(better) => finish(field, team, better, results, Value::In),
        None => Ok(()),
    }
}

/// Whether `results` shows that the number at `place` in `kind` can't be one
/// lower: a finish the claims with one fewer cover, which isn't In.
pub fn tight(
    field: &Field,
    team: Team,
    goal: Goal,
    kind: &Kind,
    place: usize,
    results: &[Outcome],
) -> Result<(), Refusal> {
    finish(field, team, goal, results, Value::In)?;
    let lower = one_lower(kind, place).ok_or(Refusal::NotAClaim)?;
    let claims = claims(field, team, goal, &lower).ok_or(Refusal::NotAClaim)?;
    if claims.iter().any(|claim| covers(field, claim, results)) {
        Ok(())
    } else {
        Err(Refusal::FallsShort)
    }
}

/// Whether `claim` says something of this finish: every result is one it
/// allows, and no team ends past its cap.
pub(crate) fn covers(field: &Field, claim: &Claim, results: &[Outcome]) -> bool {
    let given = &claim.given;
    let fixed: Vec<Allowed> = results.iter().copied().map(Allowed::only).collect();
    // `None` too when there isn't a result for every game.
    let Some(bounds) = Bounds::of(field, &fixed) else {
        return false;
    };
    let allowed = given.allowed.iter().zip(results);
    allowed.len() == field.left.len()
        && allowed
            .into_iter()
            .all(|(allowed, &result)| allowed.allows(result))
        && bounds
            .high
            .iter()
            .zip(&given.caps)
            .all(|(ends, cap)| ends <= cap)
}
