//! How low and how high two teams' strength of victory (or of schedule) can still end once a
//! list of results is in (Jim, 2026-12-27: "just show the maximum possible
//! SoV and the minimum possible SoV based on remaining games"). Exact, with
//! no estimate.
//!
//! A range says what one team can end on, not who wins the tie: one game can
//! move both teams at once. The proofs in [`crate::ways`] say that.

use bear_down_core::{Outcome, Team};

use crate::field::{Allowed, Field, Goal, points};
use crate::margin::{Margin, Range, Strength};
use crate::rules::OUTCOMES;
use crate::strength::comes_down_to_it;
use crate::week::Result;

/// The most games the two may have open between them.
const MOST_OPEN: usize = 6;

/// One team's strength of victory or of schedule, from 0 to 1.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ends {
    pub team: Team,
    pub now: f64,
    pub low: f64,
    pub high: f64,
}

/// The season once every one of `results` is in, or `None` when one of them
/// isn't a game left.
pub fn after(field: &Field, results: &[Result]) -> Option<Field> {
    let mut results: Vec<&Result> = results.iter().collect();
    // Last first, since a game that is in leaves the list.
    results.sort_by_key(|result| std::cmp::Reverse(result.game));
    let mut season = field.clone();
    for result in results {
        season = season.with_win(result.game, result.winner)?;
    }
    Some(season)
}

/// The rival among `rivals` that `team`'s race for `goal` can come down to
/// strength of victory with once `results` are in.
pub fn rival(
    field: &Field,
    team: Team,
    goal: Goal,
    rivals: &[Team],
    results: &[Result],
) -> Option<Team> {
    let season = after(field, results)?;
    let mut rivals = rivals.iter().copied();
    rivals.find(|&rival| comes_down_to_it(&season, team, goal, rival).is_some())
}

/// Where `team` and `rival` are now and can still end, with `results` in and
/// the two level on record. `None` when they can't end level, or have too
/// many games open.
pub fn ends(
    field: &Field,
    team: Team,
    rival: Team,
    results: &[Result],
    kind: Strength,
) -> Option<[Ends; 2]> {
    let season = after(field, results)?;
    let open: Vec<usize> = (0..season.left.len())
        .filter(|&index| season.left[index].has(team) || season.left[index].has(rival))
        .collect();
    if open.len() > MOST_OPEN {
        return None;
    }
    let mut found: [Option<(f64, f64)>; 2] = [None; 2];
    for picked in 0..3_usize.pow(u32::try_from(open.len()).ok()?) {
        let mut allowed = vec![Allowed::ANY; season.left.len()];
        let mut rest = picked;
        for &index in &open {
            allowed[index] = Allowed::only(OUTCOMES[rest % 3]);
            rest /= 3;
        }
        if end(&season, team, &allowed) != end(&season, rival, &allowed) {
            continue;
        }
        for (found, of) in found.iter_mut().zip([team, rival]) {
            let (low, high) = range(&season, of, &allowed, kind)?;
            *found = Some(found.map_or((low, high), |(l, h)| (l.min(low), h.max(high))));
        }
    }
    let [Some(ours), Some(theirs)] = found else {
        return None;
    };
    let ends = |of: Team, (low, high): (f64, f64)| Ends {
        team: of,
        now: match kind {
            Strength::Victory => field.standings.strength_of_victory(of).pct(),
            Strength::Schedule => field.standings.strength_of_schedule(of).pct(),
        },
        low,
        high,
    };
    Some([ends(team, ours), ends(rival, theirs)])
}

/// The half wins `who` ends on, with all its own games fixed.
pub(crate) fn end(field: &Field, who: Team, allowed: &[Allowed]) -> u32 {
    let own = field.left.iter().zip(allowed).filter(|(g, _)| g.has(who));
    let gained = own.filter_map(|(game, allowed)| {
        let (home, away) = points(allowed.single()?);
        Some(if game.home == who { home } else { away })
    });
    field.points[who.index()] + gained.sum::<u32>()
}

/// The least and the most `who`'s strength of `kind` can be, with its own
/// games fixed. It adds up one term for each game left, so each game can
/// take its best and its worst result on its own ([`Margin`]).
fn range(field: &Field, who: Team, allowed: &[Allowed], kind: Strength) -> Option<(f64, f64)> {
    let mut beaten = Margin { weights: [0; 32] };
    for other in Team::all() {
        let record = field.standings.record_against(who, other);
        beaten.weights[other.index()] = i64::from(match kind {
            Strength::Victory => record.wins,
            Strength::Schedule => record.games(),
        });
    }
    for (game, allowed) in field.left.iter().zip(allowed) {
        let loser = match allowed.single() {
            _ if kind == Strength::Schedule && game.has(who) => game.opponent(who),
            Some(Outcome::HomeWin) if game.home == who => game.away,
            Some(Outcome::AwayWin) if game.away == who => game.home,
            _ => continue,
        };
        beaten.weights[loser.index()] += 1;
    }
    let half_wins: i64 = Team::all()
        .map(|other| {
            let games = field.standings.record(other).games() + field.games_left(other);
            2 * i64::from(games) * beaten.weights[other.index()]
        })
        .sum();
    let Range { low, high } = beaten.range(field, allowed)?;
    let share = |sum: i64| {
        #[expect(clippy::cast_precision_loss, reason = "a few hundred half wins")]
        let share = sum as f64 / half_wins.max(1) as f64;
        share
    };
    Some((share(low), share(high)))
}
