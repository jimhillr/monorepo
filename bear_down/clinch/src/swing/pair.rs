//! Steps 2 and 3, for one place's team: the two divisions of the other pair
//! become one, over the 16 games between them, and then the loops of
//! same-place games carry that over to the team's own pair.

use super::division::{STEP, Table, VIEWS};
use super::league::{Games, Groups, Odds};
use super::matrix::{add_product, add_scaled};
use super::{MOST_OUTSIDE, WINS, digits, wins_at};
use bear_down_core::Team;

/// The ways the 16 games between two divisions can go that give each team
/// the same number of wins, taken together.
pub struct Split {
    /// The first division's wins, a digit from 0 to 4 for each team.
    pub first: usize,
    /// The second's, the same way.
    pub second: usize,
    pub chance: f64,
}

/// Every split of the games between `first` and `second`.
pub fn splits(first: &[Team], second: &[Team; 4], games: &Games) -> Vec<Split> {
    let columns = 5_usize.pow(4);
    let mut chances = vec![0.0; 5_usize.pow(3) * 5 * columns];
    chances[0] = 1.0;
    let mut row_step = 1;
    for &team in first.iter().rev() {
        for (place, &other) in second.iter().enumerate() {
            let odds = games.single(team, other);
            let column_step = [125, 25, 5, 1][place];
            let mut next = vec![0.0; chances.len()];
            for (at, chance) in chances.iter().enumerate().filter(|(_, c)| **c != 0.0) {
                next[at + row_step * columns] += chance * odds.win;
                next[at + column_step] += chance * odds.loss;
            }
            chances = next;
        }
        row_step *= 5;
    }
    chances
        .into_iter()
        .enumerate()
        .filter(|&(_, chance)| chance != 0.0)
        .map(|(at, chance)| Split {
            first: at / columns,
            second: at % columns,
            chance,
        })
        .collect()
}

/// How the four teams of a division can do in their two loop games: 0 to 2
/// wins each, except the team at the place we work on, which has 4 ways,
/// twice its result against the team plus its result in its other game.
const LOOPS: usize = 3 * 3 * 3 * 4;

/// The same when only the number of wins counts.
pub const COUNTS: usize = 81;

/// What both divisions of the other pair do to the team together:
///
/// - 0, 1, 2: that many of their two winners are ahead of the team.
/// - 3, 4, 5: that many of their other teams, less 3, are.
pub const VIEWS_OF_TWO: usize = 6;

/// `[wins][outside]`, each `None` where nothing can end there.
pub type Cells = Vec<Option<Vec<f64>>>;

/// The place of a team's record in [`Cells`].
pub fn cell(wins: usize, outside: usize) -> usize {
    wins * (MOST_OUTSIDE + 1) + outside
}

fn loop_radix(place: usize) -> [usize; 4] {
    std::array::from_fn(|at| if at == place { 4 } else { 3 })
}

/// The other pair's two divisions joined:
/// `[view][first's loop games][second's]` for each record of the team.
pub fn join(first: &Table, second: &Table, between: &[Split], place: usize) -> Cells {
    // A way for the loop games: what it adds to a table's index, and
    // whether the team lost.
    let loops: Vec<(usize, usize)> = (0..LOOPS)
        .map(|code| {
            let mut won = digits(code, loop_radix(place));
            let over_team = won[place] / 2;
            won[place] = over_team + won[place] % 2;
            (index(won), over_team)
        })
        .collect();
    let mut rows: Vec<(usize, Vec<(usize, f64)>)> = Vec::new();
    for split in between {
        match rows.last_mut() {
            Some((first, seconds)) if *first == split.first => {
                seconds.push((split.second, split.chance));
            }
            _ => rows.push((split.first, vec![(split.second, split.chance)])),
        }
    }
    let ways: Vec<usize> = (0..5_usize.pow(4))
        .map(|code| index(digits(code, [5; 4])))
        .collect();
    let work = Join {
        first,
        second,
        loops,
        rows,
        ways,
        place,
    };
    (0..WINS * (MOST_OUTSIDE + 1))
        .map(|at| {
            let (wins, outside) = (at / (MOST_OUTSIDE + 1), at % (MOST_OUTSIDE + 1));
            work.cell(wins, outside)
        })
        .collect()
}

/// Where a division's wins are in [`Table`].
pub fn index(wins: [usize; 4]) -> usize {
    wins.iter().zip(STEP).map(|(wins, step)| wins * step).sum()
}

struct Join<'a> {
    first: &'a Table,
    second: &'a Table,
    loops: Vec<(usize, usize)>,
    /// The splits by the first division's wins.
    rows: Vec<(usize, Vec<(usize, f64)>)>,
    /// A split's code as a table's index.
    ways: Vec<usize>,
    place: usize,
}

impl Join<'_> {
    fn cell(&self, wins: usize, outside: usize) -> Option<Vec<f64>> {
        // The team has at most 12 wins in its own conference.
        if !(0..=12).contains(&wins_at(wins).checked_sub(outside)?) {
            return None;
        }
        let inner = self.rows.len();
        let left = self.first_views(wins, outside);
        let right = self.second_views(wins, outside);
        let mut joined = vec![0.0; VIEWS_OF_TWO * LOOPS * LOOPS];
        // How the two divisions' views add up.
        for (view, a, b) in [
            (0, 0, 0),
            (1, 0, 1),
            (1, 1, 0),
            (2, 1, 1),
            (3, 2, 2),
            (4, 2, 3),
            (4, 3, 2),
            (5, 2, 4),
            (5, 3, 3),
            (5, 4, 2),
        ] {
            let size = LOOPS * LOOPS;
            add_product(
                &left[a * LOOPS * inner..(a + 1) * LOOPS * inner],
                &right[b * inner * LOOPS..(b + 1) * inner * LOOPS],
                &mut joined[view * size..(view + 1) * size],
                inner,
            );
        }
        joined.iter().any(|&x| x != 0.0).then_some(joined)
    }

    /// `[view][loop games][row]`.
    fn first_views(&self, wins: usize, outside: usize) -> Vec<f64> {
        let inner = self.rows.len();
        let mut views = vec![0.0; VIEWS * LOOPS * inner];
        for (at, (first, _)) in self.rows.iter().enumerate() {
            for (code, &(more, lost)) in self.loops.iter().enumerate() {
                let Some(block) = self.first.at(self.ways[*first] + more) else {
                    continue;
                };
                let values = block.against(self.place, lost, wins);
                for view in 0..VIEWS {
                    views[(view * LOOPS + code) * inner + at] =
                        values[view * (MOST_OUTSIDE + 1) + outside];
                }
            }
        }
        views
    }

    /// `[view][row][loop games]`, already summed over the second division's
    /// wins.
    fn second_views(&self, wins: usize, outside: usize) -> Vec<f64> {
        let inner = self.rows.len();
        let each = self.ways.len() * LOOPS;
        let mut plain = vec![0.0; VIEWS * each];
        for (code, way) in self.ways.iter().enumerate() {
            for (at, &(more, lost)) in self.loops.iter().enumerate() {
                let Some(block) = self.second.at(way + more) else {
                    continue;
                };
                let values = block.against(self.place, lost, wins);
                for view in 0..VIEWS {
                    plain[view * each + code * LOOPS + at] =
                        values[view * (MOST_OUTSIDE + 1) + outside];
                }
            }
        }
        let mut views = vec![0.0; VIEWS * inner * LOOPS];
        for (view, sums) in views.chunks_exact_mut(inner * LOOPS).enumerate() {
            for (sum, (_, seconds)) in sums.as_chunks_mut::<LOOPS>().0.iter_mut().zip(&self.rows) {
                for &(second, chance) in seconds {
                    let start = view * each + second * LOOPS;
                    add_scaled(sum, chance, &plain[start..start + LOOPS]);
                }
            }
        }
        views
    }
}

/// The four games of a place's loop, from the side of the team's own pair:
/// its division's team against the first and the second division of the other
/// pair, then the other division's team against the same two.
type Loop = [Odds; 4];

/// The loop games of every place. `own` is the team's division.
pub fn loops(groups: &Groups, own: usize, games: &Games) -> [Loop; 4] {
    let other_pair = 2 - own / 2 * 2;
    std::array::from_fn(|place| {
        let odds = |division: usize, opponent: usize| {
            games.single(groups.0[division][place], groups.0[opponent][place])
        };
        [
            odds(own, other_pair),
            odds(own, other_pair + 1),
            odds(own ^ 1, other_pair),
            odds(own ^ 1, other_pair + 1),
        ]
    })
}

/// One way a loop can go: the digits of the other pair's teams in, those of
/// the own pair's out.
struct Move {
    from: (usize, usize),
    to: (usize, usize),
    chance: f64,
}

/// Plays the loops: `[view][own division's wins][the other's]`, three to a
/// digit, for each record of the team.
pub fn carry(joined: &Cells, loops: &[Loop; 4], place: usize) -> Cells {
    let moves: [Vec<Move>; 4] = std::array::from_fn(|at| moves(&loops[at], at == place));
    joined
        .iter()
        .map(|cell| {
            let cell = cell.as_ref()?;
            let carried: Vec<f64> = cell
                .as_chunks::<{ LOOPS * LOOPS }>()
                .0
                .iter()
                .flat_map(|view| carry_view(view, &moves, place))
                .collect();
            carried.iter().any(|&x| x != 0.0).then_some(carried)
        })
        .collect()
}

fn moves(games: &Loop, whole: bool) -> Vec<Move> {
    let mut moves: Vec<Move> = Vec::new();
    for code in 0..16_usize {
        let won: [usize; 4] = std::array::from_fn(|game| code >> game & 1);
        let chance = games
            .iter()
            .zip(won)
            .map(|(odds, won)| if won == 1 { odds.win } else { odds.loss })
            .product::<f64>();
        // A win against our team counts twice at its place, so that head to
        // head can be told from the number of wins.
        let weight = if whole { 2 } else { 1 };
        let from = (
            (1 - won[0]) * weight + (1 - won[2]),
            (1 - won[1]) * weight + (1 - won[3]),
        );
        let to = (won[0] + won[1], won[2] + won[3]);
        if chance == 0.0 {
            continue;
        }
        match moves
            .iter_mut()
            .find(|other| (other.from, other.to) == (from, to))
        {
            Some(other) => other.chance += chance,
            None => moves.push(Move { from, to, chance }),
        }
    }
    moves
}

/// One view, a place at a time: that place's digit of both divisions of the
/// other pair becomes its digit of both divisions of the own pair.
fn carry_view(view: &[f64], moves: &[Vec<Move>; 4], place: usize) -> Vec<f64> {
    let mut values = view.to_vec();
    let mut radix = loop_radix(place);
    for (at, moves) in moves.iter().enumerate() {
        let low: usize = radix[at + 1..].iter().product();
        let high: usize = radix[..at].iter().product();
        let (was, is) = (radix[at], 3);
        let columns = high * was * low;
        let new_columns = high * is * low;
        let mut next = vec![0.0; new_columns * new_columns];
        for step in moves {
            for row in 0..high * low {
                let (top, rest) = (row / low, row % low);
                let from = ((top * was + step.from.0) * low + rest) * columns;
                let to = ((top * is + step.to.0) * low + rest) * new_columns;
                for block in 0..high {
                    let from = from + (block * was + step.from.1) * low;
                    let to = to + (block * is + step.to.1) * low;
                    add_scaled(
                        &mut next[to..to + low],
                        step.chance,
                        &values[from..from + low],
                    );
                }
            }
        }
        values = next;
        radix[at] = is;
    }
    values
}
