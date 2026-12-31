//! The join without working out a seed for every pairing.
//!
//! Between divisions the rules only ask which of two teams has more wins
//! in the conference, never how many. So a seed hangs on the order of the
//! conference wins in a pairing, and two pairings with the same teams,
//! games and order have the same seed. Our pair's lines with the same
//! order among their own conference wins are a **pattern**; the other
//! pair's lines are told apart only by where their conference wins fall
//! among ours.

use std::cmp::Ordering;

use crate::key::{self, own};

/// Our line ([`crate::pair::Mine::wild`]) with each number of conference
/// wins swapped for how many different smaller ones the line has, and the
/// set of the numbers it has.
pub fn pattern(first: u64) -> (u64, u16) {
    let code = (first & ((1 << 26) - 1)) as u32;
    let (_, count) = own::before(code);
    let near = (first >> 26 & 1023) as u16;
    // Where each number of conference wins sits in `first`: our team's,
    // those of the teams before it, the front of the other line's.
    let mut shifts = [0_u32; 5];
    let mut size = 1;
    for index in 0..count {
        shifts[size] = 10 + 6 * index as u32;
        size += 1;
    }
    if key::wild_next(near) < 64 {
        shifts[size] = 28;
        size += 1;
    }
    let seen = shifts[..size]
        .iter()
        .fold(0_u16, |seen, &shift| seen | 1 << (first >> shift & 15));
    let mut pattern = first;
    for &shift in &shifts[..size] {
        let below = u64::from(band(seen, (first >> shift & 15) as u8) / 2);
        pattern = pattern & !(15 << shift) | below << shift;
    }
    (pattern, seen)
}

/// Where `wins` falls among the numbers of `seen`: twice how many are
/// smaller, and one more when it is one of them. At most 10.
fn band(seen: u16, wins: u8) -> u8 {
    2 * (seen & ((1 << wins) - 1)).count_ones() as u8 + (seen >> wins & 1) as u8
}

/// How many places a shape has in the table of answers: both fronts'
/// bands, and which of the two has more wins in the conference.
pub const BANDS: usize = 11 * 11 * 3;

/// One of the other pair's lines ([`crate::pair::Other::wilds`]).
pub struct Cell {
    /// Its number among the lines' shapes: the line less the conference
    /// wins of its two fronts.
    pub shape: u32,
    /// The conference wins of its two fronts, 0 for a front that is no
    /// known team.
    wins: [u8; 2],
    code: u32,
    chance: f64,
}

/// `lines` as cells. `shapes` are the shapes seen so far, in the order of
/// their numbers.
pub fn cells(lines: &[(u32, f64)], shapes: &mut Vec<u32>) -> Vec<Cell> {
    lines
        .iter()
        .map(|&(code, chance)| {
            let mut shape = code;
            let wins = [0, 10].map(|shift| {
                if key::wild_next((code >> shift & 1023) as u16) < 64 {
                    shape &= !(15 << (shift + 2));
                    (code >> (shift + 2) & 15) as u8
                } else {
                    0
                }
            });
            let number = shapes
                .iter()
                .position(|&other| other == shape)
                .unwrap_or_else(|| {
                    shapes.push(shape);
                    shapes.len() - 1
                });
            Cell {
                shape: number as u32,
                wins,
                code,
                chance,
            }
        })
        .collect()
}

/// The other pair's lines that no line of ours with the conference wins
/// `seen` can tell apart, counted together.
pub struct Group {
    /// Its place in the table of answers.
    pub index: u32,
    /// One of its lines.
    pub code: u32,
    pub chance: f64,
}

pub fn groups(cells: &[Cell], seen: u16) -> Vec<Group> {
    let mut groups: Vec<Group> = cells
        .iter()
        .map(|cell| {
            let [first, second] = cell.wins.map(|wins| u32::from(band(seen, wins)));
            let order = match cell.wins[0].cmp(&cell.wins[1]) {
                Ordering::Less => 0,
                Ordering::Equal => 1,
                Ordering::Greater => 2,
            };
            Group {
                index: ((cell.shape * 11 + first) * 11 + second) * 3 + order,
                code: cell.code,
                chance: cell.chance,
            }
        })
        .collect();
    groups.sort_unstable_by_key(|group| group.index);
    groups.dedup_by(|next, group| {
        let same = next.index == group.index;
        if same {
            group.chance += next.chance;
        }
        same
    });
    groups
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_band_says_where_wins_fall_among_ours() {
        let seen = 1 << 3 | 1 << 7;
        let bands = [0, 3, 5, 7, 9].map(|wins| band(seen, wins));
        assert_eq!(bands, [0, 1, 2, 3, 4]);
    }

    #[test]
    fn lines_with_the_same_order_share_a_pattern() {
        // Our team first in its line, and the front of the other line.
        let line = |ours: u8, front: u8| {
            let near = key::wild(0, key::named(2, front), false);
            u64::from(own::wild(0, &[], ours)) | u64::from(near) << 26
        };
        assert_eq!(pattern(line(5, 7)).0, pattern(line(2, 9)).0);
        assert_ne!(pattern(line(5, 7)).0, pattern(line(7, 7)).0);
        assert_ne!(pattern(line(5, 7)).0, pattern(line(7, 5)).0);
    }

    #[test]
    fn lines_our_wins_cannot_tell_apart_are_one_group() {
        // Two fronts on 8 and 9 wins, then on 10 and 11: all above our 5.
        let line = |first: u8, second: u8| {
            let wild = |wins| u32::from(key::wild(0, key::named(1, wins), false));
            (wild(first) | wild(second) << 10, 0.25)
        };
        let cells = cells(&[line(8, 9), line(10, 11), line(9, 8)], &mut Vec::new());
        let groups = groups(&cells, 1 << 5);
        let chances: Vec<f64> = groups.iter().map(|group| group.chance).collect();
        assert_eq!(chances, [0.5, 0.25]);
    }
}
