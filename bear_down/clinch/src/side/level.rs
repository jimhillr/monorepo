//! Below a position where every team that can finish level with ours has all
//! its games fixed, only strength of victory and strength of schedule are
//! still open, and each is a sum with one term for each game left (Lemma 3
//! of decision 0026). Two ways through the games left that agree on every
//! margin agree on everything that still counts, so they are added up once.
//!
//! There is no choice in here: the games and their order follow from the
//! position, so a proof only says "add it up from here".

use std::cmp::Ordering;

use bear_down_core::{Outcome, Record, Standings, Step, Team, Tiebreak};
use rustc_hash::FxHashMap;

use crate::margin::{Margin, Strength};
use crate::rules::{seed_range, unsettled};
use crate::side::odds::Odds;
use crate::side::position::{Position, RESULTS, Race};
use crate::side::spread::{Spread, other};
use crate::side::sum::{Chance, SURE, most};
use crate::side::total::{Case, Seeds, Total};

/// How many different sets of margins one position may come to. More than
/// that is refused. The search stops far earlier unless it is given that much
/// work.
pub(crate) const MOST_SETS: usize = 5_000_000;

/// Where a margin is put once it can't come back to zero: how far it is no
/// longer counts. Far more than the games left can move one.
const FAR: i64 = 1 << 40;

/// Our team's race after one result of the game, down to its ties.
enum End {
    /// Records and the steps before strength give one seed.
    Settled(Seeds),
    /// The margins between each of these pairs, by strength of victory and of
    /// schedule in turn, are what is left.
    Tied(Vec<(Team, Team)>, Vec<Margin>),
}

/// What the steps before strength leave of `position`, with every tie that
/// goes on to strength of victory open: it may go to any team still in it.
/// `None` when a team near ours still has a game open.
pub(crate) fn rows(position: &Position<'_>, odds: &Odds) -> Option<Total> {
    let races = RESULTS.map(|outcome| position.race(outcome));
    for race in races {
        if race.seeds.0 != race.seeds.1 && !position.is_level(race) {
            return None;
        }
    }
    let [home, away] = [0, 1].map(|side| open_seeds(position, races[side], RESULTS[side]));
    Some(Total::of(&odds.worth, home, away))
}

/// The seeds our team can end on after `outcome`, strength left open.
fn open_seeds(position: &Position<'_>, race: Race, outcome: Outcome) -> Seeds {
    if race.seeds.0 == race.seeds.1 {
        return race.seeds;
    }
    let standings = standings(position, outcome);
    let wild_cards = position.field.wild_cards;
    seed_range(&standings, position.team, wild_cards, &|tie| {
        unsettled(tie, false)
    })
}

/// The total over every finish of `position` and how many sets of margins it
/// took, or `None` when a team near ours still has a game open or it would
/// take more than `most`. Without `schedule`, strength of schedule isn't
/// added up: a tie level on strength of victory stays open, which is less
/// work and never says more.
pub(crate) fn total(
    position: &mut Position<'_>,
    odds: &Odds,
    most: usize,
    schedule: bool,
) -> Option<(Total, usize)> {
    let races = RESULTS.map(|outcome| position.race(outcome));
    for race in races {
        if race.seeds.0 != race.seeds.1 && !position.is_level(race) {
            return None;
        }
    }
    let ends = [0, 1].map(|side| end(position, races[side], RESULTS[side]));
    if let [End::Settled(home), End::Settled(away)] = ends {
        return Some((Total::of(&odds.worth, home, away), 1));
    }
    // The same teams are level, and ahead, after both results, and none of
    // them plays in the game. So as long as the margins read the same too,
    // ties end the same way, those that come down to points included
    // (axiom 5).
    let game = &position.field.left[position.game];
    let alike = (races[0].ahead, races[0].near) == (races[1].ahead, races[1].near)
        && !position
            .list(races[0].near)
            .chain([position.team])
            .any(|team| game.has(team));
    Sums::new(position, odds, ends, alike, schedule).total(most)
}

/// Theorem 5 of [the proof](../../../docs/user/how-we-pick-proof.md): the
/// total of a position where the game can only turn a tie on strength
/// around, without adding up every set of margins. The same teams are level
/// with ours after both results and none of them plays in the game, so the
/// seed differs only in a finish where some margin between two of them
/// doesn't end on the same side of zero after both. The chance of that is
/// at most the sum, over the pairs, of the chance that the other games leave
/// the margin in the stretch the game can carry across zero, and each of
/// those is exact: one sum over the games left. In such a finish the tie is
/// left open, as in [`rows`].
///
/// With it comes how much work it took. `None` where the theorem doesn't
/// apply: a team near ours still has a game open, or the game changes which
/// teams are level.
pub(crate) fn turned(position: &Position<'_>, odds: &Odds) -> Option<(Total, usize)> {
    let races = RESULTS.map(|outcome| position.race(outcome));
    for race in races {
        if race.seeds.0 != race.seeds.1 && !position.is_level(race) {
            return None;
        }
    }
    let game = &position.field.left[position.game];
    let alike = (races[0].ahead, races[0].near) == (races[1].ahead, races[1].near)
        && !position
            .list(races[0].near)
            .chain([position.team])
            .any(|team| game.has(team));
    if !alike {
        return None;
    }
    let ends = [0, 1].map(|side| end(position, races[side], RESULTS[side]));
    let margins = match ends {
        [End::Settled(home), End::Settled(away)] => {
            return Some((Total::of(&odds.worth, home, away), 1));
        }
        // The margins read the tied teams' own games, which the game isn't
        // one of: they are the same after both results.
        [End::Tied(pairs, margins), End::Tied(others, same)]
            if pairs == others && margins == same =>
        {
            margins
        }
        _ => return None,
    };
    let open = rows(position, odds)?;
    let (mut chance, mut steps) = (0, 0);
    for pair in margins.as_chunks::<2>().0 {
        // Not on the same side of zero after both results: the other games
        // leave the margin where one result takes it to zero or across.
        let mut turns = |margin: &Margin| {
            let (spread, [home, away]) = spread(position, odds, margin);
            steps += spread.steps;
            (
                spread.within(-home.max(away), -home.min(away)),
                home == away,
            )
        };
        let (mut turned, unmoved) = turns(&pair[0]);
        // A game that moves no strength of victory turns the tie only when
        // that ends level and strength of schedule lands in its own stretch.
        if unmoved && turned > 0 {
            turned = turned.min(turns(&pair[1]).0);
        }
        chance = (chance + turned).min(SURE);
    }
    let work = steps / STEPS_A_SET + 1;
    if chance == 0 {
        return Some((Total::same(&odds.worth), work));
    }
    // In a finish that turns no tie the seed is the same; in one that does,
    // it is no worse than with every tie open.
    let limited = |case: &Case| Case {
        least: case
            .least
            .map(|least| least.max(-most(-least.min(0), chance))),
        ..*case
    };
    let total = Total {
        home: limited(&open.home),
        away: limited(&open.away),
    };
    Some((total, work))
}

/// The spread of `margin` over the games without a result at `position`,
/// the game it is about left out, and what a home and an away win of that
/// game add.
fn spread(position: &Position<'_>, odds: &Odds, margin: &Margin) -> (Spread, [i64; 2]) {
    let field = position.field;
    let mut low = 0;
    for (weight, &points) in margin.weights.iter().zip(&field.points) {
        low += weight * i64::from(points);
    }
    // Each game without a result adds its smaller term, and with some
    // chance the difference on top.
    let mut more: Vec<(i64, Chance)> = Vec::new();
    for index in 0..field.left.len() {
        if index == position.game {
            continue;
        }
        if let Some(result) = position.results[index] {
            low += margin.term(field, index, result);
            continue;
        }
        let [home, away] = RESULTS.map(|outcome| margin.term(field, index, outcome));
        low += home.min(away);
        match home.cmp(&away) {
            Ordering::Greater => more.push((home - away, odds.home[index])),
            Ordering::Less => more.push((away - home, other(odds.home[index]))),
            Ordering::Equal => {}
        }
    }
    let moved = RESULTS.map(|outcome| margin.term(field, position.game, outcome));
    (Spread::of(low, &more), moved)
}

/// How many steps of a [`Spread`] count as much work as one set of margins.
const STEPS_A_SET: usize = 256;

/// The standings when the game ends `outcome` and those without a result
/// yet are home wins.
fn standings(position: &Position<'_>, outcome: Outcome) -> Standings {
    let mut standings = position.field.standings.clone();
    for (index, game) in position.field.left.iter().enumerate() {
        let result = if index == position.game {
            outcome
        } else {
            position.results[index].unwrap_or(Outcome::HomeWin)
        };
        standings.add_result(game.home, game.away, result);
    }
    standings
}

fn end(position: &Position<'_>, race: Race, outcome: Outcome) -> End {
    if race.seeds.0 == race.seeds.1 {
        return End::Settled(race.seeds);
    }
    let standings = standings(position, outcome);
    let wild_cards = position.field.wild_cards;
    let seeds = seed_range(&standings, position.team, wild_cards, &|tie| {
        unsettled(tie, false)
    });
    if seeds.0 == seeds.1 {
        return End::Settled(seeds);
    }
    let tied: Vec<Team> = position.list(race.near).chain([position.team]).collect();
    let pairs: Vec<(Team, Team)> = (0..tied.len())
        .flat_map(|place| {
            let one = tied[place];
            tied[place + 1..].iter().map(move |&other| (one, other))
        })
        .filter(|&(one, other)| can_compare(&standings, one, other))
        .collect();
    let margins = pairs.iter().flat_map(|&(one, other)| {
        [Strength::Victory, Strength::Schedule]
            .map(|kind| Margin::new(&standings, one, other, kind))
    });
    let margins = margins.collect();
    End::Tied(pairs, margins)
}

/// Whether a tie between these two, alone or with others, can come to
/// strength of victory. Every tie goes past conference record first, and one
/// inside a division past division record, and a step that finds teams apart
/// drops one of them.
fn can_compare(standings: &Standings, one: Team, other: Team) -> bool {
    let equal = |record: fn(&Standings, Team) -> Record| {
        record(standings, one).cmp_pct(record(standings, other)) == Ordering::Equal
    };
    equal(Standings::conference_record)
        && (one.division() != other.division() || equal(Standings::division_record))
}

/// Which side of zero a margin ends on, `None` while it can be more than one.
type Side = Option<i64>;

/// Whether the known `sides` of the margins between `pairs` give `tie`, read
/// in one finish that has them, the same outcome in every finish that does.
/// As [`crate::margin::Open::settled`], from sides in place of ranges: the
/// steps before strength read only the teams' own games, which are fixed.
fn is_settled(tie: &Tiebreak, pairs: &[(Team, Team)], sides: &[Side]) -> bool {
    let kind = match tie.step {
        None => return false,
        Some(Step::StrengthOfVictory) => 0,
        Some(Step::StrengthOfSchedule) => 1,
        Some(_) => return true,
    };
    // Whether `one` ends `ahead` of `other` (1, 0 for level) at that step.
    let ends = |one: Team, other: Team, ahead: i64| {
        let find = |pair: (Team, Team)| pairs.iter().position(|&known| known == pair);
        let (place, ahead) = match (find((one, other)), find((other, one))) {
            (Some(place), _) => (place, ahead),
            (_, Some(place)) => (place, -ahead),
            _ => return false,
        };
        let level_before = kind == 0 || sides[2 * place] == Some(0);
        level_before && sides[2 * place + kind] == Some(ahead)
    };
    let Some((&first, rest)) = tie.kept.split_first() else {
        return false;
    };
    let dropped = tie.group.iter().filter(|team| !tie.kept.contains(team));
    rest.iter().all(|&other| ends(first, other, 0))
        && dropped.copied().all(|other| ends(first, other, 1))
}

/// The sum over the games that still move a margin.
struct Sums<'a, 'b> {
    position: &'b mut Position<'a>,
    odds: &'b Odds,
    ends: [End; 2],
    /// Whether equal readings of the margins mean equal seeds.
    alike: bool,
    /// Whether strength of schedule is added up too.
    schedule: bool,
    /// The games that move a margin: those that move strength of victory
    /// first, and the biggest moves first.
    games: Vec<usize>,
    /// Where the margins stand before those games.
    start: Vec<i64>,
    /// For each game, what each of [`RESULTS`] adds to each margin.
    terms: Vec<[Vec<i64>; 2]>,
    /// Before each game and after the last, the least and the most the rest
    /// can still add to each margin.
    rest: Vec<Vec<(i64, i64)>>,
    /// The seeds after one result of the game with the margins on these
    /// sides of zero.
    seeds: FxHashMap<(usize, Vec<Side>), Seeds>,
    known: FxHashMap<(usize, Vec<i64>), Total>,
    most: usize,
}

impl<'a, 'b> Sums<'a, 'b> {
    fn new(
        position: &'b mut Position<'a>,
        odds: &'b Odds,
        ends: [End; 2],
        alike: bool,
        schedule: bool,
    ) -> Sums<'a, 'b> {
        let field = position.field;
        // Each margin, with the result of the game it is after.
        let margins: Vec<(&Margin, Outcome)> = ends
            .iter()
            .zip(RESULTS)
            .flat_map(|(end, outcome)| {
                let margins = match end {
                    End::Settled(_) => &[][..],
                    End::Tied(_, margins) => margins,
                };
                margins.iter().map(move |margin| (margin, outcome))
            })
            .collect();
        let add = |game: usize, outcome: Outcome| -> Vec<i64> {
            let terms = margins.iter();
            terms
                .map(|(margin, _)| margin.term(field, game, outcome))
                .collect()
        };
        let mut start: Vec<i64> = margins
            .iter()
            .map(|(margin, outcome)| {
                let mut now = margin.term(field, position.game, *outcome);
                for (weight, &points) in margin.weights.iter().zip(&field.points) {
                    now += weight * i64::from(points);
                }
                now
            })
            .collect();
        // What a game does: how far apart a home and an away win of it are.
        let mut games: Vec<(bool, i64, usize)> = Vec::new();
        for game in 0..field.left.len() {
            if game == position.game {
                continue;
            }
            let fixed = position.results[game];
            let home = add(game, fixed.unwrap_or(Outcome::HomeWin));
            let away = add(game, fixed.unwrap_or(Outcome::AwayWin));
            let apart = |from: usize| {
                let pairs = home.iter().zip(&away).skip(from).step_by(2);
                pairs.map(|(one, two)| (one - two).abs()).max()
            };
            match (apart(0), apart(1)) {
                (Some(victory), _) if victory > 0 => games.push((false, -victory, game)),
                (_, Some(apart)) if apart > 0 && schedule => games.push((true, -apart, game)),
                _ => start
                    .iter_mut()
                    .zip(home)
                    .for_each(|(sum, term)| *sum += term),
            }
        }
        games.sort_unstable();
        let games: Vec<usize> = games.into_iter().map(|(_, _, game)| game).collect();
        let terms: Vec<[Vec<i64>; 2]> = games
            .iter()
            .map(|&game| RESULTS.map(|outcome| add(game, outcome)))
            .collect();
        let mut rest = vec![vec![(0, 0); margins.len()]];
        for terms in terms.iter().rev() {
            let after = &rest[rest.len() - 1];
            let before = (0..margins.len()).map(|margin| {
                let of = |result: usize| terms[result][margin];
                (
                    after[margin].0 + of(0).min(of(1)),
                    after[margin].1 + of(0).max(of(1)),
                )
            });
            let before = before.collect();
            rest.push(before);
        }
        rest.reverse();
        Sums {
            position,
            odds,
            ends,
            alike,
            schedule,
            games,
            start,
            terms,
            rest,
            seeds: FxHashMap::default(),
            known: FxHashMap::default(),
            most: 0,
        }
    }

    fn total(mut self, most: usize) -> Option<(Total, usize)> {
        self.most = most;
        let start = std::mem::take(&mut self.start);
        let total = self.from(0, start)?;
        Some((total, self.known.len() + 1))
    }

    /// Over the games from place `next` on, with the margins at `now`.
    fn from(&mut self, next: usize, mut now: Vec<i64>) -> Option<Total> {
        let sides = self.settle(next, &mut now);
        let last = next == self.games.len();
        if let Some(total) = self.read(&now, &sides, last) {
            return Some(total);
        }
        let key = (next, now);
        if let Some(&total) = self.known.get(&key) {
            return Some(total);
        }
        if self.known.len() >= self.most {
            return None;
        }
        let game = self.games[next];
        let mut after = [None; 2];
        for (place, outcome) in RESULTS.into_iter().enumerate() {
            let terms = &self.terms[next][place];
            let then = key.1.iter().zip(terms).map(|(now, term)| now + term);
            let then = then.collect();
            self.position.results[game] = Some(outcome);
            after[place] = self.from(next + 1, then);
            self.position.results[game] = None;
        }
        let [Some(home), Some(away)] = after else {
            return None;
        };
        let total = Total::over(&[home, away], self.odds.home[game]);
        self.known.insert(key, total);
        Some(total)
    }

    /// Forgets what no longer counts of the margins at `now`: how far one is
    /// from zero once it can't come back, and strength of schedule between
    /// two teams that can't end level on strength of victory. The sides of
    /// zero they end on, where those are known.
    fn settle(&self, next: usize, now: &mut [i64]) -> Vec<Side> {
        let mut sides = Vec::with_capacity(now.len());
        for (pair, rest) in now
            .as_chunks_mut::<2>()
            .0
            .iter_mut()
            .zip(self.rest[next].as_chunks::<2>().0)
        {
            for place in [0, 1] {
                let low = (pair[place] + rest[place].0).signum();
                let high = (pair[place] + rest[place].1).signum();
                let mut side = (low == high).then_some(low);
                if place == 1 && !self.schedule && !matches!(sides.last(), Some(Some(-1 | 1))) {
                    pair[1] = 0;
                    sides.push(None);
                    continue;
                }
                if place == 1 && matches!(sides.last(), Some(Some(-1 | 1))) {
                    pair[1] = 0;
                    side = Some(0);
                } else if let Some(side @ (-1 | 1)) = side {
                    pair[place] = side * FAR;
                }
                sides.push(side);
            }
        }
        sides
    }

    /// The total, once the sides that are known settle it.
    fn read(&mut self, now: &[i64], sides: &[Side], last: bool) -> Option<Total> {
        let first = match &self.ends[0] {
            End::Settled(_) => 0,
            End::Tied(_, margins) => margins.len(),
        };
        // The games still to come move both alike.
        // Without strength of schedule its margins aren't kept, so equal
        // readings say nothing while one of them can still count.
        let read = self.schedule || !sides.contains(&None);
        if self.alike && read && now[..first] == now[first..] {
            return Some(Total::same(&self.odds.worth));
        }
        let home = self.seeds_with(0, &sides[..first]);
        let away = self.seeds_with(1, &sides[first..]);
        let known = home.0 == home.1 && away.0 == away.1;
        // After the last game a side still unknown is a tie on strength of
        // victory whose strength of schedule wasn't added up: it stays open.
        (known || last || !sides.contains(&None)).then(|| Total::of(&self.odds.worth, home, away))
    }

    /// The seeds our team can still end on after `RESULTS[side]` with the
    /// margins on these sides of zero: read from one finish that has them
    /// there, the one the sum is at.
    fn seeds_with(&mut self, side: usize, sides: &[Side]) -> Seeds {
        let pairs = match &self.ends[side] {
            End::Settled(seeds) => return *seeds,
            End::Tied(pairs, _) => pairs,
        };
        let key = (side, sides.to_vec());
        if let Some(&seeds) = self.seeds.get(&key) {
            return seeds;
        }
        let position = &*self.position;
        let standings = standings(position, RESULTS[side]);
        let wild_cards = position.field.wild_cards;
        let seeds = seed_range(&standings, position.team, wild_cards, &|tie| {
            !is_settled(tie, pairs, sides)
        });
        self.seeds.insert(key, seeds);
        seeds
    }
}
