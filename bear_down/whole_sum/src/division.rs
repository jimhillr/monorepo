//! One division on its own. Once every game between divisions has a
//! result, what is left of a division (its 12 games inside and its games
//! against the other conference) is independent of the other three.
//!
//! For given wins outside the division, [`Division::views`] adds up what the
//! division shows the rest of the sum ([`crate::key`]). The division's own
//! order comes from the league's steps: head to head, division record,
//! common games, conference record. A tie that gets past those is left open.

use std::collections::HashMap;

use crate::key::{self, head, next, own};
use crate::league::{League, PAIRS};

/// One way the six pairs of teams can split their two games each.
struct Split {
    /// `[a][b]`: a's wins over b.
    over: [[u8; 4]; 4],
    /// Each team's wins in the division.
    wins: [u8; 4],
    chance: f64,
}

pub struct Division {
    splits: Vec<Split>,
    /// `[place][shared][own]`: see [`League::outside`].
    outside: [[[f64; 2]; 5]; 4],
}

/// What a division shows, each with its chance.
#[derive(Default)]
pub struct Views {
    /// [`key::head`].
    pub heads: Vec<(u8, f64)>,
    /// [`key::wild`].
    pub wilds: Vec<(u16, f64)>,
    /// `[place]`: [`key::own`], in the finishes where that team is level.
    pub owns: [Vec<(u32, f64)>; 4],
}

/// A team's finish against our team's wins.
#[derive(Clone, Copy)]
enum Ends {
    Above,
    Below,
    /// Level, with this many wins against the opponents outside the
    /// conference that the whole division plays.
    Level(u8),
}

impl Division {
    pub fn new(league: &League, division: usize) -> Division {
        let mut splits = Vec::new();
        for mut code in 0..3_usize.pow(6) {
            let mut split = Split {
                over: [[0; 4]; 4],
                wins: [0; 4],
                chance: 1.0,
            };
            for (pair, (a, b)) in PAIRS.into_iter().enumerate() {
                let won = code % 3;
                code /= 3;
                split.chance *= league.inside[division][pair][won];
                split.over[a][b] = won as u8;
                split.over[b][a] = 2 - won as u8;
                split.wins[a] += won as u8;
                split.wins[b] += 2 - won as u8;
            }
            if split.chance > 0.0 {
                splits.push(split);
            }
        }
        let mut outside = [[[0.0; 2]; 5]; 4];
        outside.copy_from_slice(&league.outside[division * 4..division * 4 + 4]);
        Division { splits, outside }
    }

    /// The views when the teams won `between` games against the division
    /// they are paired with and `singles` against the other two, and our
    /// team ends on `wins`. Only the team at `ours` gets its own views.
    pub fn views(
        &self,
        between: [u8; 4],
        singles: [u8; 4],
        wins: u8,
        ours: Option<usize>,
    ) -> Views {
        let mut heads = [0.0; head::SIZE];
        let mut wilds = vec![0.0; key::WILDS];
        let mut owns: [HashMap<u32, f64>; 4] = Default::default();
        // `[place][need + 1]`, for a need from -1 (every way is above) to 6
        // (every way is below).
        let by_need: [[Vec<(Ends, f64)>; 8]; 4] =
            [0, 1, 2, 3].map(|place| [-1, 0, 1, 2, 3, 4, 5, 6].map(|need| self.ways(place, need)));
        for split in &self.splits {
            // Wins in the conference, which is every win but those outside.
            let inside =
                [0, 1, 2, 3].map(|place| split.wins[place] + between[place] + singles[place]);
            let ways = [0, 1, 2, 3].map(|place| {
                let need = i32::from(wins) - i32::from(inside[place]);
                &by_need[place][(need.clamp(-1, 6) + 1) as usize]
            });
            for &(a, pa) in ways[0] {
                for &(b, pb) in ways[1] {
                    for &(c, pc) in ways[2] {
                        for &(d, pd) in ways[3] {
                            let chance = split.chance * pa * pb * pc * pd;
                            let seen = Seen::new(split, [a, b, c, d], between, inside);
                            heads[usize::from(seen.head())] += chance;
                            wilds[usize::from(seen.wild())] += chance;
                            let level = &seen.level[..seen.levels];
                            if let Some(place) = ours.filter(|place| level.contains(place)) {
                                *owns[place].entry(seen.own(place)).or_default() += chance;
                            }
                        }
                    }
                }
            }
        }
        let kept = |chances: &[f64]| -> Vec<(usize, f64)> {
            let listed = chances.iter().copied().enumerate();
            listed.filter(|&(_, chance)| chance > 0.0).collect()
        };
        Views {
            heads: kept(&heads)
                .into_iter()
                .map(|(code, chance)| (code as u8, chance))
                .collect(),
            wilds: kept(&wilds)
                .into_iter()
                .map(|(code, chance)| (code as u16, chance))
                .collect(),
            owns: owns.map(|own| {
                let mut own: Vec<(u32, f64)> = own.into_iter().collect();
                own.sort_unstable_by_key(|&(code, _)| code);
                own
            }),
        }
    }

    /// The ways `place`'s team can end when it needs `need` wins outside the
    /// conference to be level, each with its chance.
    fn ways(&self, place: usize, need: i32) -> Vec<(Ends, f64)> {
        let mut above = 0.0;
        let mut below = 0.0;
        let mut ways = Vec::with_capacity(4);
        for shared in 0..5_u8 {
            for single in 0..2_u8 {
                let chance = self.outside[place][usize::from(shared)][usize::from(single)];
                match i32::from(shared + single).cmp(&need) {
                    _ if chance == 0.0 => {}
                    std::cmp::Ordering::Greater => above += chance,
                    std::cmp::Ordering::Less => below += chance,
                    std::cmp::Ordering::Equal => ways.push((Ends::Level(shared), chance)),
                }
            }
        }
        if above > 0.0 {
            ways.push((Ends::Above, above));
        }
        if below > 0.0 {
            ways.push((Ends::Below, below));
        }
        ways
    }
}

/// One finish of a division, as far as it is seen from outside.
struct Seen {
    above: usize,
    /// The level teams' places.
    level: [usize; 4],
    levels: usize,
    /// The level teams in the division's order, as far as the steps settle
    /// it.
    order: [usize; 4],
    ordered: usize,
    inside: [u8; 4],
}

impl Seen {
    fn new(split: &Split, ends: [Ends; 4], between: [u8; 4], inside: [u8; 4]) -> Seen {
        let mut seen = Seen {
            above: 0,
            level: [0; 4],
            levels: 0,
            order: [0; 4],
            ordered: 0,
            inside,
        };
        let mut common = [0; 4];
        for (place, ends) in ends.into_iter().enumerate() {
            match ends {
                Ends::Above => seen.above += 1,
                Ends::Below => {}
                Ends::Level(shared) => {
                    seen.level[seen.levels] = place;
                    seen.levels += 1;
                    common[place] = between[place] + shared;
                }
            }
        }
        if seen.levels <= 1 {
            // No tie to break.
            seen.order = seen.level;
            seen.ordered = seen.levels;
            return seen;
        }
        let mut left: Vec<usize> = seen.level[..seen.levels].to_vec();
        while !left.is_empty() {
            let best = first(&left, split, common, inside);
            let [best] = best[..] else { break };
            seen.order[seen.ordered] = best;
            seen.ordered += 1;
            left.retain(|&place| place != best);
        }
        seen
    }

    fn named(&self, place: usize) -> u8 {
        key::named(place, self.inside[place])
    }

    /// Where the teams in line for a wild card start in the order.
    fn line(&self) -> usize {
        usize::from(self.above == 0)
    }

    fn head(&self) -> u8 {
        if self.above > 0 {
            head::ABOVE
        } else if self.levels == 0 {
            head::BELOW
        } else if self.ordered > 0 {
            self.named(self.order[0])
        } else {
            head::OPEN
        }
    }

    fn wild(&self) -> u16 {
        let in_line = self.levels.saturating_sub(self.line());
        let first = if in_line == 0 {
            next::NONE
        } else if self.ordered > self.line() {
            self.named(self.order[self.line()])
        } else {
            next::UNKNOWN
        };
        key::wild(self.above.saturating_sub(1), first, in_line > 1)
    }

    fn own(&self, place: usize) -> u32 {
        let ordered = &self.order[..self.ordered];
        let Some(at) = ordered.iter().position(|&other| other == place) else {
            return own::LOOSE;
        };
        if at < self.line() {
            return own::winner(self.inside[place]);
        }
        let mut before = [0; 3];
        let mut count = 0;
        for &other in &ordered[self.line()..at] {
            before[count] = self.named(other);
            count += 1;
        }
        own::wild(
            self.above.saturating_sub(1),
            &before[..count],
            self.inside[place],
        )
    }
}

/// The best of `group`, level teams of one division: one team, or the ones
/// that the steps we work out leave tied.
fn first(group: &[usize], split: &Split, common: [u8; 4], inside: [u8; 4]) -> Vec<usize> {
    let mut group = group.to_vec();
    'again: while group.len() > 1 {
        for step in 0..4 {
            let score = |place: usize| -> u8 {
                let over = |wanted: &dyn Fn(usize) -> bool| -> u8 {
                    (0..4)
                        .filter(|&other| wanted(other))
                        .map(|other| split.over[place][other])
                        .sum()
                };
                match step {
                    0 => over(&|other| group.contains(&other)),
                    1 => split.wins[place],
                    2 => over(&|other| !group.contains(&other)) + common[place],
                    _ => inside[place],
                }
            };
            let top = group.iter().map(|&place| score(place)).max().unwrap_or(0);
            let kept: Vec<usize> = group
                .iter()
                .copied()
                .filter(|&place| score(place) == top)
                .collect();
            if kept.len() < group.len() {
                // A step that drops a team starts again with the rest.
                group = kept;
                continue 'again;
            }
        }
        break;
    }
    group
}
