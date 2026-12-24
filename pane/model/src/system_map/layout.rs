//! Where each box and arrow of one level goes. A pure function of the boxes
//! and arrows, in the order given, so the same design always looks the same.
//!
//! Callers sit above what they call, two boxes to a row, so a phone shows
//! the picture at full size. An arrow leaves the bottom of its caller, runs
//! along the space between rows, goes past other rows in a gutter beside
//! the boxes, and enters the top of what it calls.

use super::page::{Placed, Point, Routed, Sheet};

/// The most boxes one picture shows (DIA-202). A level with more is split.
pub const MOST_BOXES: usize = 15;

/// The picture's width. A phone shows one unit as about one pixel.
const WIDTH: i32 = 360;
const BOX_WIDTH: i32 = 144;
const SIDE: i32 = 18;
const COLUMNS: usize = 2;
/// Characters that fit on a line of a box's name, and of its smaller lines,
/// in the widest system font a phone or computer is likely to show.
const NAME_CHARS: usize = 14;
const SMALL_CHARS: usize = 22;
const NAME_LINE: i32 = 17;
const SMALL_LINE: i32 = 15;
const PADDING: i32 = 10;
/// Between two arrows that run side by side.
const LANE: i32 = 6;
/// Space kept above and below the arrows between two rows.
const CLEAR: i32 = 10;

/// What the layout needs to know about a box.
pub struct Item {
    pub id: String,
    pub name: String,
    pub small: Vec<String>,
}

/// The pictures of a level: one, or several when it has more than
/// [`MOST_BOXES`]. `arrows` are pairs of indexes into `items`; one between
/// two pictures is in neither, and the page's list still has it.
pub fn sheets(items: &[Item], arrows: &[(usize, usize)]) -> Vec<Sheet> {
    split(items.len(), arrows)
        .into_iter()
        .map(|members| {
            let at = |i: usize| members.iter().position(|&m| m == i);
            let inside: Vec<(usize, usize)> = arrows
                .iter()
                .filter_map(|&(from, to)| Some((at(from)?, at(to)?)))
                .collect();
            let chosen: Vec<&Item> = members.iter().map(|&m| &items[m]).collect();
            place(&chosen, &inside)
        })
        .collect()
}

/// Which boxes share a picture: connected ones together while they fit.
fn split(count: usize, arrows: &[(usize, usize)]) -> Vec<Vec<usize>> {
    if count <= MOST_BOXES {
        return vec![(0..count).collect()];
    }
    let mut sheets: Vec<Vec<usize>> = vec![Vec::new()];
    for group in connected(count, arrows) {
        for part in group.chunks(MOST_BOXES) {
            match sheets.last_mut() {
                Some(last) if last.len() + part.len() <= MOST_BOXES => last.extend(part),
                _ => sheets.push(part.to_vec()),
            }
        }
    }
    sheets
}

/// The boxes in groups that arrows join, each in a walk along its arrows.
fn connected(count: usize, arrows: &[(usize, usize)]) -> Vec<Vec<usize>> {
    let mut seen = vec![false; count];
    let mut groups = Vec::new();
    for start in 0..count {
        if seen[start] {
            continue;
        }
        seen[start] = true;
        let mut group = vec![start];
        let mut next = 0;
        while let Some(&here) = group.get(next) {
            next += 1;
            for &(from, to) in arrows {
                let other = if from == here {
                    to
                } else if to == here {
                    from
                } else {
                    continue;
                };
                if !seen[other] {
                    seen[other] = true;
                    group.push(other);
                }
            }
        }
        groups.push(group);
    }
    groups
}

/// A box's place on the grid.
#[derive(Clone, Copy)]
struct Cell {
    row: usize,
    column: usize,
}

fn place(items: &[&Item], arrows: &[(usize, usize)]) -> Sheet {
    let cells = grid(items.len(), arrows);
    let rows = cells.iter().map(|c| c.row + 1).max().unwrap_or(0);
    let text: Vec<(Vec<String>, Vec<String>)> = items
        .iter()
        .map(|item| {
            let small = item.small.iter().flat_map(|s| wrap(s, SMALL_CHARS));
            (wrap(&item.name, NAME_CHARS), small.collect())
        })
        .collect();
    let mut row_heights = vec![0; rows];
    for (cell, (name, small)) in cells.iter().zip(&text) {
        let height = 2 * PADDING + units(name.len()) * NAME_LINE + units(small.len()) * SMALL_LINE;
        row_heights[cell.row] = row_heights[cell.row].max(height);
    }

    // The space above row `r` is channel `r`; the last is below every row.
    let ports = Ports::new(&cells, arrows);
    let mut lanes = vec![0; rows + 1];
    let mut lane = |channel: usize| {
        let mine = lanes[channel];
        lanes[channel] += 1;
        mine
    };
    let used: Vec<(i32, i32)> = arrows
        .iter()
        .map(|&(from, to)| {
            let (out, into) = (cells[from].row + 1, cells[to].row);
            let first = lane(out);
            (first, if out == into { first } else { lane(into) })
        })
        .collect();
    let mut channel_tops = Vec::with_capacity(rows + 1);
    let mut row_tops = Vec::with_capacity(rows);
    let mut y = 0;
    for (channel, count) in lanes.iter().enumerate() {
        channel_tops.push(y);
        // Nothing runs above the first row or below the last, as a rule.
        let edge = channel == 0 || channel == rows;
        y += if edge && *count == 0 {
            2
        } else {
            2 * CLEAR + LANE * count
        };
        if let Some(height) = row_heights.get(channel) {
            row_tops.push(y);
            y += height;
        }
    }

    let mut gutters = Gutters::default();
    let routes = arrows.iter().enumerate().map(|(i, &(from, to))| {
        let (start, end) = (cells[from], cells[to]);
        let (x1, x2) = (ports.out_x[i], ports.in_x[i]);
        let (out, into) = (start.row + 1, end.row);
        let y1 = channel_tops[out] + CLEAR + LANE * used[i].0;
        let y2 = channel_tops[into] + CLEAR + LANE * used[i].1;
        let mut points = vec![(x1, row_tops[start.row] + row_heights[start.row]), (x1, y1)];
        if out != into {
            let x = gutters.next((x1, x2), (y1.min(y2), y1.max(y2)));
            points.extend([(x, y1), (x, y2)]);
        }
        points.extend([(x2, y2), (x2, row_tops[end.row])]);
        Routed {
            from: items[from].id.clone(),
            to: items[to].id.clone(),
            points: points.into_iter().map(|(x, y)| Point { x, y }).collect(),
        }
    });
    let arrows = routes.collect();
    let boxes = items.iter().zip(&cells).zip(text);
    Sheet {
        width: WIDTH,
        height: y,
        boxes: boxes
            .map(|((item, cell), (name, small))| Placed {
                id: item.id.clone(),
                x: column_x(cell.column),
                y: row_tops[cell.row],
                width: BOX_WIDTH,
                height: row_heights[cell.row],
                name,
                small,
            })
            .collect(),
        arrows,
    }
}

fn column_x(column: usize) -> i32 {
    if column == 0 {
        SIDE
    } else {
        WIDTH - SIDE - BOX_WIDTH
    }
}

/// A count as a length. Every count here is of boxes, lines or arrows on
/// one picture, so it always fits.
fn units(n: usize) -> i32 {
    i32::try_from(n).unwrap_or(i32::MAX / 1_000)
}

/// Rows by [`depths`], two boxes to a row, each near the boxes that call it.
/// Boxes with no arrow come last.
fn grid(count: usize, arrows: &[(usize, usize)]) -> Vec<Cell> {
    let depths = depths(count, arrows);
    let lone = |i: usize| !arrows.iter().any(|&(from, to)| from == i || to == i);
    let deepest = depths.iter().copied().max().unwrap_or(0);
    let mut layers: Vec<Vec<usize>> = (0..=deepest)
        .map(|d| (0..count).filter(|&i| depths[i] == d && !lone(i)).collect())
        .collect();
    layers.push((0..count).filter(|&i| lone(i)).collect());

    let mut cells: Vec<Option<Cell>> = vec![None; count];
    let mut row = 0;
    for mut layer in layers {
        // Twice the mean column of a box's callers: 0 left, 2 right.
        let lean = |i: usize, cells: &[Option<Cell>]| {
            let callers = arrows.iter().filter(|&&(_, to)| to == i);
            let columns: Vec<usize> = callers
                .filter_map(|&(from, _)| cells[from].map(|c| c.column))
                .collect();
            (2 * columns.iter().sum::<usize>())
                .checked_div(columns.len())
                .unwrap_or(1)
        };
        layer.sort_by_key(|&i| lean(i, &cells));
        for pair in layer.chunks(COLUMNS) {
            let alone_right = pair.len() == 1 && lean(pair[0], &cells) == 2;
            for (column, &i) in pair.iter().enumerate() {
                let column = if alone_right { 1 } else { column };
                cells[i] = Some(Cell { row, column });
            }
            row += 1;
        }
    }
    cells
        .into_iter()
        .map(|c| c.unwrap_or(Cell { row: 0, column: 0 }))
        .collect()
}

/// How far down each box goes: one below the lowest box that calls it. In a
/// circle of calls, the arrow that closes the circle doesn't count.
fn depths(count: usize, arrows: &[(usize, usize)]) -> Vec<usize> {
    #[derive(Clone, Copy, PartialEq)]
    enum Mark {
        New,
        Open,
        Done,
    }
    fn visit(
        at: usize,
        arrows: &[(usize, usize)],
        marks: &mut [Mark],
        kept: &mut Vec<(usize, usize)>,
        order: &mut Vec<usize>,
    ) {
        marks[at] = Mark::Open;
        for &(from, to) in arrows.iter().filter(|a| a.0 == at) {
            if marks[to] != Mark::Open {
                kept.push((from, to));
            }
            if marks[to] == Mark::New {
                visit(to, arrows, marks, kept, order);
            }
        }
        marks[at] = Mark::Done;
        order.push(at);
    }
    let mut marks = vec![Mark::New; count];
    let (mut kept, mut order) = (Vec::new(), Vec::new());
    // Boxes nothing calls first, so a circle is entered from outside it.
    let called = |i: &usize| arrows.iter().any(|&(_, to)| to == *i);
    let (inner, tops): (Vec<usize>, Vec<usize>) = (0..count).partition(called);
    for i in tops.into_iter().chain(inner) {
        if marks[i] == Mark::New {
            visit(i, arrows, &mut marks, &mut kept, &mut order);
        }
    }
    let mut depths = vec![0; count];
    for &at in order.iter().rev() {
        for &(_, to) in kept.iter().filter(|a| a.0 == at) {
            depths[to] = depths[to].max(depths[at] + 1);
        }
    }
    depths
}

/// Where each arrow leaves its caller and enters what it calls. Arrows out of
/// a box and into the box below it are spread out together, so an arrow that
/// leaves never runs into one that arrives and reads as a call nobody makes.
struct Ports {
    out_x: Vec<i32>,
    in_x: Vec<i32>,
}

impl Ports {
    fn new(cells: &[Cell], arrows: &[(usize, usize)]) -> Self {
        let mut ports = Self {
            out_x: vec![0; arrows.len()],
            in_x: vec![0; arrows.len()],
        };
        let rows = cells.iter().map(|c| c.row + 1).max().unwrap_or(0);
        for channel in 0..=rows {
            for column in 0..COLUMNS {
                ports.spread(cells, arrows, channel, column);
            }
        }
        ports
    }

    /// Sets every port between the box above `channel` and the one below it.
    fn spread(&mut self, cells: &[Cell], arrows: &[(usize, usize)], channel: usize, column: usize) {
        // Each arrow here, and the column its other end is in. One straight
        // down from box to box is here once, so it stays straight.
        let mut here: Vec<(usize, usize)> = Vec::new();
        let leaves = |i: usize| {
            let from = cells[arrows[i].0];
            from.row + 1 == channel && from.column == column
        };
        let arrives = |i: usize| {
            let to = cells[arrows[i].1];
            to.row == channel && to.column == column
        };
        for (i, &(from, to)) in arrows.iter().enumerate() {
            if leaves(i) {
                here.push((cells[to].column, i));
            } else if arrives(i) {
                here.push((cells[from].column, i));
            }
        }
        here.sort_unstable();
        let gaps = units(here.len()) + 1;
        for (n, &(_, i)) in here.iter().enumerate() {
            let x = column_x(column) + BOX_WIDTH * (units(n) + 1) / gaps;
            if leaves(i) {
                self.out_x[i] = x;
            }
            if arrives(i) {
                self.in_x[i] = x;
            }
        }
    }
}

/// The spaces left of, between and right of the two columns: the x of each
/// arrow already going down one, and the heights it runs between.
#[derive(Default)]
struct Gutters(Vec<(i32, i32, i32)>);

impl Gutters {
    /// The x of the next arrow between `x1` and `x2`, on a free lane of the
    /// gutter that makes it shortest. With no lane free it shares the one
    /// with the fewest arrows beside it.
    fn next(&mut self, (x1, x2): (i32, i32), (top, bottom): (i32, i32)) -> i32 {
        /// Each gutter's lanes, middle first. The one between the columns is
        /// twice as wide.
        const LANES: [(i32, &[i32]); 3] = [
            (WIDTH / 2, &[0, 1, -1, 2, -2]),
            (SIDE / 2, &[0, 1]),
            (WIDTH - SIDE / 2, &[0, -1]),
        ];
        let lanes = LANES.iter().flat_map(|&(middle, lanes)| {
            let far = (x1 - middle).abs() + (x2 - middle).abs();
            lanes.iter().map(move |lane| (far, middle + lane * LANE))
        });
        // Arrows on the lane at `x` that run beside this one or end within
        // `near` of it: end to end, two arrows look like one.
        let beside = |x: i32, near: i32| {
            let shares =
                |a: &&(i32, i32, i32)| a.0 == x && a.1 <= bottom + near && top <= a.2 + near;
            self.0.iter().filter(shares).count()
        };
        let best = lanes.min_by_key(|&(far, x)| (beside(x, 0), beside(x, 3 * CLEAR), far));
        let x = best.map_or(WIDTH / 2, |(_, x)| x);
        self.0.push((x, top, bottom));
        x
    }
}

/// `text` on lines of at most `most` characters, broken after a space,
/// `-`, `_` or `/` where it can be.
fn wrap(text: &str, most: usize) -> Vec<String> {
    let mut lines = Vec::new();
    let mut line = String::new();
    for piece in text.split_inclusive([' ', '-', '_', '/']) {
        let room = most.saturating_sub(line.chars().count());
        if piece.trim_end().chars().count() > room && !line.is_empty() {
            lines.push(std::mem::take(&mut line));
        }
        for c in piece.chars() {
            if line.chars().count() == most && c != ' ' {
                lines.push(std::mem::take(&mut line));
            }
            line.push(c);
        }
    }
    lines.push(line);
    let trimmed = lines.iter().map(|l| l.trim().to_owned());
    trimmed.filter(|l| !l.is_empty()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn items(n: usize) -> Vec<Item> {
        let item = |i| Item {
            id: format!("b{i}"),
            name: format!("part number {i}"),
            small: vec!["Durable Object · Cloudflare".to_owned()],
        };
        (0..n).map(item).collect()
    }

    /// What must hold for any picture.
    fn check(sheet: &Sheet) {
        assert!(sheet.boxes.len() <= MOST_BOXES);
        let find = |id: &str| {
            let found = sheet.boxes.iter().find(|b| b.id == id);
            found.unwrap_or_else(|| panic!("no box {id}"))
        };
        for (i, a) in sheet.boxes.iter().enumerate() {
            assert!(a.x >= 0 && a.x + a.width <= sheet.width);
            assert!(a.y >= 0 && a.y + a.height <= sheet.height);
            for b in &sheet.boxes[i + 1..] {
                let apart = a.x + a.width <= b.x
                    || b.x + b.width <= a.x
                    || a.y + a.height <= b.y
                    || b.y + b.height <= a.y;
                assert!(apart, "{} covers {}", a.id, b.id);
            }
        }
        for arrow in &sheet.arrows {
            let (from, to) = (find(&arrow.from), find(&arrow.to));
            let (first, last) = (arrow.points[0], arrow.points[arrow.points.len() - 1]);
            assert_eq!(first.y, from.y + from.height, "leaves the bottom");
            assert_eq!(last.y, to.y, "enters the top");
            for pair in arrow.points.windows(2) {
                let (p, q) = (pair[0], pair[1]);
                assert!(p.x == q.x || p.y == q.y, "straight along one axis");
                for b in &sheet.boxes {
                    let inside = p.x.max(q.x) > b.x
                        && p.x.min(q.x) < b.x + b.width
                        && p.y.max(q.y) > b.y
                        && p.y.min(q.y) < b.y + b.height;
                    assert!(!inside, "{} to {} crosses {}", from.id, to.id, b.id);
                }
            }
        }
    }

    /// Two arrows may cross, but one drawn along another reads as a call
    /// nobody makes.
    fn check_no_arrow_runs_along_another(sheet: &Sheet) {
        let lines = |a: &Routed| -> Vec<(Point, Point)> {
            a.points.windows(2).map(|p| (p[0], p[1])).collect()
        };
        let over = |a: i32, b: i32, c: i32, d: i32| a.max(b).min(c.max(d)) > a.min(b).max(c.min(d));
        for (i, a) in sheet.arrows.iter().enumerate() {
            for b in &sheet.arrows[i + 1..] {
                for (p, q) in lines(a) {
                    for (r, s) in lines(b) {
                        let down = p.x == q.x && r.x == s.x && p.x == r.x;
                        let along = p.y == q.y && r.y == s.y && p.y == r.y;
                        let shared = (down && over(p.y, q.y, r.y, s.y))
                            || (along && over(p.x, q.x, r.x, s.x));
                        let names = [&a.from, &a.to, &b.from, &b.to];
                        assert!(!shared, "{names:?} share a line");
                    }
                }
            }
        }
    }

    #[test]
    fn an_arrow_out_never_joins_the_arrow_into_the_box_below() {
        // The dev plane on 2026-12-24: pane (1) sits above secrets (3) and
        // doesn't call it.
        let arrows = [(0, 2), (0, 3), (1, 4), (3, 0)];
        let s = &sheets(&items(5), &arrows)[0];
        check(s);
        check_no_arrow_runs_along_another(s);
    }

    #[test]
    fn a_busy_picture_keeps_its_arrows_apart() {
        let arrows = [
            (0, 1),
            (0, 2),
            (0, 3),
            (1, 4),
            (2, 4),
            (3, 5),
            (4, 6),
            (5, 0),
            (6, 1),
        ];
        let s = &sheets(&items(7), &arrows)[0];
        check(s);
        check_no_arrow_runs_along_another(s);
    }

    fn y_of(sheet: &Sheet, id: &str) -> i32 {
        let found = sheet.boxes.iter().find(|b| b.id == id);
        found.map_or(-1, |b| b.y)
    }

    #[test]
    fn callers_sit_above_what_they_call() {
        let found = sheets(&items(5), &[(0, 1), (1, 2), (0, 2), (3, 2)]);
        assert_eq!(found.len(), 1);
        let s = &found[0];
        check(s);
        assert!(y_of(s, "b0") < y_of(s, "b1"));
        assert!(y_of(s, "b1") < y_of(s, "b2"));
        assert!(y_of(s, "b2") < y_of(s, "b4"), "a lone box is last");
        assert_eq!(s.arrows.len(), 4);
    }

    #[test]
    fn a_circle_of_calls_still_has_every_arrow() {
        let found = sheets(&items(4), &[(0, 1), (1, 2), (2, 1), (2, 0), (3, 0)]);
        check(&found[0]);
        assert_eq!(found[0].arrows.len(), 5);
        assert!(y_of(&found[0], "b3") < y_of(&found[0], "b0"));
    }

    #[test]
    fn a_full_picture_of_calls_holds_together() {
        let all: Vec<(usize, usize)> = (0..MOST_BOXES)
            .flat_map(|a| (0..MOST_BOXES).map(move |b| (a, b)))
            .filter(|&(a, b)| a != b && (a * 7 + b * 3) % 5 == 0)
            .collect();
        let found = sheets(&items(MOST_BOXES), &all);
        check(&found[0]);
        assert_eq!(found, sheets(&items(MOST_BOXES), &all), "always the same");
    }

    #[test]
    fn a_level_over_the_limit_is_split_with_connected_boxes_together() {
        let found = sheets(&items(20), &[(0, 19), (19, 18), (1, 2)]);
        assert_eq!(found.len(), 2);
        found.iter().for_each(check);
        assert_eq!(found.iter().map(|s| s.boxes.len()).sum::<usize>(), 20);
        assert_eq!(found[0].arrows.len(), 3);

        // One connected group too big for a picture loses only the arrow
        // between its two.
        let chain: Vec<(usize, usize)> = (0..19).map(|i| (i, i + 1)).collect();
        let found = sheets(&items(20), &chain);
        found.iter().for_each(check);
        assert_eq!(found.iter().map(|s| s.arrows.len()).sum::<usize>(), 18);
    }

    #[test]
    fn nothing_makes_an_empty_picture() {
        let found = sheets(&[], &[]);
        assert_eq!(found.len(), 1);
        assert!(found[0].boxes.is_empty());
    }

    #[test]
    fn names_wrap_where_they_can() {
        assert_eq!(wrap("forge-merger", 16), ["forge-merger"]);
        assert_eq!(
            wrap("controlled-chaos-api", 16),
            ["controlled-", "chaos-api"]
        );
        assert_eq!(
            wrap("Live Worker for scores", 11),
            ["Live Worker", "for scores"]
        );
        assert_eq!(wrap("abcdefghij", 4), ["abcd", "efgh", "ij"]);
        assert_eq!(wrap("", 4), Vec::<String>::new());
    }
}
