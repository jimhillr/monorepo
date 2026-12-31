//! Two divisions that play all 16 games between them, joined: every way
//! those games can go, with what the two divisions then show.
//!
//! Given the results of the single games between the two pairs, one pair is
//! independent of the other. So each is added up on its own, into the few
//! things the rest of the sum reads, and the two are put together in
//! [`crate::part`].
//!
//! A division's views hang only on how many of the 16 games each of its
//! teams won, so the ways with the same wins are one [`Class`], kept with
//! the chance of each result of the games a tie between divisions reads.

use std::collections::HashMap;

use crate::division::{Division, Views};
use crate::key::{self, own};

/// One way a pair's 16 games can go. Bit `4 * i + j` is set when team `i`
/// of the first division beat team `j` of the second.
pub type Way = u16;

/// Every way that can still happen, with its chance.
pub fn ways(chances: &[[f64; 4]; 4]) -> Vec<(Way, f64)> {
    let mut ways = vec![(0, 1.0)];
    for game in 0..16 {
        let chance = chances[game / 4][game % 4];
        let mut next = Vec::with_capacity(ways.len() * 2);
        for (way, so_far) in ways {
            if chance < 1.0 {
                next.push((way, so_far * (1.0 - chance)));
            }
            if chance > 0.0 {
                next.push((way | 1 << game, so_far * chance));
            }
        }
        ways = next;
    }
    ways
}

/// The ways in which each team won the same number of the 16 games.
pub struct Class {
    /// Which wins, as places in [`Classes::wins`]: the first division's,
    /// then the second's.
    wins: [usize; 2],
    /// `[side][team][results]`: the chance of the class together with these
    /// results of one team's four games. For a team of the first division
    /// (side 0), bit `j` of `results` is set when it beat team `j` of the
    /// second; for a team of the second, bit `i` is set when it beat team
    /// `i` of the first.
    games: [[[f64; 16]; 4]; 2],
}

/// A pair's ways, by class.
pub struct Classes {
    list: Vec<Class>,
    /// `[side]`: the different wins of that division's four teams.
    wins: [Vec<[u8; 4]>; 2],
}

impl Classes {
    pub fn new(ways: &[(Way, f64)]) -> Classes {
        let mut classes = Classes {
            list: Vec::new(),
            wins: Default::default(),
        };
        let mut places: [HashMap<[u8; 4], usize>; 2] = Default::default();
        let mut found: HashMap<[usize; 2], usize> = HashMap::new();
        for &(way, chance) in ways {
            // `[side][team]`: the results of that team's four games.
            let mut results = [[0_usize; 4]; 2];
            let mut won = [[0_u8; 4]; 2];
            for i in 0..4 {
                for j in 0..4 {
                    if way >> (4 * i + j) & 1 == 1 {
                        results[0][i] |= 1 << j;
                        won[0][i] += 1;
                    } else {
                        results[1][j] |= 1 << i;
                        won[1][j] += 1;
                    }
                }
            }
            let wins = [0, 1].map(|side| {
                let count = places[side].len();
                *places[side].entry(won[side]).or_insert_with(|| {
                    classes.wins[side].push(won[side]);
                    count
                })
            });
            let count = classes.list.len();
            let class = *found.entry(wins).or_insert_with(|| {
                classes.list.push(Class {
                    wins,
                    games: [[[0.0; 16]; 4]; 2],
                });
                count
            });
            for side in 0..2 {
                for team in 0..4 {
                    classes.list[class].games[side][team][results[side][team]] += chance;
                }
            }
        }
        classes
    }
}

/// A game between a named team of each division, or none.
#[derive(Clone, Copy)]
enum Game {
    /// No such game is read: every way counts.
    Any,
    /// The team at `.0` of the first division against the one at `.1` of
    /// the second, and whether the first won.
    Between(usize, usize, bool),
    /// One team's four games ended as `results` (see [`Class::games`]).
    Results {
        side: usize,
        team: usize,
        results: usize,
    },
}

impl Class {
    fn chance(&self, game: Game) -> f64 {
        match game {
            Game::Any => self.games[0][0].iter().sum(),
            Game::Between(i, j, won) => (0..16)
                .filter(|results| (results >> j & 1 == 1) == won)
                .map(|results| self.games[0][i][results])
                .sum(),
            Game::Results {
                side,
                team,
                results,
            } => self.games[side][team][results],
        }
    }
}

/// What a division shows in each of its [`Classes::wins`], as places in a
/// list of codes.
struct Shown<K> {
    codes: Vec<K>,
    /// `[wins]`: the place of a code and its chance.
    by_wins: Vec<Vec<(usize, f64)>>,
}

impl<K: Copy + Eq + std::hash::Hash + 'static> Shown<K> {
    /// The codes that `keep` keeps.
    fn new<'a>(
        views: &'a [Views],
        list: impl Fn(&'a Views) -> &'a [(K, f64)],
        keep: impl Fn(K) -> bool,
    ) -> Shown<K> {
        let mut shown = Shown {
            codes: Vec::new(),
            by_wins: Vec::with_capacity(views.len()),
        };
        let mut places: HashMap<K, usize> = HashMap::new();
        for views in views {
            let mut here = Vec::new();
            for &(code, chance) in list(views) {
                if keep(code) {
                    let count = shown.codes.len();
                    let place = *places.entry(code).or_insert_with(|| {
                        shown.codes.push(code);
                        count
                    });
                    here.push((place, chance));
                }
            }
            shown.by_wins.push(here);
        }
        shown
    }
}

/// No game between the two named teams, because one of them isn't named.
const NO_GAME: u32 = 2;

/// The pair our team isn't in.
#[derive(Default)]
pub struct Other {
    /// Both divisions' winners ([`key::head`], 7 bits each), then whether
    /// the first's beat the second's (or [`NO_GAME`]).
    pub heads: Vec<(u32, f64)>,
    /// Both divisions' lines for a wild card ([`key::wild`], 10 bits
    /// each), then the same for the teams at their fronts.
    pub wilds: Vec<(u32, f64)>,
    /// The chance that three of its teams are in line for a wild card with
    /// more wins than ours, which leaves none.
    pub out: f64,
    /// The chance of the lines that [`Other::trim`] dropped.
    pub open: f64,
}

/// The pair our team is in.
#[derive(Default)]
pub struct Mine {
    /// Our team wins its division: its wins in the conference (4 bits),
    /// the other division's winner (7 bits), whether ours beat it.
    pub winner: Vec<(u32, f64)>,
    /// Our team is in line for a wild card: [`key::own`] (26 bits), the
    /// other division's line (10 bits), then for our team and each team
    /// before it whether it beat the front of that line.
    pub wild: Vec<(u64, f64)>,
    /// The chance that our team's place in its division is left open.
    pub loose: f64,
    /// The chance that it is in line with no wild card left for it: three
    /// teams with more wins are in line in its pair, or as many teams are
    /// before it as wild cards are left.
    pub out: f64,
}

/// A pair of divisions, with the wins of its teams in the single games.
pub struct Pair<'a> {
    pub divisions: [&'a Division; 2],
    pub classes: &'a Classes,
    /// `[division][place]`.
    pub singles: [[u8; 4]; 2],
    /// The wins our team ends on.
    pub wins: u8,
}

/// The place of a level team in a view's code, when it names one.
fn named(code: u8) -> Option<usize> {
    (code < 64).then(|| key::place(code))
}

impl Pair<'_> {
    /// `[side][wins]`: what each division shows. `ours` is our team's side
    /// and place, when it is in this pair.
    fn views(&self, ours: Option<(usize, usize)>) -> [Vec<Views>; 2] {
        [0, 1].map(|side| {
            let ours = ours.and_then(|(at, place)| (at == side).then_some(place));
            let wins = &self.classes.wins[side];
            let views = |&won: &[u8; 4]| {
                self.divisions[side].views(won, self.singles[side], self.wins, ours)
            };
            wins.iter().map(views).collect()
        })
    }

    /// Adds up, for every code of `ours` (a division on `side`) with every
    /// code of `theirs` (the other division), the chance of both together
    /// with `game`. The sums go to `each` as (our place, their place, sum).
    fn join<A, B>(
        &self,
        side: usize,
        ours: &Shown<A>,
        theirs: &Shown<B>,
        game: Game,
        mut each: impl FnMut(usize, usize, f64),
    ) {
        let width = theirs.codes.len();
        if width == 0 || ours.codes.is_empty() {
            return;
        }
        // `[our wins][their code]`: their side, added up first.
        let mut half = vec![0.0; ours.by_wins.len() * width];
        for class in &self.classes.list {
            let chance = class.chance(game);
            if chance > 0.0 {
                let row = &mut half[class.wins[side] * width..][..width];
                for &(place, shown) in &theirs.by_wins[class.wins[1 - side]] {
                    row[place] += chance * shown;
                }
            }
        }
        let mut sums = vec![0.0; ours.codes.len() * width];
        for (wins, shown) in ours.by_wins.iter().enumerate() {
            let row = &half[wins * width..][..width];
            for &(place, chance) in shown {
                for (sum, &half) in sums[place * width..][..width].iter_mut().zip(row) {
                    *sum += chance * half;
                }
            }
        }
        for (place, sum) in sums.into_iter().enumerate() {
            if sum > 0.0 {
                each(place / width, place % width, sum);
            }
        }
    }

    pub fn other(&self) -> Other {
        let views = self.views(None);
        let mut other = Other::default();
        let mut wilds: HashMap<u32, f64> = HashMap::new();
        // A team's place, or 4 for a view that names none.
        let groups = |code: Option<usize>| code.unwrap_or(4);
        for first in 0..5 {
            for second in 0..5 {
                let games: &[Game] = if first < 4 && second < 4 {
                    &[
                        Game::Between(first, second, false),
                        Game::Between(first, second, true),
                    ]
                } else {
                    &[Game::Any]
                };
                let heads =
                    [first, second].map(|group| move |code: u8| groups(named(code)) == group);
                let a = Shown::new(&views[0], |views| &views.heads[..], heads[0]);
                let b = Shown::new(&views[1], |views| &views.heads[..], heads[1]);
                let lines = [first, second]
                    .map(|group| move |code: u16| groups(named(key::wild_next(code))) == group);
                let c = Shown::new(&views[0], |views| &views.wilds[..], lines[0]);
                let d = Shown::new(&views[1], |views| &views.wilds[..], lines[1]);
                for (result, &game) in games.iter().enumerate() {
                    let result = if games.len() == 1 {
                        NO_GAME
                    } else {
                        result as u32
                    };
                    self.join(0, &a, &b, game, |x, y, sum| {
                        let code =
                            u32::from(a.codes[x]) | u32::from(b.codes[y]) << 7 | result << 14;
                        other.heads.push((code, sum));
                    });
                    self.join(0, &c, &d, game, |x, y, sum| {
                        match far(c.codes[x], d.codes[y]) {
                            Some(code) => *wilds.entry(code | result << 20).or_default() += sum,
                            None => other.out += sum,
                        }
                    });
                }
            }
        }
        other.heads.sort_unstable_by_key(|&(code, _)| code);
        other.wilds = wilds.into_iter().collect();
        other.wilds.sort_unstable_by_key(|&(code, _)| code);
        other
    }

    /// For our team at `place` in the division on `side`.
    pub fn mine(&self, side: usize, place: usize) -> Mine {
        let views = self.views(Some((side, place)));
        let mut mine = Mine::default();
        fn listed(views: &Views, place: usize) -> &[(u32, f64)] {
            &views.owns[place][..]
        }
        let owns = |views| listed(views, place);
        // Whether our division's team beat the other's, as [`Game::Between`]
        // has it.
        let between = |ours: usize, theirs: usize, won: bool| {
            if side == 0 {
                Game::Between(ours, theirs, won)
            } else {
                Game::Between(theirs, ours, !won)
            }
        };
        let loose = Shown::new(&views[side], owns, |code| code == own::LOOSE);
        let anything = Shown::new(&views[1 - side], |views| &views.heads[..], |_| true);
        self.join(side, &loose, &anything, Game::Any, |_, _, sum| {
            mine.loose += sum
        });

        let winners = Shown::new(&views[side], owns, |code| {
            code != own::LOOSE && own::is_winner(code)
        });
        for group in 0..5 {
            let heads = Shown::new(
                &views[1 - side],
                |views| &views.heads[..],
                |code| named(code).unwrap_or(4) == group,
            );
            let games = if group < 4 {
                vec![
                    (0, between(place, group, false)),
                    (1, between(place, group, true)),
                ]
            } else {
                vec![(NO_GAME, Game::Any)]
            };
            for (result, game) in games {
                self.join(side, &winners, &heads, game, |x, y, sum| {
                    let conference = u32::from(own::conference(winners.codes[x]));
                    let code = conference | u32::from(heads.codes[y]) << 4 | result << 11;
                    mine.winner.push((code, sum));
                });
            }
        }

        let waiting = Shown::new(&views[side], owns, |code| {
            code != own::LOOSE && !own::is_winner(code)
        });
        let mut wild: HashMap<u64, f64> = HashMap::new();
        let mut out = 0.0;
        for group in 0..5 {
            let lines = Shown::new(
                &views[1 - side],
                |views| &views.wilds[..],
                |code| named(key::wild_next(code)).unwrap_or(4) == group,
            );
            if group == 4 {
                self.join(side, &waiting, &lines, Game::Any, |x, y, sum| {
                    match near(waiting.codes[x], lines.codes[y]) {
                        Some(code) => *wild.entry(code).or_default() += sum,
                        None => out += sum,
                    }
                });
                continue;
            }
            // Every way the front team's four games against our division
            // can end. Bit `i` of `results` is set when it beat our `i`.
            for results in 0..16_usize {
                let game = Game::Results {
                    side: 1 - side,
                    team: group,
                    results,
                };
                self.join(side, &waiting, &lines, game, |x, y, sum| {
                    let ours = waiting.codes[x];
                    let beat = |at: usize| u64::from(results >> at & 1 == 0);
                    let mut games = beat(place);
                    let (before, count) = own::before(ours);
                    for (index, &rival) in before[..count].iter().enumerate() {
                        games |= beat(key::place(rival)) << (index + 1);
                    }
                    match near(ours, lines.codes[y]) {
                        Some(code) => *wild.entry(code | games << 36).or_default() += sum,
                        None => out += sum,
                    }
                });
            }
        }
        mine.winner.sort_unstable_by_key(|&(code, _)| code);
        mine.out = out;
        mine.wild = wild.into_iter().collect();
        mine.wild.sort_unstable_by_key(|&(code, _)| code);
        mine
    }
}

/// Our team in line (`ours`, [`key::own`]) with the line of the division it
/// is paired with (`line`, [`key::wild`]), as [`Mine::wild`] packs them.
/// Only what can still matter is kept, so that more finishes add up in one
/// place: the teams in line with more wins are counted together, and
/// whether a second team waits in the other line is dropped when our team
/// has no wild card to spare. `None` when no wild card is left for it.
fn near(ours: u32, line: u16) -> Option<u64> {
    let ahead = own::ahead(ours) + key::wild_ahead(line);
    let (before, count) = own::before(ours);
    // The wild cards left once our team and those before it have theirs.
    let spare = 3_usize.checked_sub(ahead + count + 1)?;
    let ours = own::wild(ahead, &before[..count], own::conference(ours));
    let line = key::wild(0, key::wild_next(line), key::wild_more(line) && spare > 0);
    Some(u64::from(ours) | u64::from(line) << 26)
}

/// The two lines of the pair our team isn't in, as [`Other::wilds`] packs
/// them, cut down as in [`near`]. `None` when three of their teams are in
/// line with more wins.
fn far(first: u16, second: u16) -> Option<u32> {
    let ahead = key::wild_ahead(first) + key::wild_ahead(second);
    // With one wild card left, who waits behind a line's front can't matter.
    let more = |line: u16| key::wild_more(line) && ahead < 2;
    (ahead < 3).then(|| {
        let first = key::wild(ahead, key::wild_next(first), more(first));
        let second = key::wild(0, key::wild_next(second), more(second));
        u32::from(first) | u32::from(second) << 10
    })
}

/// `list` without its least likely codes, as long as those dropped come to
/// at most `leave` of the whole. Returns what was dropped.
fn trim<K: Copy + Ord>(list: &mut Vec<(K, f64)>, leave: f64) -> f64 {
    let all: f64 = list.iter().map(|&(_, chance)| chance).sum();
    list.sort_unstable_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
    let mut dropped = 0.0;
    while let Some(&(_, chance)) = list.last() {
        if dropped + chance > leave * all {
            break;
        }
        dropped += chance;
        list.pop();
    }
    list.sort_unstable_by_key(|&(code, _)| code);
    dropped
}

impl Mine {
    /// Without the least likely ways to wait in line, up to `leave` of
    /// them. What is dropped counts as open: any seed, or none.
    pub fn trim(&mut self, leave: f64) {
        self.loose += trim(&mut self.wild, leave);
    }
}

impl Other {
    /// The same for the other pair's lines.
    pub fn trim(&mut self, leave: f64) {
        self.open += trim(&mut self.wilds, leave);
    }
}
