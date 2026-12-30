//! The sum over every finish with equal positions added up once.
//!
//! The tree of [`crate::side::check`] goes through each order of results by
//! itself. Here the games are gone through in one fixed order, and two ways
//! to the same game that can't be told apart by anything that still counts
//! are one position: what is below it is added up once. What still counts is
//! written out by [`Merge::key`], and that function is trusted.
//!
//! Where only strength of victory and of schedule are left, the likeliest
//! ends are added up exactly first ([`level::total`]). An end not added up
//! yet has every tie that comes to strength open ([`level::rows`]), which
//! counts against the side. So stopping early can lose a side and never
//! makes a wrong one.

use bear_down_core::{Outcome, Team};
use rustc_hash::FxHashMap;

use crate::field::Field;
use crate::side::Work;
use crate::side::level;
use crate::side::odds::Odds;
use crate::side::position::{Position, RESULTS, Race};
use crate::side::sum::SURE;
use crate::side::total::Total;

/// What the merged sum comes to.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Merged {
    pub total: Total,
    /// Whether every end was added up exactly.
    pub exact: bool,
}

/// The sets of margins an end may take before the likeliest ends are known.
const FIRST: usize = 48;

/// How an end's swing can still rise for one side, at most, is its chance
/// times how far its two sides are from adding up to nothing. Adding up
/// stops once that is under one part in this many of a proven swing.
const NEAR: f64 = 4.0;

/// With more games than this of teams that can finish level with ours, there
/// are always too many positions: it isn't tried.
const MOST_GAMES: usize = 64;

const NONE: u32 = u32::MAX;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    /// What is below is known without going on.
    Known,
    /// The game at this place in the order is next.
    Split,
    /// No game of a team that can finish level is left.
    End,
}

struct Node {
    parent: u32,
    game: u32,
    outcome: Outcome,
    kids: [u32; 2],
    chance: f64,
}

/// What stays the same in every position.
struct Tables {
    /// Wins of each team over each other so far.
    beat: [[u8; 32]; 32],
    /// How often each team meets each other in the whole season.
    met: [[u8; 32]; 32],
    /// The teams that meet each team in the season, a bit for each.
    meets: [u32; 32],
    /// Each team's games left, without the one the sum is about.
    games: Vec<Vec<usize>>,
    /// The games left in the order they are gone through.
    order: Vec<usize>,
}

impl Tables {
    fn new(field: &Field, team: Team, game: usize) -> Tables {
        let teams: Vec<Team> = Team::all().collect();
        let mut beat = [[0_u8; 32]; 32];
        let mut met = [[0_u8; 32]; 32];
        for &one in &teams {
            for &other in &teams {
                let record = field.standings.record_against(one, other);
                beat[one.index()][other.index()] = small(record.wins);
                met[one.index()][other.index()] = small(record.games());
            }
        }
        let mut games = vec![Vec::new(); 32];
        for (index, left) in field.left.iter().enumerate() {
            met[left.home.index()][left.away.index()] += 1;
            met[left.away.index()][left.home.index()] += 1;
            if index != game {
                games[left.home.index()].push(index);
                games[left.away.index()].push(index);
            }
        }
        let mut meets = [0_u32; 32];
        for (one, row) in met.iter().enumerate() {
            for (other, &times) in row.iter().enumerate() {
                if times > 0 {
                    meets[other] |= 1 << one;
                }
            }
        }
        // Our team's games first, then those of the teams nearest to it in
        // the most wins they can still reach. Any order is right.
        let reach = |other: Team| {
            i64::from(field.points[other.index()]) + 2 * i64::from(field.games_left(other))
        };
        let mut near: Vec<Team> = team.conference().teams().collect();
        near.sort_by_key(|&other| {
            (
                other != team,
                (reach(other) - reach(team)).abs(),
                other.division() != team.division(),
                other.index(),
            )
        });
        let rank = |other: Team| {
            near.iter()
                .position(|&one| one == other)
                .unwrap_or(near.len())
        };
        let mut order: Vec<usize> = (0..field.left.len())
            .filter(|&index| index != game)
            .collect();
        order.sort_by_key(|&index| {
            let (home, away) = (rank(field.left[index].home), rank(field.left[index].away));
            (home.min(away), home.max(away), index)
        });
        Tables {
            beat,
            met,
            meets,
            games,
            order,
        }
    }
}

fn small(count: u32) -> u8 {
    u8::try_from(count).unwrap_or(u8::MAX)
}

/// Two numbers of 64 bits from the key of a position. Two different keys
/// with the same pair are less likely than one in 10^25 for ten million
/// positions.
fn hash(key: &[u32]) -> u128 {
    let (mut one, mut two) = (0x9E37_79B9_7F4A_7C15_u64, 0xC2B2_AE3D_27D4_EB4F_u64);
    for &word in key {
        one = (one ^ u64::from(word))
            .wrapping_mul(0x0000_0100_0000_01B3)
            .rotate_left(23);
        two = (two.rotate_left(29) ^ u64::from(word)).wrapping_mul(0xFF51_AFD7_ED55_8CCD);
    }
    one ^= one >> 31;
    two ^= two >> 29;
    (u128::from(one.wrapping_mul(0xC4CE_B9FE_1A85_EC53)) << 64) | u128::from(two)
}

struct Merge<'a> {
    position: Position<'a>,
    odds: &'a Odds,
    tables: Tables,
    /// The games given a result in `position`.
    given: Vec<usize>,
    nodes: Vec<Node>,
    /// What is below each node, once known.
    below: Vec<Total>,
    found: FxHashMap<u128, u32>,
    /// The nodes with each next place, and the ends last.
    layers: Vec<Vec<u32>>,
    key: Vec<u32>,
    /// Whether an end not added up yet gets the limit of theorem 5.
    limit: bool,
}

/// The sum for `team` over the game at `game`, or `None` when it has more
/// than `work.most` positions. The work after that stops there too, and the
/// ends not added up by then stay open, or with `work.limit` have the limit
/// on how often the game turns a tie on strength around
/// ([`level::turned`]).
pub(crate) fn total(
    field: &Field,
    odds: &Odds,
    team: Team,
    game: usize,
    work: Work,
) -> Option<Merged> {
    let most = work.most;
    let tables = Tables::new(field, team, game);
    let start = Position::new(field, team, game);
    let near = RESULTS
        .map(|outcome| start.race(outcome))
        .iter()
        .fold(0, |near, race| near | race.near);
    let live: Vec<Team> = start.list(near).chain([team]).collect();
    let counts = |&index: &usize| live.iter().any(|&one| field.left[index].has(one));
    if tables.order.iter().filter(|index| counts(index)).count() > MOST_GAMES {
        return None;
    }
    let layers = vec![Vec::new(); tables.order.len() + 1];
    let mut merge = Merge {
        position: start,
        odds,
        tables,
        given: Vec::new(),
        nodes: Vec::new(),
        below: Vec::new(),
        found: FxHashMap::default(),
        layers,
        key: Vec::new(),
        limit: work.limit,
    };
    merge.build(most)?;
    Some(merge.add_up(most))
}

impl Merge<'_> {
    /// Every position, each once, with its chance.
    fn build(&mut self, most: usize) -> Option<()> {
        let root = self.place(NONE, 0, Outcome::HomeWin, 0, 1.0);
        debug_assert_eq!(root, 0);
        for place in 0..self.tables.order.len() {
            let layer = std::mem::take(&mut self.layers[place]);
            let game = self.tables.order[place];
            for &node in &layer {
                self.load(node);
                let chance = self.nodes[node as usize].chance;
                #[allow(clippy::cast_precision_loss)]
                let home = self.odds.home[game].low as f64 / SURE as f64;
                for (side, outcome) in RESULTS.into_iter().enumerate() {
                    let part = if side == 0 { home } else { 1.0 - home };
                    self.position.give(game, outcome);
                    let kid = self.place(node, game, outcome, place + 1, chance * part);
                    self.position.take_back(game);
                    self.nodes[node as usize].kids[side] = kid;
                }
                if self.nodes.len() > most {
                    return None;
                }
            }
            self.layers[place] = layer;
        }
        Some(())
    }

    /// The node of the position `self.position` is at, new or found.
    fn place(
        &mut self,
        parent: u32,
        game: usize,
        outcome: Outcome,
        from: usize,
        chance: f64,
    ) -> u32 {
        let (kind, next, known) = self.sort(from);
        let hash = hash(&self.key);
        if let Some(&node) = self.found.get(&hash) {
            self.nodes[node as usize].chance += chance;
            return node;
        }
        let node = u32::try_from(self.nodes.len()).unwrap_or(NONE);
        self.nodes.push(Node {
            parent,
            game: u32::try_from(game).unwrap_or(NONE),
            outcome,
            kids: [NONE; 2],
            chance,
        });
        self.below
            .push(known.unwrap_or_else(|| Total::same(&self.odds.worth)));
        self.found.insert(hash, node);
        if kind != Kind::Known {
            self.layers[next].push(node);
        }
        node
    }

    /// What kind of position this is, with its key in `self.key`.
    fn sort(&mut self, from: usize) -> (Kind, usize, Option<Total>) {
        let races = RESULTS.map(|outcome| self.position.race(outcome));
        let [home, away] = races.map(|race| race.seeds);
        self.key.clear();
        if home.0 == home.1 && away.0 == away.1 {
            self.key.extend([1, word(home.0), word(away.0)]);
            return (
                Kind::Known,
                0,
                Some(Total::of(&self.odds.worth, home, away)),
            );
        }
        if self.position.is_out_of_reach(races) {
            self.key.push(2);
            return (Kind::Known, 0, Some(Total::same(&self.odds.worth)));
        }
        let open = |race: &Race| {
            if race.seeds.0 == race.seeds.1 {
                0
            } else {
                race.near
            }
        };
        let near = open(&races[0]) | open(&races[1]);
        let live: Vec<Team> = self
            .position
            .list(near)
            .chain([self.position.team])
            .collect();
        let field = self.position.field;
        let last = self.tables.order.len();
        let next = (from..last).find(|&place| {
            let game = self.tables.order[place];
            self.position.is_open(game) && live.iter().any(|&team| field.left[game].has(team))
        });
        let next = next.unwrap_or(last);
        self.write(next, &races, &live);
        let kind = if next == last { Kind::End } else { Kind::Split };
        (kind, next, None)
    }

    /// Everything about the position that what is below it can read. Two
    /// positions with the same key have the same seeds, after either result
    /// of the game, in every way the games not gone through yet can end:
    ///
    /// - the place in the order: every game before it with a team that can
    ///   still finish level has its result, and no game after it has one;
    /// - the teams surely ahead and those that can finish level, after each
    ///   result of the game;
    /// - of each team that can finish level, and ours: its wins, those in
    ///   its division and its conference, those over each other such team,
    ///   and those over the other teams, added up for each set of such teams
    ///   that meet the same opponent (the common games of any tie);
    /// - of each that can still end level with another on conference record
    ///   (and division record in a division), so that a tie can come to
    ///   strength of victory: both strength sums so far, its wins over each
    ///   team that has a game without a result, and the wins so far of the
    ///   teams it still plays. And which games of the teams they meet were
    ///   left without a result.
    fn write(&mut self, next: usize, races: &[Race; 2], live: &[Team]) {
        let position = &self.position;
        let (field, tables) = (position.field, &self.tables);
        let asked = &field.left[position.game];
        let key = &mut self.key;
        key.extend([3, word(next)]);
        for race in races {
            key.push(u32::from(race.ahead) << 16 | u32::from(race.near));
            key.push(word(race.seeds.0) << 8 | word(race.seeds.1));
        }
        let mask = live
            .iter()
            .fold(0_u32, |mask, team| mask | 1 << team.index());
        let mut rows = Vec::with_capacity(live.len());
        for &team in live {
            let index = team.index();
            let mut won = tables.beat[index];
            let (mut conference, mut division) = (0, 0);
            let mut count = |other: Team| {
                if other.conference() == team.conference() {
                    conference += 1;
                }
                if other.division() == team.division() {
                    division += 1;
                }
            };
            for &game in &tables.games[index] {
                let other = field.left[game].opponent(team);
                match position.results[game] {
                    Some(result) if result == field.left[game].win(team) => {
                        won[other.index()] += 1;
                    }
                    Some(_) => {}
                    None => count(other),
                }
            }
            if asked.has(team) {
                count(asked.opponent(team));
            }
            let wins = |same: fn(Team, Team) -> bool| -> u32 {
                Team::all()
                    .filter(|&other| same(team, other))
                    .map(|other| u32::from(won[other.index()]))
                    .sum()
            };
            let in_conference = wins(|team, other| team.conference() == other.conference());
            let in_division = wins(|team, other| team.division() == other.division());
            key.extend([
                0xFFFF_0000 | word(index),
                position.least(team),
                in_conference << 8 | in_division,
            ]);
            key.extend(live.iter().map(|other| u32::from(won[other.index()])));
            // Wins over the others, by which of these teams meet them too.
            let mut common = [(0_u32, 0_u32); 32];
            let mut sets = 0;
            for other in 0..32 {
                let with = tables.meets[other] & mask & !(1 << index);
                if tables.met[index][other] == 0 || mask >> other & 1 == 1 || with == 0 {
                    continue;
                }
                match common[..sets].iter_mut().find(|set| set.0 == with) {
                    Some(set) => set.1 += u32::from(won[other]),
                    None => {
                        common[sets] = (with, u32::from(won[other]));
                        sets += 1;
                    }
                }
            }
            common[..sets].sort_unstable();
            key.extend(common[..sets].iter().flat_map(|&(with, wins)| [with, wins]));
            rows.push(Row {
                won,
                wins: (position.least(team), position.most(team) + 2),
                conference: (in_conference, in_conference + conference),
                division: (in_division, in_division + division),
            });
        }
        // Strength, for the teams a tie can still take that far.
        let overlap = |one: (u32, u32), other: (u32, u32)| one.0 <= other.1 && other.0 <= one.1;
        let can_tie = |one: usize, other: usize| {
            let (a, b) = (&rows[one], &rows[other]);
            overlap(a.wins, b.wins)
                && overlap(a.conference, b.conference)
                && (live[one].division() != live[other].division()
                    || overlap(a.division, b.division))
        };
        let strong: Vec<usize> = (0..live.len())
            .filter(|&one| (0..live.len()).any(|other| other != one && can_tie(one, other)))
            .collect();
        if strong.is_empty() {
            return;
        }
        let mut open = 1_u32 << asked.home.index() | 1 << asked.away.index();
        for team in Team::all() {
            if !position.is_fixed(team) {
                open |= 1 << team.index();
            }
        }
        let mut met = 0_u32;
        for &one in &strong {
            let index = live[one].index();
            let won = &rows[one].won;
            let (mut victory, mut schedule) = (0_u32, 0_u32);
            for other in Team::all() {
                let points = position.least(other);
                let at = other.index();
                victory += u32::from(won[at]) * points;
                schedule += u32::from(tables.met[index][at]) * points;
                if tables.met[index][at] > 0 {
                    met |= 1 << at;
                }
            }
            key.extend([0xFFFE_0000 | word(index), victory, schedule]);
            for (other, &wins) in won.iter().enumerate() {
                if wins > 0 && open >> other & 1 == 1 {
                    key.push(word(other) << 8 | u32::from(wins));
                }
            }
            key.push(0xFFFD_0000);
            let own = tables.games[index]
                .iter()
                .filter(|&&game| position.results[game].is_none());
            for &game in own {
                key.push(position.least(field.left[game].opponent(live[one])));
            }
            if asked.has(live[one]) {
                key.push(position.least(asked.opponent(live[one])));
            }
        }
        // Which earlier games of the teams they meet have no result: those
        // still move the sums.
        key.push(0xFFFC_0000);
        let mut bits = 0_u32;
        for (place, &game) in tables.order[..next].iter().enumerate() {
            let touches = met >> field.left[game].home.index() & 1 == 1
                || met >> field.left[game].away.index() & 1 == 1;
            if touches && position.results[game].is_none() {
                bits |= 1 << (place % 32);
            }
            if place % 32 == 31 || place + 1 == next {
                key.push(bits);
                bits = 0;
            }
        }
    }

    /// Puts `self.position` at `node`.
    fn load(&mut self, node: u32) {
        for game in self.given.drain(..) {
            self.position.take_back(game);
        }
        let mut at = node;
        while self.nodes[at as usize].parent != NONE {
            let step = &self.nodes[at as usize];
            let game = step.game as usize;
            self.position.give(game, step.outcome);
            self.given.push(game);
            at = step.parent;
        }
    }

    /// Adds the ends up, the likeliest first, and everything above them.
    fn add_up(&mut self, most: usize) -> Merged {
        let ends = self.layers.pop().unwrap_or_default();
        let mut work = self.nodes.len();
        // Each end once with a small allowance: most take a few sets.
        let mut rough: Vec<(f64, u32)> = Vec::new();
        for &end in &ends {
            self.load(end);
            let at = end as usize;
            match level::total(&mut self.position, self.odds, FIRST, true) {
                Some((total, sets)) => {
                    self.below[at] = total;
                    work += sets;
                }
                None => {
                    work += FIRST;
                    // Until it is added up: the limit on how often the game
                    // turns its ties around, or else its ties left open.
                    let limit = self.limit.then(|| level::turned(&self.position, self.odds));
                    let total = if let Some(Some((total, steps))) = limit {
                        work += steps;
                        total
                    } else if let Some(total) = level::rows(&self.position, self.odds) {
                        total
                    } else {
                        continue;
                    };
                    self.below[at] = total;
                    #[allow(clippy::cast_precision_loss)]
                    let loose = -(total.home.swing() + total.away.swing()) as f64;
                    rough.push((self.nodes[at].chance * loose.max(0.0), end));
                }
            }
        }
        let by_weight = |list: &mut Vec<(f64, u32)>| {
            list.sort_by(|one, other| other.0.total_cmp(&one.0).then(one.1.cmp(&other.1)));
        };
        by_weight(&mut rough);
        let mut open: f64 = rough.iter().map(|end| end.0).sum();
        // First strength of victory alone, which is far less work and leaves
        // only ties level on it open; then everything.
        let mut later: Vec<(f64, u32)> = Vec::new();
        let mut schedule = false;
        let mut done = 0;
        let mut round = work.max(1);
        loop {
            self.combine();
            let total = self.below[0];
            #[allow(clippy::cast_precision_loss)]
            let settled = total.cannot_matter()
                || total
                    .side()
                    .is_some_and(|(_, case)| open * NEAR <= case.swing() as f64);
            let exact = done == rough.len() && (schedule || later.is_empty());
            if exact || settled || work >= most {
                return Merged { total, exact };
            }
            // As much work again as all before, then look.
            round = round.saturating_mul(2);
            while work < round.min(most) {
                if done == rough.len() {
                    if schedule {
                        break;
                    }
                    schedule = true;
                    rough = std::mem::take(&mut later);
                    by_weight(&mut rough);
                    done = 0;
                    continue;
                }
                let (weight, end) = rough[done];
                self.load(end);
                let allowed = level::MOST_SETS.min(most.saturating_sub(work));
                let Some((total, sets)) =
                    level::total(&mut self.position, self.odds, allowed, schedule)
                else {
                    work = most;
                    break;
                };
                self.below[end as usize] = total;
                work += sets;
                open -= weight;
                done += 1;
                if !schedule {
                    #[allow(clippy::cast_precision_loss)]
                    let loose = -(total.home.swing() + total.away.swing()) as f64;
                    let weight = self.nodes[end as usize].chance * loose.max(0.0);
                    open += weight;
                    later.push((weight, end));
                }
            }
        }
    }

    /// What is below every node, from what is below the ends.
    fn combine(&mut self) {
        for place in (0..self.layers.len()).rev() {
            let game = self.tables.order[place];
            for &node in &self.layers[place] {
                let [home, away] = self.nodes[node as usize].kids;
                let after = [self.below[home as usize], self.below[away as usize]];
                self.below[node as usize] = Total::over(&after, self.odds.home[game]);
            }
        }
    }
}

struct Row {
    won: [u8; 32],
    wins: (u32, u32),
    conference: (u32, u32),
    division: (u32, u32),
}

fn word(count: usize) -> u32 {
    u32::try_from(count).unwrap_or(NONE)
}
