//! Step 1: one division's table. For each way its teams can do against the
//! rest of the conference, the chances of who wins the division and who else
//! is at or above a given record.
//!
//! "The team" is the one we work out seeds for. It is one of this division's
//! teams in [`Block::own`] and a team of another division in the other two
//! tables.

use super::league::{Games, Odds};
use super::matrix::add_scaled;
use super::parallel::each;
use super::{MOST_OUTSIDE, WINS, digits, wins_at};
use bear_down_core::Team;

/// How many games a team can win against the other divisions of its
/// conference: 0 to 6, four against one division and one against each of
/// the other two.
const EACH: usize = 7;

/// Every way four teams can do there.
pub const WAYS: usize = EACH.pow(4);

/// What one more win by each of the four teams adds to a place in
/// [`Table`].
pub const STEP: [usize; 4] = [EACH.pow(3), EACH.pow(2), EACH, 1];

/// What a division can do to the team, seen from outside it:
///
/// - 0, 1: its winner is behind the team, or ahead.
/// - 2, 3, 4: that many of its other teams, less 2, are ahead of the team.
///   More than two leaves the team without a wild card and isn't kept.
pub const VIEWS: usize = 5;

/// One entry of a [`Table`]: the four teams' wins in the other divisions
/// are given.
#[derive(Default)]
pub struct Block {
    /// `[place][lost][wins][view][outside]`: the team is in a division that
    /// plays only `place`'s team here, and lost to it if `lost` is 1. It
    /// ends on `wins`, `outside` of them against the other conference.
    against: Vec<f64>,
    /// `[beaten][wins][view]`: the team played all four, and beat the ones in
    /// the set `beaten`.
    paired: Vec<f64>,
    /// `[place][wins][outside][position]`: the team is `place`'s, and comes
    /// in at `position`.
    own: Vec<f64>,
}

impl Block {
    /// Adds `times` of `other`.
    fn add(&mut self, other: &Block, times: f64) {
        let parts = [
            (&mut self.against, &other.against),
            (&mut self.paired, &other.paired),
            (&mut self.own, &other.own),
        ];
        for (sum, more) in parts {
            sum.resize(more.len(), 0.0);
            add_scaled(sum, times, more);
        }
    }

    /// The five views for one `outside`, `MOST_OUTSIDE + 1` numbers apart.
    pub fn against(&self, place: usize, lost: usize, wins: usize) -> &[f64] {
        let size = WINS * VIEWS * OUTSIDE;
        let start = (place * 2 + lost) * size + wins * VIEWS * OUTSIDE;
        &self.against[start..start + VIEWS * OUTSIDE]
    }

    pub fn paired(&self, beaten: usize, wins: usize) -> &[f64] {
        let start = (beaten * WINS + wins) * VIEWS;
        &self.paired[start..start + VIEWS]
    }

    pub fn own(&self, place: usize, wins: usize, outside: usize) -> &[f64] {
        let start = ((place * WINS + wins) * OUTSIDE + outside) * 4;
        &self.own[start..start + 4]
    }
}

const OUTSIDE: usize = MOST_OUTSIDE + 1;

/// The blocks, by the four teams' wins in the other divisions. `None` where
/// the results so far rule them out.
pub struct Table(Vec<Option<Block>>);

/// A team of a division, and the finishes a table keeps of it: those where
/// it ends on the team's wins plus `from` to plus `to`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Kept {
    pub place: usize,
    pub from: isize,
    pub to: isize,
}

impl Kept {
    /// Whether ending on `ends` wins is kept when the team has `wins`.
    fn allows(&self, ends: usize, wins: usize) -> bool {
        let from = wins.checked_add_signed(self.from);
        let to = wins.checked_add_signed(self.to);
        from.is_none_or(|from| from <= ends) && to.is_some_and(|to| ends <= to)
    }
}

impl Table {
    pub fn new(teams: [Team; 4], games: &Games) -> Self {
        Table::kept(teams, games, &[])
    }

    /// This table less `other`, number by number. Every sum is a straight
    /// line in each game's chance, so the difference of two tables is the
    /// table of the difference.
    pub fn less(mut self, other: &Table) -> Table {
        for (block, other) in self.0.iter_mut().zip(&other.0) {
            if let Some(other) = other {
                block.get_or_insert_default().add(other, -1.0);
            }
        }
        self
    }

    /// The table of the finishes that every one of `kept` allows.
    pub fn kept(teams: [Team; 4], games: &Games, kept: &[Kept]) -> Self {
        let outside = teams
            .map(|team| wins_in(games.odds(team, |other| other.conference() != team.conference())));
        let mut place = 0..4;
        let levels = outside.map(|chances| {
            let place = place.next();
            let kept = kept.iter().find(|kept| Some(kept.place) == place);
            Levels::new(&chances, kept)
        });
        let reach = teams.map(|team| {
            let mut range = (0, 0);
            for odds in games.odds(team, |other| {
                other.conference() == team.conference() && other.division() != team.division()
            }) {
                range.0 += usize::from(odds.loss == 0.0);
                range.1 += usize::from(odds.win != 0.0);
            }
            range
        });
        let patterns = patterns(&splits(teams, games));
        Table(each(WAYS, |way| {
            let elsewhere = digits(way, [EACH; 4]);
            elsewhere
                .iter()
                .zip(reach)
                .all(|(&wins, (least, most))| (least..=most).contains(&wins))
                .then(|| Builder::new(elsewhere, &levels).build(&patterns))
        }))
    }

    pub fn at(&self, way: usize) -> Option<&Block> {
        self.0[way].as_ref()
    }
}

/// The chance of each number of wins in some games.
fn wins_in(games: impl Iterator<Item = Odds>) -> [f64; OUTSIDE] {
    let mut chances = [0.0; OUTSIDE];
    chances[0] = 1.0;
    for odds in games {
        for wins in (0..OUTSIDE).rev() {
            let one_less = if wins > 0 { chances[wins - 1] } else { 0.0 };
            chances[wins] = chances[wins] * odds.loss + one_less * odds.win;
        }
    }
    chances
}

/// One way the six pairs of teams can split their two games each.
struct Split {
    /// `[a][b]`: a's wins over b.
    over: [[usize; 4]; 4],
    /// Each team's wins in the division.
    wins: [usize; 4],
    chance: f64,
}

/// Every split that can still happen, those with the same wins together.
fn splits(teams: [Team; 4], games: &Games) -> Vec<Split> {
    const PAIRS: [(usize, usize); 6] = [(0, 1), (0, 2), (0, 3), (1, 2), (1, 3), (2, 3)];
    let chances = PAIRS.map(|(a, b)| wins_in(games.odds(teams[a], |other| other == teams[b])));
    let mut splits: Vec<Split> = (0..3_usize.pow(6))
        .map(|mut code| {
            let mut split = Split {
                over: [[0; 4]; 4],
                wins: [0; 4],
                chance: 1.0,
            };
            for ((a, b), chances) in PAIRS.into_iter().zip(&chances) {
                let won = code % 3;
                code /= 3;
                split.chance *= chances[won];
                split.over[a][b] = won;
                split.over[b][a] = 2 - won;
                split.wins[a] += won;
                split.wins[b] += 2 - won;
            }
            split
        })
        .filter(|split| split.chance != 0.0)
        .collect();
    splits.sort_by_key(|split| split.wins);
    splits
}

/// A team's chances of ending level with, above and below a record.
#[derive(Clone, Copy, Default)]
struct Level {
    level: f64,
    above: f64,
    below: f64,
}

/// `[conference wins][record]` for one team.
struct Levels(Vec<[Level; WINS]>);

impl Levels {
    /// `outside`: the chance of each number of wins against the other
    /// conference. Only the finishes that `kept` allows count.
    fn new(outside: &[f64; OUTSIDE], kept: Option<&Kept>) -> Self {
        // Six division games and six more in the conference.
        Levels(
            (0..=12)
                .map(|conference| {
                    std::array::from_fn(|wins| {
                        let mut level = Level::default();
                        for (more, chance) in outside.iter().enumerate() {
                            let ends = conference + more;
                            if kept.is_some_and(|kept| !kept.allows(ends, wins_at(wins))) {
                                continue;
                            }
                            match ends.cmp(&wins_at(wins)) {
                                std::cmp::Ordering::Equal => level.level += chance,
                                std::cmp::Ordering::Greater => level.above += chance,
                                std::cmp::Ordering::Less => level.below += chance,
                            }
                        }
                        level
                    })
                })
                .collect(),
        )
    }
}

/// An order of the teams that end level with the team, best first, and its
/// chance.
struct Order {
    teams: Vec<usize>,
    chance: f64,
}

/// Every order the short rules can put `left` in: head to head, division
/// record, conference record, then a coin toss, starting again for the next
/// place. `done` are the places already given out.
fn orders(
    left: &[usize],
    split: &Split,
    elsewhere: &[usize; 4],
    done: &Order,
    found: &mut Vec<Order>,
) {
    if left.is_empty() {
        match found.iter_mut().find(|order| order.teams == done.teams) {
            Some(order) => order.chance += done.chance,
            None => found.push(Order {
                teams: done.teams.clone(),
                chance: done.chance,
            }),
        }
        return;
    }
    let tied = tied_first(left, split, elsewhere);
    let share = 1.0 / f64::from(u8::try_from(tied.len()).unwrap_or(u8::MAX));
    for &first in &tied {
        let rest: Vec<usize> = left.iter().copied().filter(|&team| team != first).collect();
        let mut teams = done.teams.clone();
        teams.push(first);
        let chance = done.chance * share;
        orders(&rest, split, elsewhere, &Order { teams, chance }, found);
    }
}

/// The teams that only a coin toss can separate for first place of `group`.
fn tied_first(group: &[usize], split: &Split, elsewhere: &[usize; 4]) -> Vec<usize> {
    let mut group = group.to_vec();
    loop {
        let before = group.clone();
        let steps: [&dyn Fn(usize) -> usize; 3] = [
            &|team| before.iter().map(|&other| split.over[team][other]).sum(),
            &|team| split.wins[team],
            &|team| elsewhere[team],
        ];
        for step in steps {
            let best = before.iter().map(|&team| step(team)).max();
            group.retain(|&team| Some(step(team)) == best);
            // A team dropped out, so the rest start again.
            if group.len() < before.len() {
                break;
            }
        }
        if group.len() == before.len() {
            return group;
        }
    }
}

/// The splits that give the four teams the same division wins.
struct Pattern {
    wins: [usize; 4],
    /// `[code of the ranks elsewhere][level teams]`: every order of the level
    /// teams. Empty for a code that no ranks have.
    orders: Vec<Vec<Vec<Order>>>,
}

/// The teams' wins elsewhere as ranks from 0, the same for equal wins. The
/// orders depend on nothing more: conference record is only read between
/// teams with the same division wins.
fn ranks(elsewhere: [usize; 4]) -> [usize; 4] {
    elsewhere.map(|wins| {
        let mut fewer: Vec<usize> = elsewhere.into_iter().filter(|&w| w < wins).collect();
        fewer.sort_unstable();
        fewer.dedup();
        fewer.len()
    })
}

fn code(ranks: [usize; 4]) -> usize {
    ranks.iter().fold(0, |code, rank| code * 4 + rank)
}

fn patterns(splits: &[Split]) -> Vec<Pattern> {
    let alike: Vec<&[Split]> = splits.chunk_by(|a, b| a.wins == b.wins).collect();
    each(alike.len(), |at| Pattern {
        wins: alike[at][0].wins,
        orders: (0..4_usize.pow(4))
            .map(|code| {
                let elsewhere = digits(code, [4; 4]);
                if ranks(elsewhere) != elsewhere {
                    return Vec::new();
                }
                (0..16)
                    .map(|level| level_orders(level, alike[at], &elsewhere))
                    .collect()
            })
            .collect(),
    })
}

/// Every order of the teams in the set `level`, over some splits.
fn level_orders(level: usize, splits: &[Split], elsewhere: &[usize; 4]) -> Vec<Order> {
    let teams: Vec<usize> = (0..4).filter(|place| level >> place & 1 == 1).collect();
    let mut found = Vec::new();
    for split in splits {
        let done = Order {
            teams: Vec::new(),
            chance: split.chance,
        };
        orders(&teams, split, elsewhere, &done, &mut found);
    }
    found
}

/// `[view][outside]`.
type Views = [[f64; OUTSIDE]; VIEWS];

/// Adds up one [`Block`].
struct Builder<'a> {
    elsewhere: [usize; 4],
    levels: &'a [Levels; 4],
    /// What holds whoever won the one game between the team and a team here.
    common: Vec<Views>,
    /// `[place][lost][wins]`: what that game changes.
    change: Vec<Views>,
    /// `[level teams][beaten level teams][wins][view]`.
    paired: Vec<[f64; VIEWS]>,
    own: Vec<f64>,
}

/// Some teams of the division that end level on `wins`, in one order, with
/// the chance of each number of teams above them.
struct Finish<'a> {
    wins: usize,
    above: [f64; 5],
    order: &'a [usize],
}

impl<'a> Builder<'a> {
    fn new(elsewhere: [usize; 4], levels: &'a [Levels; 4]) -> Self {
        Builder {
            elsewhere,
            levels,
            common: vec![[[0.0; OUTSIDE]; VIEWS]; WINS],
            change: vec![[[0.0; OUTSIDE]; VIEWS]; 8 * WINS],
            paired: vec![[0.0; VIEWS]; 16 * 16 * WINS],
            own: vec![0.0; 4 * WINS * OUTSIDE * 4],
        }
    }

    fn build(mut self, patterns: &[Pattern]) -> Block {
        let ranks = ranks(self.elsewhere);
        for pattern in patterns {
            let conference: [usize; 4] =
                std::array::from_fn(|place| pattern.wins[place] + self.elsewhere[place]);
            let orders = &pattern.orders[code(ranks)];
            for (level, orders) in orders.iter().enumerate() {
                self.add_level(level, orders, &conference);
            }
        }
        self.finish()
    }

    /// Every finish with just the teams of the set `level` on the team's
    /// record.
    fn add_level(&mut self, level: usize, orders: &[Order], conference: &[usize; 4]) {
        let (teams, others): (Vec<usize>, Vec<usize>) =
            (0..4).partition(|place| level >> place & 1 == 1);
        for wins in 0..WINS {
            let at = |place: usize| self.levels[place].0[conference[place]][wins];
            let chance: f64 = teams.iter().map(|&place| at(place).level).product();
            if chance == 0.0 {
                continue;
            }
            // How many of the others end above it.
            let mut above = [0.0; 5];
            above[0] = chance;
            for &place in &others {
                let stands = at(place);
                for count in (0..above.len()).rev() {
                    let one_less = if count > 0 { above[count - 1] } else { 0.0 };
                    above[count] = above[count] * stands.below + one_less * stands.above;
                }
            }

            for order in orders {
                let finish = Finish {
                    wins,
                    above: above.map(|chance| chance * order.chance),
                    order: &order.teams,
                };
                self.add_against(&finish, conference);
                self.add_paired(&finish, level);
                self.add_own(&finish, conference);
            }
        }
    }

    fn add_against(&mut self, finish: &Finish<'_>, conference: &[usize; 4]) {
        // The chance that each level team is ahead of the team when they
        // didn't meet: conference record, then a coin toss.
        let mut ahead = [[0.0; OUTSIDE]; 4];
        for &place in finish.order {
            for (outside, ahead) in ahead[place].iter_mut().enumerate() {
                *ahead = match (conference[place] + outside).cmp(&wins_at(finish.wins)) {
                    std::cmp::Ordering::Greater => 1.0,
                    std::cmp::Ordering::Equal => 0.5,
                    std::cmp::Ordering::Less => 0.0,
                };
            }
        }
        let usual = views(finish, &ahead);
        add(&mut self.common[finish.wins], &usual, 1.0);
        for &place in finish.order {
            for (lost, certain) in [0.0, 1.0].into_iter().enumerate() {
                let mut ahead = ahead;
                ahead[place] = [certain; OUTSIDE];
                let change = &mut self.change[(place * 2 + lost) * WINS + finish.wins];
                add(change, &views(finish, &ahead), 1.0);
                add(change, &usual, -1.0);
            }
        }
    }

    fn add_paired(&mut self, finish: &Finish<'_>, level: usize) {
        for beaten in (0..16).filter(|beaten| beaten & !level == 0) {
            let ahead =
                std::array::from_fn(|place| [f64::from(u8::from(beaten >> place & 1 == 0))]);
            let sum = &mut self.paired[(level * 16 + beaten) * WINS + finish.wins];
            for (sum, [value]) in sum.iter_mut().zip(views(finish, &ahead)) {
                *sum += value;
            }
        }
    }

    fn add_own(&mut self, finish: &Finish<'_>, conference: &[usize; 4]) {
        for (behind, &place) in finish.order.iter().enumerate() {
            let outside = wins_at(finish.wins) - conference[place];
            let start = ((place * WINS + finish.wins) * OUTSIDE + outside) * 4;
            let positions = &mut self.own[start + behind..start + 4];
            for (position, chance) in positions.iter_mut().zip(finish.above) {
                *position += chance;
            }
        }
    }

    fn finish(self) -> Block {
        let mut against = Vec::with_capacity(8 * WINS * VIEWS * OUTSIDE);
        for (index, change) in self.change.iter().enumerate() {
            let mut views = self.common[index % WINS];
            add(&mut views, change, 1.0);
            against.extend(views.iter().flatten());
        }
        let mut paired = Vec::with_capacity(16 * WINS * VIEWS);
        for beaten in 0..16 {
            for wins in 0..WINS {
                let mut views = [0.0; VIEWS];
                for level in 0..16 {
                    let part = &self.paired[(level * 16 + (beaten & level)) * WINS + wins];
                    for (sum, value) in views.iter_mut().zip(part) {
                        *sum += value;
                    }
                }
                paired.extend(views);
            }
        }
        Block {
            against,
            paired,
            own: self.own,
        }
    }
}

fn add(sum: &mut Views, views: &Views, times: f64) {
    for (sum, value) in sum.iter_mut().flatten().zip(views.iter().flatten()) {
        *sum += times * value;
    }
}

/// What a finish looks like from another division, given the chance that
/// each level team is ahead of the team, by the team's wins outside the
/// conference.
///
/// A wild card spot goes to the best team left in each division, so a team
/// that is behind the team keeps the ones below it in its own division
/// behind too.
fn views<const N: usize>(finish: &Finish<'_>, ahead: &[[f64; N]; 4]) -> [[f64; N]; VIEWS] {
    let mut views = [[0.0; N]; VIEWS];
    let [none, some @ ..] = finish.above;
    // With nobody above them, the first of the level teams won the division.
    let others = match finish.order.split_first() {
        Some((&winner, others)) => {
            for (at, chance) in ahead[winner].iter().enumerate() {
                views[0][at] = none * (1.0 - chance);
                views[1][at] = none * chance;
            }
            others
        }
        None => {
            views[0] = [none; N];
            &[]
        }
    };
    add_wild_cards(&mut views, 0, none, others, ahead);
    let won: f64 = some.iter().sum();
    for view in &mut views[1] {
        *view += won;
    }
    for (already, chance) in some.into_iter().enumerate() {
        if chance != 0.0 {
            add_wild_cards(&mut views, already, chance, finish.order, ahead);
        }
    }
    views
}

/// Adds how many of `others`, on top of `already`, are ahead of the team.
fn add_wild_cards<const N: usize>(
    views: &mut [[f64; N]; VIEWS],
    already: usize,
    chance: f64,
    others: &[usize],
    ahead: &[[f64; N]; 4],
) {
    let Some(views) = views.get_mut(2 + already..) else {
        return;
    };
    let mut reached = [chance; N];
    for (at, view) in views.iter_mut().enumerate() {
        let Some(&place) = others.get(at) else {
            for (view, reached) in view.iter_mut().zip(reached) {
                *view += reached;
            }
            return;
        };
        for ((view, reached), ahead) in view.iter_mut().zip(&mut reached).zip(&ahead[place]) {
            *view += *reached * (1.0 - ahead);
            *reached *= ahead;
        }
    }
}
