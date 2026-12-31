//! One part of the sum: the 16 single games between the two pairs of
//! divisions have their results, and our team ends on a given number of
//! wins. The two pairs are then independent, so the part is the two pairs'
//! sums multiplied out. Parts share nothing, so they can run on as many
//! machines as there are parts, and the whole sum is their total.

use std::collections::HashMap;

use crate::division::Division;
use crate::key::{self, own};
use crate::league::League;
use crate::order;
use crate::pair::{self, Classes, Mine, Other, Pair};
use crate::seed::{self, Line, Met, OUT, Rival};

/// The chance of each seed, 1 to 7 and [`OUT`], at `[seed]`.
pub type Seeds = [f64; OUT + 1];

/// What a part adds to a team's seed chances. A finish with an open tie
/// counts once in `best`, at the best seed the tie can leave, and once in
/// `worst`.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Sum {
    pub best: Seeds,
    pub worst: Seeds,
    /// The chance of the finishes whose best and worst seed differ.
    pub open: f64,
    /// The part of `open` where our team's place in its own division is
    /// what is left open.
    pub loose: f64,
}

impl Sum {
    fn add(&mut self, (best, worst): (usize, usize), chance: f64) {
        self.best[best] += chance;
        self.worst[worst] += chance;
        if best != worst {
            self.open += chance;
        }
    }

    pub fn plus(mut self, other: &Sum) -> Sum {
        for seed in 0..=OUT {
            self.best[seed] += other.best[seed];
            self.worst[seed] += other.worst[seed];
        }
        self.open += other.open;
        self.loose += other.loose;
        self
    }

    /// The chance of `seed` or better: at least, and at most.
    pub fn reach(&self, seed: usize) -> (f64, f64) {
        let sum = |seeds: &Seeds| seeds[..=seed].iter().sum::<f64>();
        (sum(&self.worst), sum(&self.best))
    }
}

/// How much work a part was.
#[derive(Debug, Clone, Copy, Default)]
pub struct Work {
    /// Pairings added up: what our pair shows against what the other does,
    /// the other's lines that can't differ for ours counted once.
    pub seeds: u64,
    /// Seeds worked out: one for each pairing that differs in more than
    /// how big its conference wins are.
    pub asks: u64,
    /// Different things our team's pair shows.
    pub mine: u64,
    /// Different things the other pair shows.
    pub other: u64,
}

/// A conference, ready to be summed.
pub struct Whole<'a> {
    pub league: &'a League,
    divisions: [Division; 4],
    classes: [Classes; 2],
    /// Every way the single games can still go: bit `n` is set when the
    /// first team of game `n` wins.
    pub singles: Vec<(u16, f64)>,
}

/// The single games with their results.
pub struct Singles {
    pub chance: f64,
    /// Each team's wins in its two.
    won: [u8; 16],
    met: [[i8; 16]; 16],
}

impl<'a> Whole<'a> {
    pub fn new(league: &'a League) -> Whole<'a> {
        let chances: Vec<[f64; 4]> = league
            .singles
            .chunks(4)
            .map(|games| {
                let mut chances = [0.0; 4];
                for (chance, game) in chances.iter_mut().zip(games) {
                    *chance = game.chance;
                }
                chances
            })
            .collect();
        let mut grid = [[0.0; 4]; 4];
        grid.copy_from_slice(&chances[..4]);
        Whole {
            league,
            divisions: [0, 1, 2, 3].map(|division| Division::new(league, division)),
            classes: [0, 1].map(|pair| Classes::new(&pair::ways(&league.between[pair]))),
            singles: pair::ways(&grid),
        }
    }

    pub fn singles(&self, (way, chance): (u16, f64)) -> Singles {
        let mut singles = Singles {
            chance,
            won: [0; 16],
            met: [[-1; 16]; 16],
        };
        for (number, game) in self.league.singles.iter().enumerate() {
            let (winner, loser) = if way >> number & 1 == 1 {
                (game.first, game.second)
            } else {
                (game.second, game.first)
            };
            singles.won[winner] += 1;
            singles.met[winner][loser] = 1;
            singles.met[loser][winner] = 0;
        }
        singles
    }

    fn pair(&self, pair: usize, singles: &Singles, wins: u8) -> Pair<'_> {
        let won = |division: usize| {
            let mut won = [0; 4];
            won.copy_from_slice(&singles.won[division * 4..division * 4 + 4]);
            won
        };
        Pair {
            divisions: [&self.divisions[pair * 2], &self.divisions[pair * 2 + 1]],
            classes: &self.classes[pair],
            singles: [won(pair * 2), won(pair * 2 + 1)],
            wins,
        }
    }

    /// What the pair `team` isn't in shows when it ends on `wins`. It is
    /// the same for all eight teams of the other pair.
    pub fn other(&self, team: usize, singles: &Singles, wins: u8) -> Other {
        self.pair(1 - team / 8, singles, wins).other()
    }

    /// What `team`'s own pair shows.
    pub fn mine(&self, team: usize, singles: &Singles, wins: u8) -> Mine {
        self.pair(team / 8, singles, wins)
            .mine(team / 4 % 2, team % 4)
    }

    /// The part for `team`, not yet times the chance of the single games.
    pub fn part(&self, team: usize, singles: &Singles, mine: &Mine, other: &Other) -> (Sum, Work) {
        let mut sum = Sum::default();
        sum.add((1, OUT), mine.loose);
        sum.loose = mine.loose;
        let division = team / 4;
        // The division ours is paired with, then the other two.
        let rest = [division ^ 1, (division ^ 2) & 2, (division ^ 2) | 1];
        let known_team = |division: usize, code: u8| (division * 4 + key::place(code)) as u8;
        let met = || Met::new(&singles.met);
        for &(first, pa) in &mine.winner {
            let me = Rival {
                team: team as u8,
                conference: (first & 15) as u8,
            };
            let near = (first >> 4 & 127) as u8;
            let mut met = met();
            if first >> 11 != 2 {
                met.add(team as u8, known_team(rest[0], near), first >> 11 == 1);
            }
            for &(second, pb) in &other.heads {
                let heads = [(second & 127) as u8, (second >> 7 & 127) as u8];
                if second >> 14 != 2 {
                    met.add(
                        known_team(rest[1], heads[0]),
                        known_team(rest[2], heads[1]),
                        second >> 14 == 1,
                    );
                }
                let heads = [(rest[0], near), (rest[1], heads[0]), (rest[2], heads[1])];
                sum.add(seed::winner(me, heads, &met), pa * pb);
            }
        }
        // No wild card is left for our team whatever else happens.
        sum.add((OUT, OUT), mine.out);
        // The other pair's lines, by how many of its teams are in line
        // with more wins.
        let mut far: [Vec<(u32, f64)>; 3] = Default::default();
        for &(code, chance) in &other.wilds {
            far[key::wild_ahead((code & 1023) as u16)].push((code, chance));
        }
        let all = |lines: &[(u32, f64)]| lines.iter().map(|&(_, chance)| chance).sum::<f64>();
        let mut shapes = Vec::new();
        let cells = far.each_ref().map(|lines| order::cells(lines, &mut shapes));
        let shapes = shapes.len();
        // Our lines, those with the same order of conference wins together.
        let mut ours: Vec<(u64, u16, u64, f64)> = mine
            .wild
            .iter()
            .map(|&(first, pa)| {
                let (pattern, seen) = order::pattern(first);
                (pattern, seen, first, pa)
            })
            .collect();
        ours.sort_unstable_by_key(|&(pattern, seen, ..)| (pattern, seen));
        // For each place in the table of answers (`order::Group::index`),
        // the chance of the pattern's pairings there, and one of them: its
        // line of ours and its line of the other pair.
        let mut chances = vec![0.0; shapes * order::BANDS];
        let mut from = vec![(0_u32, 0_u32); shapes * order::BANDS];
        let mut places: Vec<u32> = Vec::new();
        let mut groups: HashMap<u16, [Vec<order::Group>; 3]> = HashMap::new();
        let mut seeds = 0;
        let mut asks = 0;
        for pattern in ours.chunk_by(|a, b| a.0 == b.0) {
            let code = (pattern[0].2 & ((1 << 26) - 1)) as u32;
            let count = own::before(code).1;
            for (number, &(_, seen, _, pa)) in pattern.iter().enumerate() {
                let groups = groups
                    .entry(seen)
                    .or_insert_with(|| cells.each_ref().map(|cells| order::groups(cells, seen)));
                sum.add((OUT, OUT), pa * other.out);
                // A wild card at best, when the other pair's lines were dropped.
                sum.add((5, OUT), pa * other.open);
                for (more, groups) in groups.iter().enumerate() {
                    if own::ahead(code) + more + count >= 3 {
                        // Fewer wild cards are left than teams are before ours.
                        sum.add((OUT, OUT), pa * all(&far[more]));
                        continue;
                    }
                    seeds += groups.len();
                    for group in groups {
                        let place = group.index as usize;
                        if chances[place] == 0.0 {
                            places.push(group.index);
                            from[place] = (number as u32, group.code);
                        }
                        chances[place] += pa * group.chance;
                    }
                }
            }
            asks += places.len();
            // The places by the line of ours they were first seen with.
            places.sort_unstable_by_key(|&place| from[place as usize].0);
            for places in places.chunk_by(|&a, &b| from[a as usize].0 == from[b as usize].0) {
                let first = pattern[from[places[0] as usize].0 as usize].2;
                let code = (first & ((1 << 26) - 1)) as u32;
                let (before, _) = own::before(code);
                let mut line = [Rival {
                    team: team as u8,
                    conference: own::conference(code),
                }; 4];
                for (rival, &named) in line.iter_mut().zip(&before[..count]) {
                    *rival = Rival::known(division, named);
                }
                let near = (first >> 26 & 1023) as u16;
                let mut met = met();
                if key::wild_next(near) < 64 {
                    let front = known_team(rest[0], key::wild_next(near));
                    // Our team's game first, as `Pair::mine` packs them.
                    met.add(team as u8, front, first >> 36 & 1 == 1);
                    for (index, rival) in line[..count].iter().enumerate() {
                        met.add(rival.team, front, first >> (37 + index) & 1 == 1);
                    }
                }
                for &place in places {
                    let second = from[place as usize].1;
                    let far = [(second & 1023) as u16, (second >> 10 & 1023) as u16];
                    if second >> 20 != 2 {
                        let fronts = [0, 1]
                            .map(|side| known_team(rest[side + 1], key::wild_next(far[side])));
                        met.add(fronts[0], fronts[1], second >> 20 == 1);
                    }
                    let lines = [
                        Line::new(rest[0], near),
                        Line::new(rest[1], far[0]),
                        Line::new(rest[2], far[1]),
                    ];
                    let ahead = own::ahead(code) + key::wild_ahead(far[0]);
                    let answer = seed::wild(&line[..=count], lines, ahead, &met);
                    sum.add(answer, chances[place as usize]);
                    chances[place as usize] = 0.0;
                }
            }
            places.clear();
        }
        let work = Work {
            seeds: (mine.winner.len() * other.heads.len() + seeds) as u64,
            asks: (mine.winner.len() * other.heads.len() + asks) as u64,
            mine: (mine.winner.len() + mine.wild.len()) as u64,
            other: (other.heads.len() + other.wilds.len()) as u64,
        };
        (sum, work)
    }

    /// `team`'s seed chances over every finish: every part, one after the
    /// other. Only for seasons with few games left.
    pub fn all(&self, team: usize, leave: f64) -> Sum {
        let mut total = Sum::default();
        for &way in &self.singles {
            let singles = self.singles(way);
            for wins in 0..=17 {
                let mut mine = self.mine(team, &singles, wins);
                let mut other = self.other(team, &singles, wins);
                mine.trim(leave);
                other.trim(leave);
                let (sum, _) = self.part(team, &singles, &mine, &other);
                for seed in 0..=OUT {
                    total.best[seed] += sum.best[seed] * singles.chance;
                    total.worst[seed] += sum.worst[seed] * singles.chance;
                }
                total.open += sum.open * singles.chance;
                total.loose += sum.loose * singles.chance;
            }
        }
        total
    }
}
