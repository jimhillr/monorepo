//! Whether a number can go lower. [`crate::numbers`] proves that a set of
//! numbers is enough; here each one is tried one lower (decision 0026,
//! point 7). Either some finish reaches the lower numbers and misses the
//! goal, and that finish is the certificate
//! [`crate::check::tight`] plays, or the lower numbers are proven too.
//!
//! Lower numbers that are proven don't always say more. When the team's own
//! results or another rival's number already ask for as much, they are about
//! the same finishes, and the number stays where records put it. [`adds`]
//! tells the two apart.

use bear_down_core::{Outcome, Team};

use crate::claim::{Given, Kind, Way, cap};
use crate::field::{Allowed, Field, points};
use crate::rules::OUTCOMES;

/// How many positions [`adds`] may look at before it gives up.
const MOST_NODES: u32 = 20_000;

/// Why a number isn't lower.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Tight {
    /// This finish reaches one fewer and isn't In.
    Shown(Vec<Outcome>),
    /// One fewer is about the same finishes.
    SaysTheSame,
    /// The search ran out of time, or the finish it stopped at rests on a
    /// tie it couldn't settle.
    Unknown,
}

/// Why the number at `place` in `kind` isn't lower (`place` is 0 for a fact
/// with one number).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Limit {
    pub kind: Kind,
    pub place: usize,
    pub why: Tight,
}

/// `kind` with the number at `place` one lower, or `None` when it has no
/// such number or the number is 0.
pub fn one_lower(kind: &Kind, place: usize) -> Option<Kind> {
    let fewer = |numbers: &[(Team, u32)]| {
        let mut numbers = numbers.to_vec();
        let number = &mut numbers.get_mut(place)?.1;
        *number = number.checked_sub(1)?;
        Some(numbers)
    };
    match kind {
        Kind::AllOf(numbers) => fewer(numbers).map(Kind::AllOf),
        Kind::WinningOut(numbers) => fewer(numbers).map(Kind::WinningOut),
        Kind::AnyOf(rival, number) if place == 0 => {
            Some(Kind::AnyOf(*rival, number.checked_sub(1)?))
        }
        Kind::Wins(wins) if place == 0 => Some(Kind::Wins(wins.checked_sub(1)?)),
        _ => None,
    }
}

/// Whether `numbers` with the one at `place` lowered by one cover a finish,
/// over `ways`, that `numbers` don't. `None` when it ran out of time.
pub(crate) fn adds(
    field: &Field,
    team: Team,
    ways: &[Way],
    numbers: &[(Team, u32)],
    place: usize,
) -> Option<bool> {
    let &(rival, number) = numbers.get(place)?;
    let lower = number.checked_sub(1)?;
    let mut nodes = MOST_NODES;
    for way in ways {
        let over = cap(field, way, rival, number);
        let mut given = way.given.clone();
        for &(other, number) in numbers {
            given.caps[other.index()] = cap(field, way, other, number);
        }
        given.caps[rival.index()] = cap(field, way, rival, lower);
        if given.caps[rival.index()] > over
            && ends_over(field, team, &given, (rival, over), &mut nodes)?
        {
            return Some(true);
        }
    }
    Some(false)
}

/// Whether some finish that keeps `given` has `rival` on more than `over`
/// half wins. The games between two teams without a cap play no part, and
/// against one the capped team does as the question likes best: `rival`
/// wins as much as its own cap lets it, and any other team loses.
fn ends_over(
    field: &Field,
    team: Team,
    given: &Given,
    (rival, over): (Team, u32),
    nodes: &mut u32,
) -> Option<bool> {
    let capped = |team: Team| given.caps[team.index()] != u32::MAX;
    let mut now = field.points;
    // The games still open between two capped teams, and the half wins
    // `rival` may take or leave against the others.
    let mut between: Vec<(usize, usize, Allowed)> = Vec::new();
    let mut free = 0;
    for (game, &allowed) in field.left.iter().zip(&given.allowed) {
        let (home, away) = (game.home.index(), game.away.index());
        if let Some(result) = allowed.single() {
            let (h, a) = points(result);
            now[home] += h;
            now[away] += a;
        } else if capped(game.home) && capped(game.away) {
            between.push((home, away, allowed));
        } else if game.has(rival) {
            free += 2;
        }
        debug_assert!(!game.has(team) || allowed.single().is_some());
    }
    // `rival`'s own games first: they are the ones that decide it.
    between.sort_by_key(|&(home, away, _)| home != rival.index() && away != rival.index());
    let wanted = (over + 1).saturating_sub(free);
    place(&between, &mut now, given, (rival, wanted), nodes)
}

fn place(
    games: &[(usize, usize, Allowed)],
    now: &mut [u32; 32],
    given: &Given,
    (rival, wanted): (Team, u32),
    nodes: &mut u32,
) -> Option<bool> {
    *nodes = nodes.checked_sub(1)?;
    if (0..32).any(|team| now[team] > given.caps[team]) {
        return Some(false);
    }
    let Some((&(home, away, allowed), rest)) = games.split_first() else {
        return Some(now[rival.index()] >= wanted);
    };
    for result in OUTCOMES.into_iter().filter(|&o| allowed.allows(o)) {
        let (h, a) = points(result);
        now[home] += h;
        now[away] += a;
        let found = place(rest, now, given, (rival, wanted), nodes);
        now[home] -= h;
        now[away] -= a;
        if found? {
            return Some(true);
        }
    }
    Some(false)
}
