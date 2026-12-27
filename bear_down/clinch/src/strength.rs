//! Strength of victory between a team and one rival: whether their race can
//! come down to it, and which result of a game between two other teams
//! raises the team's against the rival's. Counting only, no estimate.
//!
//! A tiebreaker finish is shown, not assumed: [`comes_down_to_it`] hands
//! back a whole finish that the standings code itself settles on strength of
//! victory. [`better_result`] then holds in every finish in which the two end
//! level, whatever the rest of their games do.

use bear_down_core::{Outcome, Step, Team};

use crate::field::{Field, Goal, Left, points};
use crate::rules::played;

/// The most games the two may have left between them to look for a finish.
const MOST_GAMES: usize = 8;

/// A finish in which `team` and `rival` end level, only strength of victory
/// separates them, and one of them reaches `goal` and the other doesn't.
/// `None` when the plain finishes tried here have none, which doesn't prove
/// there is none.
pub fn comes_down_to_it(
    field: &Field,
    team: Team,
    goal: Goal,
    rival: Team,
) -> Option<Vec<Outcome>> {
    let theirs: Vec<usize> = (0..field.left.len())
        .filter(|&index| field.left[index].has(team) || field.left[index].has(rival))
        .collect();
    if theirs.len() > MOST_GAMES {
        return None;
    }
    // The other games, in three plain ways. The first holds the leaders
    // back, so that the two are the ones in the race.
    let fills: [fn(&Field, &Left) -> Outcome; 3] = [
        |field, game| {
            let now = |team: Team| field.points[team.index()];
            if now(game.home) <= now(game.away) {
                Outcome::HomeWin
            } else {
                Outcome::AwayWin
            }
        },
        |_, _| Outcome::HomeWin,
        |_, _| Outcome::AwayWin,
    ];
    (0_u32..1 << theirs.len()).find_map(|picked| {
        fills.iter().find_map(|fill| {
            let mut results: Vec<Outcome> =
                field.left.iter().map(|game| fill(field, game)).collect();
            for (place, &index) in theirs.iter().enumerate() {
                results[index] = if picked & (1 << place) == 0 {
                    Outcome::HomeWin
                } else {
                    Outcome::AwayWin
                };
            }
            settled_by_it(field, team, goal, rival, &results).then_some(results)
        })
    })
}

/// Whether `results` is such a finish.
pub fn settled_by_it(
    field: &Field,
    team: Team,
    goal: Goal,
    rival: Team,
    results: &[Outcome],
) -> bool {
    let by_it = |step| step == Some(Step::StrengthOfVictory);
    decided_at(field, team, goal, rival, results, by_it)
}

/// Whether `team` and `rival` end level in the finish `results`, one of them
/// reaches `goal` and the other doesn't, and what separates them is a step
/// `wanted` takes (`None` is a coin toss).
pub fn decided_at(
    field: &Field,
    team: Team,
    goal: Goal,
    rival: Team,
    results: &[Outcome],
    wanted: impl Fn(Option<Step>) -> bool,
) -> bool {
    if !tie_step(field, team, rival, results).is_some_and(wanted) {
        return false;
    }
    let standings = played(field, |index| results[index]);
    let seeds = standings.seeds(team.conference(), field.wild_cards, &mut |_| 0);
    let reached = |who: Team| {
        let seed = goal.seed(field.wild_cards);
        seeds.iter().take(seed).any(|&other| other == who)
    };
    reached(team) != reached(rival)
}

/// The step that separates `team` and `rival` in the finish `results`, or
/// `Some(None)` for a coin toss. `None` when the two don't end level, or not
/// alone.
pub(crate) fn tie_step(
    field: &Field,
    team: Team,
    rival: Team,
    results: &[Outcome],
) -> Option<Option<Step>> {
    let end = |who: Team| {
        let games = field.left.iter().zip(results);
        let gained = games.map(|(game, &result)| {
            let (home, away) = points(result);
            match who {
                _ if game.home == who => home,
                _ if game.away == who => away,
                _ => 0,
            }
        });
        field.points[who.index()] + gained.sum::<u32>()
    };
    if results.len() != field.left.len() || end(team) != end(rival) {
        return None;
    }
    let standings = played(field, |index| results[index]);
    let mut step = None;
    standings.seeds_traced(
        team.conference(),
        field.wild_cards,
        &mut |_| 0,
        &mut |tie| {
            let both = tie.group.len() == 2 && tie.group.contains(&team);
            if both && tie.group.contains(&rival) && tie.kept.len() == 1 {
                step = Some(tie.step);
            }
        },
    );
    step
}

/// The team whose win in `game` raises `team`'s strength of victory against
/// `rival`'s in every finish that has the two level, or `None` when it
/// doesn't, or when that depends on the games they have left. `win_out` says
/// that only finishes in which `team` wins every game left count.
pub fn better_result(
    field: &Field,
    team: Team,
    rival: Team,
    game: &Left,
    win_out: bool,
) -> Option<Team> {
    if game.has(team) || game.has(rival) {
        return None;
    }
    // How many more times each has beaten the home team than the away team.
    // Every win over a team counts that team's record once.
    let ours = lean(field, team, game, win_out);
    let its = lean(field, rival, game, false);
    let (mut raises, mut lowers) = (false, false);
    for (our_wins, our_points) in finals(field, team, win_out) {
        for (its_wins, its_points) in finals(field, rival, false) {
            if our_points != its_points {
                continue;
            }
            // Each strength is an average over the teams beaten, so the two
            // are compared over both counts of wins.
            for our in ours {
                for it in its {
                    let gain = our * its_wins - it * our_wins;
                    raises |= gain > 0;
                    lowers |= gain < 0;
                }
            }
        }
    }
    match (raises, lowers) {
        (true, false) => Some(game.home),
        (false, true) => Some(game.away),
        _ => None,
    }
}

/// The fewest and most by which `who`'s wins over the home team outnumber
/// its wins over the away team at the end.
fn lean(field: &Field, who: Team, game: &Left, win_out: bool) -> [i64; 2] {
    let beaten = |other: Team| {
        let now = i64::from(field.standings.record_against(who, other).wins);
        let left: i64 = field
            .left
            .iter()
            .map(|left| i64::from(left.has(who) && left.has(other)))
            .sum();
        [if win_out { now + left } else { now }, now + left]
    };
    let ([home_low, home_high], [away_low, away_high]) = (beaten(game.home), beaten(game.away));
    [home_low - away_high, home_high - away_low]
}

/// Every count of wins and of half wins `who` can end on.
fn finals(field: &Field, who: Team, win_out: bool) -> Vec<(i64, u32)> {
    let left = field.games_left(who);
    let now = i64::from(field.standings.record(who).wins);
    let half = field.points[who.index()];
    if win_out {
        return vec![(now + i64::from(left), half + 2 * left)];
    }
    (0..=left)
        .flat_map(|wins| (0..=left - wins).map(move |ties| (wins, ties)))
        .map(|(wins, ties)| (now + i64::from(wins), half + 2 * wins + ties))
        .collect()
}
