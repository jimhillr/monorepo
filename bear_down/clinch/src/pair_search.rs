//! The search for what one game can do to a goal: a proof that one result is
//! never worse than another, or a finish in which it is. Clever, and not
//! trusted: [`crate::pair`] checks both.
//!
//! Most games can go either way, so a finish that shows it is built first:
//! drawn at random for the whole league at once ([`crate::pair_sample`]), or, where only
//! strength is at stake, by balancing a margin on the game in question.
//! Only then are the other games split on, our own and then those of the
//! teams that can finish level with ours, until a lemma settles every
//! branch.

use bear_down_core::{Outcome, Standings, Team, Tiebreak};

use crate::certificate::{Leaf, Node};
use crate::field::{Allowed, Field, Goal};
use crate::margin::{Margin, Strength};
use crate::pair::{Near, PairClaim, Pairs, breaks, first, holds_at, rank};
use crate::rules::{OUTCOMES, played, reaches, unsettled, value};

/// How many positions one claim may look at before giving up, which is "ran
/// out of time".
pub const MOST_POSITIONS: u32 = 1_500;

/// The same for all the games no team near ours plays in, which share one
/// search.
pub const MOST_TOGETHER: u32 = 20_000;

/// How many games one claim may split on only for a strength margin.
const MOST_MARGIN_SPLITS: u32 = 60;

/// What the search found for some claims about one goal.
#[derive(Debug, Default)]
pub struct Found {
    /// The claims `tree` proves, for [`crate::pair::check`].
    pub hold: Vec<PairClaim>,
    pub tree: Option<Node>,
    /// The claims that a finish breaks, for [`crate::pair::breaks`].
    pub broken: Vec<(PairClaim, Vec<Outcome>)>,
    /// Those it ran out of time on.
    pub left: Vec<PairClaim>,
}

/// Looks for one tree that proves as many of `claims` as it can, all about
/// one team's goal, and for a finish that breaks each of the others.
pub fn prove(field: &Field, claims: &[PairClaim], most: u32) -> Found {
    let Some(&PairClaim {
        team, goal, game, ..
    }) = claims.first()
    else {
        return Found::default();
    };
    let pairs = Pairs::new(field, team, goal);
    if claims.iter().all(|&claim| pairs.own(claim)) {
        return Found {
            hold: claims.to_vec(),
            tree: Some(Node::Leaf(Leaf::OwnGame)),
            ..Found::default()
        };
    }
    let one_game = claims.iter().all(|claim| claim.game == game);
    let mut hunt = Hunt {
        pairs: &pairs,
        allowed: vec![Allowed::ANY; field.left.len()],
        alive: claims.to_vec(),
        broken: Vec::new(),
        lost: Vec::new(),
        left: most,
        margin_splits: if one_game { MOST_MARGIN_SPLITS } else { 0 },
        dice: Dice(SEED),
    };
    let tree = hunt.step();
    let Hunt {
        alive,
        broken,
        lost,
        ..
    } = hunt;
    match tree {
        Some(tree) => Found {
            hold: alive,
            tree: Some(tree),
            broken,
            left: lost,
        },
        None => Found {
            left: lost.into_iter().chain(alive).collect(),
            broken,
            ..Found::default()
        },
    }
}

/// Finishes drawn at one position, each then moved to where the game tips a
/// margin.
const TIPS: u32 = 24;

pub(crate) const SEED: u64 = 88_172_645_463_325_252;

/// A small xorshift, so that every run finds the same finishes.
pub(crate) struct Dice(pub(crate) u64);

impl Dice {
    pub(crate) fn roll(&mut self, sides: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 % sides
    }

    /// A tie now and then, else either side.
    pub(crate) fn result(&mut self) -> Outcome {
        match self.roll(24) {
            0 => Outcome::Tie,
            roll if roll % 2 == 0 => Outcome::HomeWin,
            _ => Outcome::AwayWin,
        }
    }
}

/// Finishes right at the edge of `goal`: from one that has it and one that
/// doesn't, results are swapped in a drawn order until the value turns, and
/// the walk goes on from there. First those whose edge is a tie that goes to
/// strength, where every other game can count, then a few of the rest.
pub fn edges(
    field: &Field,
    team: Team,
    goal: Goal,
    known: &[Vec<Outcome>],
    drawn: &[Vec<Outcome>],
) -> Vec<Vec<Outcome>> {
    let worth = |results: &[Outcome]| value(field, team, goal, results).map(rank);
    // Whether the goal hangs on a tie that goes to strength.
    let strength = |results: &[Outcome]| {
        let standings = played(field, |index| results[index]);
        reaches(&standings, team, goal, field.wild_cards, false).is_none()
    };
    let has: Vec<bool> = drawn.iter().map(|to| worth(to) == Some(2)).collect();
    let mut dice = Dice(SEED);
    let mut from: Vec<Vec<Outcome>> = known.to_vec();
    let (mut tied, mut others) = (Vec::new(), Vec::new());
    for walk in 0..WALKS {
        if from.is_empty() || drawn.is_empty() || tied.len() >= KEPT_EDGES {
            break;
        }
        let place = if walk % 2 == 0 {
            walk / 2 % known.len().max(1)
        } else {
            dice.roll(from.len() as u64) as usize
        };
        let start = from[place % from.len()].clone();
        let was = worth(&start) == Some(2);
        let first = dice.roll(drawn.len() as u64) as usize;
        let Some(to) = (0..drawn.len())
            .map(|step| (first + step) % drawn.len())
            .find(|&index| has[index] != was)
        else {
            continue;
        };
        let to = &drawn[to];
        let mut order: Vec<usize> = (0..start.len()).filter(|&i| start[i] != to[i]).collect();
        for last in (1..order.len()).rev() {
            order.swap(last, dice.roll(last as u64 + 1) as usize);
        }
        let after = |swapped: usize| {
            let mut results = start.clone();
            for &index in &order[..swapped] {
                results[index] = to[index];
            }
            results
        };
        // Halving keeps the start's side on the left, the other on the right.
        let (mut left, mut right) = (0, order.len());
        while right - left > 1 {
            let middle = usize::midpoint(left, right);
            if (worth(&after(middle)) == Some(2)) == was {
                left = middle;
            } else {
                right = middle;
            }
        }
        for edge in [after(left), after(right)] {
            if strength(&edge) {
                tied.push(edge.clone());
            } else if others.len() < KEPT_EDGES / 2 {
                others.push(edge.clone());
            }
            if from.len() < FROM {
                from.push(edge);
            } else {
                let place = dice.roll(FROM as u64) as usize;
                from[place] = edge;
            }
        }
    }
    tied.extend(others);
    tied
}

/// How many walks look for edges.
const WALKS: usize = 300;

/// How many places the next walk may start from.
const FROM: usize = 24;

/// How many edges are kept.
const KEPT_EDGES: usize = 24;

/// Builds a finish that breaks `claim` from drawn ones in which the team sits
/// right at the goal: the games of the teams level with it stay as they
/// were drawn, and the others are set so that the tie turns on the game.
pub fn build(field: &Field, claim: PairClaim, drawn: &[Vec<Outcome>]) -> Stop {
    let pairs = Pairs::new(field, claim.team, claim.goal);
    let mut dice = Dice(SEED);
    let free = |index: usize, level: &[Team]| {
        index == claim.game || !level.iter().any(|&team| field.left[index].has(team))
    };
    for results in drawn {
        let mut level = field.pool(claim.team, claim.goal);
        let standings = played(field, |index| results[index]);
        level.retain(|&other| {
            standings
                .record(other)
                .cmp_pct(standings.record(claim.team))
                == std::cmp::Ordering::Equal
        });
        level.push(claim.team);
        let mut allowed: Vec<Allowed> = (0..results.len())
            .map(|index| {
                if free(index, &level) {
                    Allowed::ANY
                } else {
                    Allowed::only(results[index])
                }
            })
            .collect();
        allowed[claim.game] = Allowed::ANY;
        let mut hunt = Hunt {
            pairs: &pairs,
            allowed,
            alive: Vec::new(),
            broken: Vec::new(),
            lost: Vec::new(),
            left: 0,
            margin_splits: 0,
            dice: Dice(dice.roll(u64::MAX) | 1),
        };
        if breaks(field, claim, results) {
            return Some(results.clone());
        }
        let margins = hunt.margins(claim);
        if let Some(found) = hunt.tipped(claim, &margins, TIPS / 3) {
            return Some(found);
        }
    }
    None
}

struct Hunt<'a> {
    pairs: &'a Pairs<'a>,
    /// The results each game may have. A claim's own game keeps all three.
    allowed: Vec<Allowed>,
    /// The claims that hold in every branch so far.
    alive: Vec<PairClaim>,
    broken: Vec<(PairClaim, Vec<Outcome>)>,
    lost: Vec<PairClaim>,
    left: u32,
    margin_splits: u32,
    dice: Dice,
}

/// A finish, when one was found.
pub type Stop = Option<Vec<Outcome>>;

impl Hunt<'_> {
    /// A proof of the claims still alive once it is done, or `None` when
    /// time or claims ran out.
    fn step(&mut self) -> Option<Node> {
        self.left = self.left.checked_sub(1)?;
        let pairs = self.pairs;
        let near = pairs.near(&self.allowed)?;
        let records = pairs.records(&near.bounds)
            || self.alive.iter().all(|&claim| {
                let game = &pairs.field.left[claim.game];
                near.teams.iter().any(|&team| game.has(team))
                    && pairs.one_side(claim, &self.allowed, false)
            });
        if records {
            return Some(Node::Leaf(Leaf::Records));
        }
        if self
            .alive
            .iter()
            .all(|claim| pairs.untouched(claim.game, &near, &self.allowed))
        {
            return Some(Node::Leaf(Leaf::Untouched));
        }
        if let Some(index) = self.next_near(&near) {
            return self.split(index);
        }
        if near.all_fixed(pairs.team) && pairs.settled(&near.bounds, &self.allowed) {
            return Some(Node::Leaf(Leaf::Margin));
        }
        let level = pairs.level(&self.allowed);
        for claim in std::mem::take(&mut self.alive) {
            if holds_at(pairs, claim, &self.allowed, level.as_ref()) {
                self.alive.push(claim);
                continue;
            }
            let margins = self.margins(claim);
            let finish = self
                .balanced(claim, &margins)
                .or_else(|| self.tipped(claim, &margins, TIPS));
            if let Some(finish) = finish {
                self.broken.push((claim, finish));
            } else if let Some(index) = self.widest(claim, &margins) {
                // Only with one game asked about: fix the game that moves
                // an open margin the most.
                self.margin_splits -= 1;
                self.alive = vec![claim];
                return self.split(index);
            } else {
                self.lost.push(claim);
            }
        }
        (!self.alive.is_empty()).then_some(Node::Leaf(Leaf::Shift))
    }

    /// The game that moves one of `margins` the most.
    fn widest(&self, claim: PairClaim, margins: &[[Margin; 2]]) -> Option<usize> {
        if self.margin_splits == 0 {
            return None;
        }
        let field = self.pairs.field;
        (0..self.allowed.len())
            .filter(|&index| index != claim.game && self.allowed[index].single().is_none())
            .map(|index| {
                let moves = margins.iter().flatten();
                let most = moves
                    .map(|margin| spread(field, margin, index))
                    .max()
                    .unwrap_or(0);
                (most, index)
            })
            .filter(|&(most, _)| most > 0)
            .max_by_key(|&(most, index)| (most, std::cmp::Reverse(index)))
            .map(|(_, index)| index)
    }

    /// A game to split on that a team near ours still has open: our own
    /// first, then those of the teams playing in a game asked about, then
    /// the best team's.
    fn next_near(&self, near: &Near) -> Option<usize> {
        let left = &self.pairs.field.left;
        let asked = |index: usize| self.alive.iter().any(|claim| claim.game == index);
        let open = |team: Team| {
            (0..self.allowed.len()).find(|&index| {
                self.allowed[index].single().is_none() && left[index].has(team) && !asked(index)
            })
        };
        let mut teams = near.teams.clone();
        teams.sort_by_key(|&team| {
            let playing = self.alive.iter().any(|claim| left[claim.game].has(team));
            (!playing, std::cmp::Reverse(near.bounds.high[team.index()]))
        });
        open(self.pairs.team).or_else(|| teams.into_iter().find_map(open))
    }

    fn split(&mut self, index: usize) -> Option<Node> {
        let was = self.allowed[index];
        let mut branches: [Option<Box<Node>>; 3] = [None, None, None];
        for (place, outcome) in OUTCOMES.into_iter().enumerate() {
            if was.allows(outcome) {
                self.allowed[index] = Allowed::only(outcome);
                let found = self.step();
                self.allowed[index] = was;
                branches[place] = Some(Box::new(found?));
            }
        }
        Some(Node::Split {
            game: index,
            branches,
        })
    }

    /// The strength margins, victory and schedule, both ways round, of every
    /// tie that is still open with either result.
    fn margins(&self, claim: PairClaim) -> Vec<[Margin; 2]> {
        let mut results = first(&self.allowed);
        let mut margins: Vec<[Margin; 2]> = Vec::new();
        for result in [claim.better, claim.worse] {
            results[claim.game] = result;
            let standings = played(self.pairs.field, |index| results[index]);
            for (one, other) in ties(&standings, claim.team, self.pairs.field.wild_cards) {
                for (ahead, behind) in [(one, other), (other, one)] {
                    let pair = [Strength::Victory, Strength::Schedule]
                        .map(|kind| Margin::new(&standings, ahead, behind, kind));
                    if !margins.contains(&pair) {
                        margins.push(pair);
                    }
                }
            }
        }
        margins
    }

    /// A finish that breaks the claim: the first one left, one at the end of
    /// a margin's range, or one that puts a margin just where the game
    /// tips it.
    fn balanced(&self, claim: PairClaim, margins: &[[Margin; 2]]) -> Stop {
        let field = self.pairs.field;
        let shows = |results: &[Outcome]| breaks(field, claim, results);
        let start = first(&self.allowed);
        if shows(&start) {
            return Some(start);
        }
        margins.iter().find_map(|[victory, schedule]| {
            let low = low_end(field, &self.allowed, victory);
            if shows(&low) {
                return Some(low);
            }
            let tips = |margin: &Margin| {
                let term = |result| margin.term(field, claim.game, result);
                term(claim.better).min(term(claim.worse))
            };
            let moves = |margin: &Margin| {
                let term = |result| margin.term(field, claim.game, result);
                term(claim.better) != term(claim.worse)
            };
            let mut results = low;
            // Strength of victory just at zero, whichever result takes it
            // there, and level where the game can't move it.
            let every = |_: usize| true;
            if let Some(found) = self.fill(
                claim.game,
                victory,
                -tips(victory),
                &mut results,
                &every,
                &shows,
            ) {
                return Some(found);
            }
            if moves(victory) {
                return None;
            }
            // Then strength of schedule, by games that leave it there.
            let still = |index: usize| spread(field, victory, index) == 0;
            for (index, result) in low_end(field, &self.allowed, schedule)
                .into_iter()
                .enumerate()
            {
                if still(index) {
                    results[index] = result;
                }
            }
            self.fill(
                claim.game,
                schedule,
                -tips(schedule),
                &mut results,
                &still,
                &shows,
            )
        })
    }

    /// Draws the open games `tries` times and moves each draw to where the
    /// game tips one of the `margins`.
    fn tipped(&mut self, claim: PairClaim, margins: &[[Margin; 2]], tries: u32) -> Stop {
        let field = self.pairs.field;
        let open: Vec<usize> = (0..self.allowed.len())
            .filter(|&index| index != claim.game && self.allowed[index].single().is_none())
            .collect();
        let start = first(&self.allowed);
        let shift = |margin: &Margin| {
            let term = |result| margin.term(field, claim.game, result);
            (term(claim.better), term(claim.worse))
        };
        // Each margin the game moves, with strength of victory to be brought
        // level first when only strength of schedule is moved.
        let asked: Vec<(Option<&Margin>, &Margin)> = margins
            .iter()
            .filter_map(|[victory, schedule]| {
                let moves = |margin: &Margin| {
                    let (better, worse) = shift(margin);
                    better != worse
                };
                if moves(victory) {
                    Some((None, victory))
                } else {
                    moves(schedule).then_some((Some(victory), schedule))
                }
            })
            .collect();
        if open.is_empty() || asked.is_empty() {
            return None;
        }
        for turn in 0..tries as usize {
            let mut results = start.clone();
            for &index in &open {
                results[index] = self.dice.result();
            }
            let from = self.dice.roll(open.len() as u64) as usize;
            let order: Vec<usize> = open[from..].iter().chain(&open[..from]).copied().collect();
            let (level, margin) = asked[turn % asked.len()];
            // Between the two results: zero is passed or just met.
            let (better, worse) = shift(margin);
            let aim = -(better + worse) / 2;
            if let Some(level) = level {
                bring(
                    field,
                    claim.game,
                    level,
                    -shift(level).0,
                    &order,
                    &mut results,
                );
                let still: Vec<usize> = order
                    .into_iter()
                    .filter(|&index| spread(field, level, index) == 0)
                    .collect();
                bring(field, claim.game, margin, aim, &still, &mut results);
            } else {
                bring(field, claim.game, margin, aim, &order, &mut results);
            }
            if breaks(field, claim, &results) {
                return Some(results);
            }
        }
        None
    }

    /// Raises `margin` from where `results` has it to at most `most`, not
    /// counting the claim's game, the biggest steps first and only by games
    /// `free` allows. Hands back the first finish on the way that `shows`.
    fn fill(
        &self,
        game: usize,
        margin: &Margin,
        most: i64,
        results: &mut [Outcome],
        free: &dyn Fn(usize) -> bool,
        shows: &dyn Fn(&[Outcome]) -> bool,
    ) -> Stop {
        let field = self.pairs.field;
        let others = || (0..results.len()).filter(move |&index| index != game);
        let mut sum = total(field, margin)
            + others()
                .map(|index| margin.term(field, index, results[index]))
                .sum::<i64>();
        let mut steps: Vec<(i64, usize, Outcome)> = others()
            .filter(|&index| free(index))
            .flat_map(|index| {
                let from = margin.term(field, index, results[index]);
                OUTCOMES
                    .into_iter()
                    .filter(move |&outcome| self.allowed[index].allows(outcome))
                    .map(move |outcome| (margin.term(field, index, outcome) - from, index, outcome))
            })
            .filter(|&(step, ..)| step > 0)
            .collect();
        steps.sort_by_key(|&(step, index, _)| (std::cmp::Reverse(step), index));
        let mut moved = vec![false; results.len()];
        for (step, index, outcome) in steps {
            if moved[index] || sum + step > most {
                continue;
            }
            sum += step;
            moved[index] = true;
            results[index] = outcome;
            if most - sum <= step && shows(results) {
                return Some(results.to_vec());
            }
        }
        None
    }
}

/// Moves `margin` as near to `aim` as one pass over `order` gets it, not
/// counting `game`.
fn bring(
    field: &Field,
    game: usize,
    margin: &Margin,
    aim: i64,
    order: &[usize],
    results: &mut [Outcome],
) {
    let mut sum = total(field, margin)
        + (0..results.len())
            .filter(|&index| index != game)
            .map(|index| margin.term(field, index, results[index]))
            .sum::<i64>();
    for &index in order {
        for outcome in OUTCOMES {
            let step =
                margin.term(field, index, outcome) - margin.term(field, index, results[index]);
            if (sum + step - aim).abs() < (sum - aim).abs() {
                sum += step;
                results[index] = outcome;
            }
        }
    }
}

/// How far apart a home and an away win of the game at `index` move `margin`.
fn spread(field: &Field, margin: &Margin, index: usize) -> i64 {
    let game = &field.left[index];
    let weight = |team: Team| margin.weights[team.index()];
    2 * (weight(game.home) - weight(game.away)).abs()
}

/// A margin over the results so far.
fn total(field: &Field, margin: &Margin) -> i64 {
    let teams = margin.weights.iter().zip(field.points);
    teams
        .map(|(weight, points)| weight * i64::from(points))
        .sum()
}

/// The finish at the low end of `margin`.
fn low_end(field: &Field, allowed: &[Allowed], margin: &Margin) -> Vec<Outcome> {
    (0..allowed.len())
        .map(|index| {
            OUTCOMES
                .into_iter()
                .filter(|&outcome| allowed[index].allows(outcome))
                .min_by_key(|&outcome| margin.term(field, index, outcome))
                .unwrap_or(Outcome::Tie)
        })
        .collect()
}

/// The pairs of teams on `team`'s record whose tie goes to strength.
fn ties(standings: &Standings, team: Team, wild_cards: usize) -> Vec<(Team, Team)> {
    let level = |other: Team| {
        standings.record(other).cmp_pct(standings.record(team)) == std::cmp::Ordering::Equal
    };
    let mut pairs = Vec::new();
    standings.seeds_traced(
        team.conference(),
        wild_cards,
        &mut |_| 0,
        &mut |tie: Tiebreak| {
            if unsettled(&tie, false) && tie.group.iter().any(|&other| level(other)) {
                let first = tie.kept.first().copied();
                let others = tie.group.iter().copied();
                pairs.extend(
                    first
                        .into_iter()
                        .flat_map(|first| others.clone().map(move |other| (first, other)))
                        .filter(|(first, other)| first != other),
                );
            }
        },
    );
    pairs
}
