//! Our team's seed from what the four divisions show. Across divisions at
//! most four teams are ever compared at once, one from each division: the
//! league breaks a division's own ties first.
//!
//! The steps worked out between divisions are head to head and conference
//! record. A tie that gets past them (common games, strength of victory)
//! is left open, and so is a team we know only as "someone". An open tie
//! may go to any of its teams, so the answer is the best and the worst seed
//! over every way the open ties can go.

use crate::key::{self, head, next};

/// No playoffs.
pub const OUT: usize = 8;

/// A team in a tie between divisions.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Rival {
    /// Its number in the conference, or [`SOMEONE`].
    pub team: u8,
    /// Its wins in the conference.
    pub conference: u8,
}

/// A level team that we don't know more about.
pub const SOMEONE: u8 = u8::MAX;

impl Rival {
    pub fn known(division: usize, named: u8) -> Rival {
        Rival {
            team: (division * 4 + key::place(named)) as u8,
            conference: key::conference(named),
        }
    }

    const SOMEONE: Rival = Rival {
        team: SOMEONE,
        conference: 0,
    };
}

/// Who beat whom among teams of different divisions.
pub struct Met {
    /// `[a][b]`: 1 when a beat b, 0 when it lost, -1 when they don't play
    /// or the game isn't known.
    table: [[i8; 16]; 16],
}

impl Met {
    /// The single games: `[a][b]` is 1 when a beat b in theirs, 0 when it
    /// lost, -1 when they have none (or are in paired divisions).
    pub fn new(singles: &[[i8; 16]; 16]) -> Met {
        Met { table: *singles }
    }

    /// A game between paired divisions. It stays until the same two teams'
    /// game is added again, so add the game of every two teams of paired
    /// divisions that a tie may hold together.
    pub fn add(&mut self, a: u8, b: u8, won: bool) {
        self.table[usize::from(a)][usize::from(b)] = i8::from(won);
        self.table[usize::from(b)][usize::from(a)] = i8::from(!won);
    }

    /// Whether `a` beat `b`, when they played.
    fn beat(&self, a: u8, b: u8) -> Option<bool> {
        match self.table[usize::from(a)][usize::from(b)] {
            1 => Some(true),
            0 => Some(false),
            _ => None,
        }
    }
}

/// The teams of `group` that can come first, as a set of places in it.
fn first(group: &[Rival], met: &Met) -> u8 {
    let all = (1_u8 << group.len()) - 1;
    if group.iter().any(|rival| rival.team == SOMEONE) {
        return all;
    }
    // For each place, the set of places it beat and the set it lost to.
    let mut beat = [0_u8; 4];
    let mut lost = [0_u8; 4];
    for a in 0..group.len() {
        for b in a + 1..group.len() {
            let (winner, loser) = match met.beat(group[a].team, group[b].team) {
                Some(true) => (a, b),
                Some(false) => (b, a),
                None => continue,
            };
            beat[winner] |= 1 << loser;
            lost[loser] |= 1 << winner;
        }
    }
    let mut alive = all;
    loop {
        if alive.count_ones() < 2 {
            return alive;
        }
        let kept = head_to_head(alive, &beat, &lost);
        if kept != alive {
            alive = kept;
            continue;
        }
        let places = (0..group.len()).filter(|&place| alive >> place & 1 == 1);
        let top = places.clone().map(|place| group[place].conference).max();
        let kept = places
            .filter(|&place| Some(group[place].conference) == top)
            .fold(0, |kept, place| kept | 1 << place);
        if kept != alive {
            alive = kept;
            continue;
        }
        return alive;
    }
}

/// The league's head to head step between divisions: the game between two
/// teams, and among three or more only a sweep. `beat[place]` is the set
/// of places it beat, `lost[place]` the set it lost to.
fn head_to_head(alive: u8, beat: &[u8; 4], lost: &[u8; 4]) -> u8 {
    let places = (0..4).filter(|&place| alive >> place & 1 == 1);
    let others = |place: usize| alive & !(1 << place);
    if let Some(winner) = places
        .clone()
        .find(|&place| beat[place] & others(place) == others(place))
    {
        return 1 << winner;
    }
    if alive.count_ones() == 2 {
        // Its loser lost to all the others, but the winner was found above.
        return alive;
    }
    places
        .filter(|&place| lost[place] & others(place) != others(place))
        .fold(0, |kept, place| kept | 1 << place)
}

/// The best and worst seed of a division winner, `me`, when the other
/// three divisions show `heads` ([`key::head`]), each with its division.
pub fn winner(me: Rival, heads: [(usize, u8); 3], met: &Met) -> (usize, usize) {
    let mut above = 0;
    let mut group = [me; 4];
    let mut size = 1;
    for (division, code) in heads {
        match code {
            head::ABOVE => above += 1,
            head::BELOW => {}
            head::OPEN => {
                group[size] = Rival::SOMEONE;
                size += 1;
            }
            named => {
                group[size] = Rival::known(division, named);
                size += 1;
            }
        }
    }
    let (best, worst) = rank(&group[..size], met);
    (1 + above + best, 1 + above + worst)
}

/// How many of `group` can come before its first team, at best and at
/// worst.
fn rank(group: &[Rival], met: &Met) -> (usize, usize) {
    let can = first(group, met);
    let mut best = usize::MAX;
    let mut worst = 0;
    for place in 0..group.len() {
        if can >> place & 1 == 0 {
            continue;
        }
        if place == 0 {
            best = 0;
        } else {
            let mut rest = [group[0]; 4];
            let mut size = 0;
            for (other, &rival) in group.iter().enumerate() {
                if other != place {
                    rest[size] = rival;
                    size += 1;
                }
            }
            let (low, high) = rank(&rest[..size], met);
            best = best.min(low + 1);
            worst = worst.max(high + 1);
        }
    }
    (best, worst)
}

/// A division's line for the wild cards.
#[derive(Clone, Copy)]
pub struct Line {
    /// The team at its front, if any.
    front: Option<Rival>,
    /// Whether someone is behind it.
    more: bool,
}

impl Line {
    /// The line that `wild` ([`key::wild`]) shows for `division`.
    pub fn new(division: usize, wild: u16) -> Line {
        let front = match key::wild_next(wild) {
            next::NONE => None,
            next::UNKNOWN => Some(Rival::SOMEONE),
            named => Some(Rival::known(division, named)),
        };
        Line {
            front,
            more: key::wild_more(wild),
        }
    }

    /// The line once its front team has a wild card.
    fn moved(self) -> Line {
        let someone = self.more || self.front == Some(Rival::SOMEONE);
        Line {
            front: someone.then_some(Rival::SOMEONE),
            more: someone,
        }
    }
}

/// The best and worst seed of a team in line for a wild card. `own` is its
/// division's line up to our team, which is last in it; `ahead` counts the
/// teams of the conference in line with more wins.
pub fn wild(own: &[Rival], lines: [Line; 3], ahead: usize, met: &Met) -> (usize, usize) {
    if ahead >= 3 {
        return (OUT, OUT);
    }
    let (best, worst) = picks(own, lines, 3 - ahead, met);
    let seed = |picks: Option<usize>| picks.map_or(OUT, |picks| 4 + ahead + picks);
    (seed(best), seed(worst))
}

/// Which of the next `left` wild cards our team gets, counted from 1, at
/// best and at worst. `None` is none of them.
fn picks(
    own: &[Rival],
    lines: [Line; 3],
    left: usize,
    met: &Met,
) -> (Option<usize>, Option<usize>) {
    if left < own.len() {
        // Each team before ours needs a wild card of its own first.
        return (None, None);
    }
    let mut group = [own[0]; 4];
    let mut from = [3; 4];
    let mut size = 1;
    for (line, &Line { front, .. }) in lines.iter().enumerate() {
        if let Some(front) = front {
            group[size] = front;
            from[size] = line;
            size += 1;
        }
    }
    let can = first(&group[..size], met);
    let mut best: Option<Option<usize>> = None;
    let mut worst: Option<Option<usize>> = None;
    for place in 0..size {
        if can >> place & 1 == 0 {
            continue;
        }
        let (low, high) = if place == 0 && own.len() == 1 {
            (Some(1), Some(1))
        } else {
            let mut lines = lines;
            let own = if place == 0 {
                &own[1..]
            } else {
                lines[from[place]] = lines[from[place]].moved();
                own
            };
            let (low, high) = picks(own, lines, left - 1, met);
            (low.map(|pick| pick + 1), high.map(|pick| pick + 1))
        };
        // `None` is worse than any pick.
        let better =
            |a: Option<usize>, b: Option<usize>| a.is_some_and(|a| b.is_none_or(|b| a < b));
        if best.is_none_or(|best| better(low, best)) {
            best = Some(low);
        }
        if worst.is_none_or(|worst| better(worst, high)) {
            worst = Some(high);
        }
        if best == Some(Some(own.len())) && worst == Some(None) {
            // Nothing is better than the next wild cards in a row, or worse
            // than none.
            break;
        }
    }
    (best.flatten(), worst.flatten())
}
