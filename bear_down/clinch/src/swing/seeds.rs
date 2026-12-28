//! The last join, for one team: its own division, then the 16 games against
//! the other division of its pair, give the chance of each seed.

use super::division::{STEP, Table, WAYS};
use super::league::{Games, Groups, Odds};
use super::matrix::add_product;
use super::pair::{COUNTS, Cells, Split, VIEWS_OF_TWO, cell, index, splits};
use super::{MOST_OUTSIDE, SEEDS, WINS, digits};

/// Wins of the team's three division mates against the paired division, 0
/// to 4 each.
const MATES: usize = 125;

/// Where the team stands, the paired division aside:
///
/// - 0, 1, 2: it won its division, and that many of two other winners are
///   ahead.
/// - 3, 4, 5: it didn't, and that many teams, less 3, are ahead for a wild
///   card.
const STANDS: usize = 6;

/// `[wins over the paired division][wins][stand][mates][paired division's
/// loop wins]`, each of the first two `None` where nothing can end there.
pub struct Placed(Vec<Option<Vec<f64>>>);

/// Joins the team's own division to `carried`.
pub fn place(carried: &Cells, own: &Table, place: usize) -> Placed {
    let mates: Vec<usize> = (0..MATES)
        .map(|code| {
            let won = digits(code, [5; 3]);
            let mut steps = (0..4).filter(|&at| at != place).map(|at| STEP[at]);
            won.iter()
                .map(|won| won * steps.next().unwrap_or(0))
                .sum::<usize>()
        })
        .collect();
    let loops: Vec<usize> = (0..COUNTS)
        .map(|code| index(digits(code, [3; 4])))
        .collect();
    Placed(
        (0..5 * WINS)
            .map(|at| {
                let (over, wins) = (at / WINS, at % WINS);
                placed(
                    carried,
                    own,
                    place,
                    over * STEP[place],
                    wins,
                    (&mates, &loops),
                )
            })
            .collect(),
    )
}

fn placed(
    carried: &Cells,
    own: &Table,
    place: usize,
    over: usize,
    wins: usize,
    (mates, loops): (&[usize], &[usize]),
) -> Option<Vec<f64>> {
    // The team's wins outside the conference that can still happen.
    let open: Vec<(usize, &Vec<f64>)> = (0..=MOST_OUTSIDE)
        .filter_map(|outside| Some((outside, carried[cell(wins, outside)].as_ref()?)))
        .collect();
    let inner = open.len() * COUNTS;
    if inner == 0 {
        return None;
    }
    let mut left = vec![0.0; 4 * MATES * inner];
    let mut any = false;
    for (row, mates) in mates.iter().enumerate() {
        for (column, more) in loops.iter().enumerate() {
            let way = mates + more + over;
            let Some(block) = (way < WAYS).then(|| own.at(way)).flatten() else {
                continue;
            };
            for (part, &(outside, _)) in open.iter().enumerate() {
                let positions = block.own(place, wins, outside);
                for (position, &chance) in positions.iter().enumerate() {
                    left[(position * MATES + row) * inner + part * COUNTS + column] = chance;
                    any |= chance != 0.0;
                }
            }
        }
    }
    if !any {
        return None;
    }
    let mut right = Vec::with_capacity(VIEWS_OF_TWO * inner * COUNTS);
    for view in 0..VIEWS_OF_TWO {
        for (_, values) in &open {
            let size = COUNTS * COUNTS;
            right.extend_from_slice(&values[view * size..(view + 1) * size]);
        }
    }
    let mut stands = vec![0.0; STANDS * MATES * COUNTS];
    // The team's position in its division and the other pair's view.
    for (stand, position, view) in [
        (0, 0, 0),
        (1, 0, 1),
        (2, 0, 2),
        (3, 1, 3),
        (4, 1, 4),
        (4, 2, 3),
        (5, 1, 5),
        (5, 2, 4),
        (5, 3, 3),
    ] {
        add_product(
            &left[position * MATES * inner..(position + 1) * MATES * inner],
            &right[view * inner * COUNTS..(view + 1) * inner * COUNTS],
            &mut stands[stand * MATES * COUNTS..(stand + 1) * MATES * COUNTS],
            inner,
        );
    }
    Some(stands)
}

/// The 16 games between the two divisions of the team's pair.
pub struct Between {
    /// The team's own four.
    team: [Odds; 4],
    /// Its mates' twelve, by the paired division's wins.
    mates: Vec<Split>,
}

impl Between {
    pub fn new(groups: &Groups, own: usize, place: usize, games: &Games) -> Self {
        let paired = &groups.0[own ^ 1];
        let team = groups.0[own][place];
        let mates: Vec<_> = groups.0[own]
            .iter()
            .copied()
            .filter(|&other| other != team)
            .collect();
        let mut mates = splits(&mates, paired, games);
        mates.sort_by_key(|split| split.second);
        Between {
            team: paired.map(|opponent| games.single(team, opponent)),
            mates,
        }
    }
}

/// The chance of each seed.
pub fn seeds(placed: &Placed, paired: &Table, between: &Between) -> [f64; SEEDS] {
    let mut seeds = [0.0; SEEDS];
    let loops: Vec<usize> = (0..COUNTS)
        .map(|code| index(digits(code, [3; 4])))
        .collect();
    for beaten in 0..16_usize {
        let won = |at: usize| beaten >> at & 1 == 1;
        let chance: f64 = between
            .team
            .iter()
            .enumerate()
            .map(|(at, odds)| if won(at) { odds.win } else { odds.loss })
            .product();
        if chance == 0.0 {
            continue;
        }
        let lost = index(std::array::from_fn(|at| usize::from(!won(at))));
        let over = usize::try_from(beaten.count_ones()).unwrap_or_default();
        for alike in between.mates.chunk_by(|a, b| a.second == b.second) {
            let Some(first) = alike.first() else { continue };
            let ways = lost + index(digits(first.second, [5; 4]));
            for wins in 0..WINS {
                let Some(stands) = &placed.0[over * WINS + wins] else {
                    continue;
                };
                add_seeds(&mut seeds, stands, alike, chance, |code| {
                    Some(paired.at(ways + loops[code])?.paired(beaten, wins))
                });
            }
        }
    }
    seeds
}

/// Adds the seeds of some splits that leave the paired division with the
/// same wins. `views` gives that division's views for its loop wins.
fn add_seeds<'a>(
    seeds: &mut [f64; SEEDS],
    stands: &[f64],
    alike: &[Split],
    chance: f64,
    views: impl Fn(usize) -> Option<&'a [f64]>,
) {
    // `[stand][loop wins]`, summed over the splits.
    let mut sums = vec![0.0; STANDS * COUNTS];
    for (stand, sum) in sums.as_chunks_mut::<COUNTS>().0.iter_mut().enumerate() {
        for split in alike {
            let start = (stand * MATES + split.first) * COUNTS;
            super::matrix::add_scaled(sum, chance * split.chance, &stands[start..start + COUNTS]);
        }
    }
    for code in 0..COUNTS {
        let Some(views) = views(code) else { continue };
        // The seed less one, where the team stands and the paired division's
        // view.
        for (seed, stand, view) in [
            (0, 0, 0),
            (1, 0, 1),
            (1, 1, 0),
            (2, 1, 1),
            (2, 2, 0),
            (3, 2, 1),
            (4, 3, 2),
            (5, 3, 3),
            (5, 4, 2),
            (6, 3, 4),
            (6, 4, 3),
            (6, 5, 2),
        ] {
            seeds[seed] += sums[stand * COUNTS + code] * views[view];
        }
    }
}
