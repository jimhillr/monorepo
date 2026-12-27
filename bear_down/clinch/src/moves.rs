//! What each result of a game does to what a team can clinch, and the side
//! that makes (decision 0025, points 2 and 4). Every game left this week is
//! played out as a home win, an away win and a tie, and the goals' ledgers
//! are worked out again, proofs and all, with that result final. The result
//! with the closer ledger is the goal's side. No ratings, no odds.
//!
//! A game that moves no ledger can still move strength of victory
//! ([`crate::strength`]). That side is kept apart, and never outvotes a
//! ledger's.
//!
//! [`crate::stake`] then says what is proven of each side: that it never
//! hurts, that it depends on other games, or that the game can't matter. A
//! proven side goes before a counted one, and a game that can't matter has
//! none.

use std::cmp::Ordering;

use bear_down_core::{Outcome, Team};

use crate::field::{Field, Goal, Left};
use crate::ledger::{Reading, counted, in_reach, safe};
use crate::numbers::{Needs, State};
use crate::stake::{Stake, Stakes};
use crate::strength::{better_result, comes_down_to_it};
use crate::verify::{needs, state};

/// The most games a team may have left for every result to be played out.
/// With one more the 32 teams together take minutes instead of seconds (a
/// week 15), so there a side comes from the numbers as they stand: one of
/// the two teams has one, and its loss takes one off.
pub const PLAYED_OUT_FROM: u32 = 3;

/// The ledgers of every goal asked about, in their order, after one result.
type Ledgers = Vec<Needs>;

/// How a goal takes its side.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum By {
    /// Its ledger moves.
    Ledger,
    /// Only the strength of victory against this rival does.
    Strength(Team),
    /// Neither, but a finish shows that it can matter and a proof that the
    /// side never hurts.
    Finishes,
}

/// What is proven of a side (decision 0026, point 1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Proof {
    /// It is never the worse one, and in some finish it is the better one.
    NeverHurts,
    /// In some finish it is the better one, in another the worse one.
    Depends,
    /// The game can change the goal; which way round ran out of time.
    CanMatter,
}

/// The side one goal takes in a game.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Side {
    pub goal: Goal,
    /// The team whose win helps.
    pub root_for: Team,
    pub by: By,
    /// Whether a tie does as much as that win.
    pub or_tie: bool,
    /// Whether that win clinches the goal.
    pub clinches: bool,
    /// Whether the other team's win puts the goal out of reach.
    pub or_out: bool,
    /// What is proven of it, or `None` when time ran out.
    pub proof: Option<Proof>,
}

/// How a game's one pick was made (decision 0025, point 5).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DecidedBy {
    /// Every goal it moves agrees.
    Rules,
    /// More goals are on this side.
    MostScenarios,
    /// One each way: the higher goal is in reach and the nearer one stays
    /// safe.
    Reward,
    /// One each way: the nearer goal.
    Safety,
    /// It moves no goal's ledger, only strength of victory.
    Strength,
    /// It moves no goal's ledger, and never hurts by proof.
    Proven,
}

/// A game this week that has a side.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Move {
    /// The game's place in [`Field::left`].
    pub game: usize,
    pub root_for: Team,
    pub decided_by: DecidedBy,
    /// Every goal's side, from the nearest goal to the highest.
    pub sides: Vec<Side>,
    /// The goals' ledgers after a home win, an away win and a tie; empty
    /// when the game moves none or wasn't played out.
    pub after: [Ledgers; 3],
}

/// What this week's games can do for one team.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Slate {
    /// The games with a side, in schedule order.
    pub moves: Vec<Move>,
    /// The games, by their place in [`Field::left`], proven unable to change
    /// the seed the team ends on, in any finish. Points aside: a tie that
    /// goes past strength of schedule reads every score.
    pub cannot_matter: Vec<usize>,
    /// The games without a side that are proven to matter in some finish.
    pub can_matter: Vec<usize>,
}

/// This week's games with a side for `team`, in schedule order. `open` is
/// what it needs for each goal still open, from the nearest to the highest.
pub fn moves(field: &Field, team: Team, open: &[Needs]) -> Vec<Move> {
    slate(field, team, open).moves
}

/// [`moves`], with the games that can't matter and those that can but have
/// no side.
pub fn slate(field: &Field, team: Team, open: &[Needs]) -> Slate {
    let readings: Vec<Reading> = open
        .iter()
        .map(|needs| Reading::of(field, team, needs))
        .collect();
    let races: Vec<Vec<Team>> = open
        .iter()
        .zip(&readings)
        .map(|(needs, reading)| strength_rivals(field, team, needs, *reading))
        .collect();
    let close = field.games_left(team) <= PLAYED_OUT_FROM;
    // Asked for the same weeks as the ledgers: earlier, time mostly runs out.
    let stakes: Vec<Vec<(usize, Stake)>> = open
        .iter()
        .filter(|_| close)
        .map(|needs| Stakes::new(field, team, needs.goal).all())
        .collect();
    let stake = |place: usize, game: usize| {
        let list = stakes.get(place)?;
        list.iter()
            .find(|&&(index, _)| index == game)
            .map(|&(_, stake)| stake)
    };
    let mut slate = Slate::default();
    for (index, game) in field.left.iter().enumerate() {
        if Some(game.week) != field.week {
            continue;
        }
        let moves = |needs: &Needs| touches(field, team, needs.goal, game);
        let mut after = if close && open.iter().any(moves) {
            ledgers(field, team, open, index)
        } else {
            Default::default()
        };
        let mut sides: Vec<Side> = Vec::new();
        for (place, needs) in open.iter().enumerate() {
            let reading = readings[place];
            let ledger = by_ledger(team, game, needs, &after, place, reading);
            let strength = by_strength(field, team, game, needs, &races[place], reading);
            let found = [ledger, strength].into_iter().flatten().collect();
            sides.extend(proven(needs.goal, game, found, stake(place, index)));
        }
        if !sides.iter().any(|side| side.by == By::Ledger) {
            // Strength of victory makes a pick only where nothing else
            // about the race is at stake, unless it is proven.
            sides.retain(|side| {
                side.proof == Some(Proof::NeverHurts) || !touches(field, team, side.goal, game)
            });
            after = Default::default();
        }
        if let Some((root_for, decided_by)) = combined(game, open, &sides, &after) {
            slate.moves.push(Move {
                game: index,
                root_for,
                decided_by,
                sides,
                after,
            });
        } else if (0..open.len()).any(|place| stake(place, index).is_some_and(Stake::matters)) {
            slate.can_matter.push(index);
        } else if !stakes.is_empty()
            && (0..open.len()).all(|place| stake(place, index) == Some(Stake::Never))
        {
            slate.cannot_matter.push(index);
        }
    }
    let asked: Vec<Goal> = open.iter().map(|needs| needs.goal).collect();
    other_goals(field, team, &asked, &mut slate.cannot_matter);
    slate
}

/// Leaves in `games` only those that can't matter for any goal, given that
/// they don't for the ones `asked` about already.
fn other_goals(field: &Field, team: Team, asked: &[Goal], games: &mut Vec<usize>) {
    for goal in field.goals() {
        if games.is_empty() {
            return;
        }
        // One value in every finish is the same after every result.
        if asked.contains(&goal) || state(field, team, goal) != State::Open {
            continue;
        }
        let stakes = Stakes::new(field, team, goal).of(games);
        games.retain(|game| stakes.contains(&(*game, Stake::Never)));
    }
}

/// One goal's sides in a game, once what is proven of the game is read:
/// none when it can't matter, and the proven one whatever was counted.
fn proven(goal: Goal, game: &Left, mut sides: Vec<Side>, stake: Option<Stake>) -> Vec<Side> {
    let proof = match stake {
        None | Some(Stake::Unknown) => return sides,
        Some(Stake::Never) => return Vec::new(),
        Some(Stake::Depends) => Proof::Depends,
        Some(Stake::AtLeast(_) | Stake::OnlyATie) => Proof::CanMatter,
        Some(Stake::Helps(_)) => Proof::NeverHurts,
    };
    if let Some(Stake::Helps(helps)) = stake {
        sides.retain(|side| side.root_for == helps);
        if sides.is_empty() && game.has(helps) {
            sides.push(Side {
                goal,
                root_for: helps,
                by: By::Finishes,
                or_tie: false,
                clinches: false,
                or_out: false,
                proof: None,
            });
        }
    }
    for side in &mut sides {
        side.proof = Some(proof);
    }
    sides
}

/// Whether a result of `game` can move `goal`'s ledger: it has the team, or
/// a team racing it that can still finish level with what it has now. Other
/// games touch strength of victory and of schedule only, which a ledger
/// counts as unsettled.
fn touches(field: &Field, team: Team, goal: Goal, game: &Left) -> bool {
    game.has(team)
        || field
            .pool(team, goal)
            .into_iter()
            .any(|rival| game.has(rival) && field.most(rival) >= field.points[team.index()])
}

fn ledgers(field: &Field, team: Team, open: &[Needs], game: usize) -> [Ledgers; 3] {
    [Outcome::HomeWin, Outcome::AwayWin, Outcome::Tie].map(|outcome| {
        let after = field.after(game, outcome);
        open.iter()
            .map(|before| {
                if touches(field, team, before.goal, &field.left[game]) {
                    needs(&after, team, before.goal)
                } else {
                    before.clone()
                }
            })
            .collect()
    })
}

/// The side the goal at `place` takes from the ledgers `after` each result.
fn by_ledger(
    team: Team,
    game: &Left,
    before: &Needs,
    after: &[Ledgers; 3],
    place: usize,
    reading: Reading,
) -> Option<Side> {
    if after[0].is_empty() {
        // Not played out: the numbers as they stand.
        let loser = counted(before, [game.home, game.away])
            .filter(|&loser| !game.has(team) && reading.on_the_way(before, loser))?;
        return Some(Side {
            goal: before.goal,
            root_for: game.opponent(loser),
            by: By::Ledger,
            or_tie: false,
            clinches: false,
            or_out: false,
            proof: None,
        });
    }
    let [home, away, tie] = [0, 1, 2].map(|result: usize| after[result].get(place));
    let (home, away, tie) = (home?, away?, tie?);
    let playing = [game.home, game.away];
    let order = match reading.compare(home, away, playing) {
        // A team's own win never hurts it (Lemma 5), so a longer number
        // after one only says the search found a worse way there.
        order if order != Ordering::Equal && game.home == team => Ordering::Less,
        order if order != Ordering::Equal && game.away == team => Ordering::Greater,
        Ordering::Equal if !game.has(team) => match counted(before, playing) {
            Some(loser) if loser == game.away => Ordering::Less,
            Some(_) => Ordering::Greater,
            None => Ordering::Equal,
        },
        order => order,
    };
    let (root_for, best, worst) = match order {
        Ordering::Less => (game.home, home, away),
        Ordering::Greater => (game.away, away, home),
        Ordering::Equal => return None,
    };
    // A changed state or number of own wins is a proven step. Rivals'
    // numbers alone are one only for a rival still in the way.
    let settled = best.state != worst.state || best.wins != worst.wins;
    if !settled && !game.has(team) && !reading.on_the_way(before, game.opponent(root_for)) {
        return None;
    }
    Some(Side {
        goal: best.goal,
        root_for,
        by: By::Ledger,
        // Only where the result itself moved the ledger.
        or_tie: reading.compare(best, worst, playing) == Ordering::Less
            && reading.compare(tie, best, playing) != Ordering::Greater,
        clinches: best.state == State::Clinched,
        or_out: worst.state == State::Out,
        proof: None,
    })
}

/// The side strength of victory takes for a goal, when it is the same
/// against every rival in `race`.
fn by_strength(
    field: &Field,
    team: Team,
    game: &Left,
    needs: &Needs,
    race: &[Team],
    reading: Reading,
) -> Option<Side> {
    let results: Vec<Option<Team>> = race
        .iter()
        .map(|&rival| better_result(field, team, rival, game, reading.win_out))
        .collect();
    let (&rival, root_for) = (race.first()?, (*results.first()?)?);
    results
        .iter()
        .all(|&result| result == Some(root_for))
        .then_some(Side {
            goal: needs.goal,
            root_for,
            by: By::Strength(rival),
            or_tie: false,
            clinches: false,
            or_out: false,
            proof: None,
        })
}

/// The rivals a strength of victory tiebreaker for a goal can be against,
/// each shown by a finish that comes down to it.
fn strength_rivals(field: &Field, team: Team, needs: &Needs, reading: Reading) -> Vec<Team> {
    let list = if reading.win_out {
        &needs.help
    } else {
        &needs.rivals
    };
    list.iter()
        .map(|&(rival, _)| rival)
        .filter(|&rival| comes_down_to_it(field, team, needs.goal, rival).is_some())
        .collect()
}

/// The one pick (Jim, 2026-12-26): the side every goal agrees on, then the
/// side with more goals, then the higher goal when it is in reach and the
/// nearer one stays safe, else the nearer goal.
fn combined(
    game: &Left,
    open: &[Needs],
    sides: &[Side],
    after: &[Ledgers; 3],
) -> Option<(Team, DecidedBy)> {
    let by_ledger: Vec<&Side> = sides.iter().filter(|side| side.by == By::Ledger).collect();
    let Some(nearest) = by_ledger.first() else {
        // The nearest goal's, since nothing says how much each one helps.
        let first = sides.first()?;
        let by = match first.by {
            By::Finishes => DecidedBy::Proven,
            By::Ledger | By::Strength(_) => DecidedBy::Strength,
        };
        return Some((first.root_for, by));
    };
    let with = by_ledger
        .iter()
        .filter(|side| side.root_for == nearest.root_for)
        .count();
    let against = by_ledger.len() - with;
    let other = game.opponent(nearest.root_for);
    Some(match with.cmp(&against) {
        _ if against == 0 => (nearest.root_for, DecidedBy::Rules),
        Ordering::Greater => (nearest.root_for, DecidedBy::MostScenarios),
        Ordering::Less => (other, DecidedBy::MostScenarios),
        Ordering::Equal => {
            let result = usize::from(other == game.away);
            let ledger =
                |goal: Goal, list: &[Needs]| list.iter().find(|needs| needs.goal == goal).cloned();
            let stays = ledger(nearest.goal, &after[result]).is_some_and(|n| safe(&n));
            let higher = by_ledger.iter().rfind(|side| side.root_for == other);
            let near = higher
                .and_then(|side| ledger(side.goal, open))
                .is_some_and(|needs| in_reach(&needs));
            if stays && near {
                (other, DecidedBy::Reward)
            } else {
                (nearest.root_for, DecidedBy::Safety)
            }
        }
    })
}
