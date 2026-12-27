//! The lowest and highest strength of victory and of schedule, against finishes played out.

use bear_down_core::{Outcome, Schedule, Score, Team};

use crate::field::{Field, Goal};
use crate::margin::Strength;
use crate::rules::{OUTCOMES, played};
use crate::strength_range::{ends, rival};
use crate::tests::Dice;
use crate::week::Result;

/// The 2026 season through week 15.
const WEEK_15: &str = include_str!("../../core/fixtures/season-2026-week-15.csv");

fn team(abbr: &str) -> Team {
    match Team::from_abbr(abbr) {
        Some(team) => team,
        None => panic!("{abbr} is no team"),
    }
}

/// 2026 before Sunday of week 16, with the Bears 12-3 and the Vikings beaten.
fn field() -> Field {
    let Ok(schedule) = Schedule::parse(WEEK_15) else {
        panic!("the fixture should parse");
    };
    let mut games = schedule.games().to_vec();
    for game in &mut games {
        match game.id.as_str() {
            "2026_16_GB_CHI" => game.score = Some(Score { away: 19, home: 21 }),
            "2026_16_WAS_MIN" => game.score = Some(Score { away: 24, home: 17 }),
            _ => {}
        }
    }
    let schedule = Schedule::from_games(games);
    match schedule.season(2026).map(|season| Field::new(&season)) {
        Some(Ok(field)) => field,
        _ => panic!("2026 should be ranked by wins"),
    }
}

/// `loser` losing to each of `winners`.
fn losses(field: &Field, loser: &str, winners: &[&str]) -> Vec<Result> {
    let mut found = Vec::new();
    for (game, left) in field.left.iter().enumerate() {
        for winner in winners {
            if left.has(team(loser)) && left.has(team(winner)) {
                found.push(Result {
                    game,
                    winner: team(winner),
                    or_tie: false,
                });
            }
        }
    }
    assert_eq!(found.len(), winners.len());
    found
}

/// Both of the Bears' ways that can come down to it (Jim, 2026-12-27: with
/// the way's results as "guaranteed wins in the scenario").
#[test]
fn the_ends_are_the_lowest_and_highest_of_the_finishes_played_out() {
    let field = field();
    let (bears, niners) = (team("CHI"), team("SF"));
    let win_out = [
        losses(&field, "DET", &["CHI"]),
        losses(&field, "MIN", &["CHI"]),
        losses(&field, "SF", &["KC", "ARI"]),
    ]
    .concat();
    let one_win = [
        losses(&field, "DET", &["CHI"]),
        losses(&field, "SF", &["KC", "ARI", "PHI"]),
    ]
    .concat();
    let mut dice = Dice(88_172_645_463_325_252);
    let ways = [win_out, one_win];
    let kinds = [Strength::Victory, Strength::Schedule];
    for (results, kind) in ways.iter().flat_map(|way| kinds.map(|kind| (way, kind))) {
        let rivals = [team("DET"), niners];
        assert_eq!(
            rival(&field, bears, Goal::TOP_SEED, &rivals, results),
            Some(niners)
        );
        let Some(ends) = ends(&field, bears, niners, results, kind) else {
            panic!("the two can end level");
        };
        let mut seen = [(1.0_f64, 0.0_f64); 2];
        let mut level = 0;
        while level < 40 {
            let mut finish: Vec<Outcome> = field.left.iter().map(|_| dice.result()).collect();
            for result in results {
                finish[result.game] = field.left[result.game].win(result.winner);
            }
            let standings = played(&field, |index| finish[index]);
            let points = |who| 2 * standings.record(who).wins + standings.record(who).ties;
            if points(bears) != points(niners) {
                continue;
            }
            level += 1;
            for (seen, ends) in seen.iter_mut().zip(&ends) {
                for most in [false, true] {
                    let end = push(&field, &mut finish, [bears, niners], ends.team, most, kind);
                    *seen = (seen.0.min(end), seen.1.max(end));
                }
            }
        }
        for (seen, ends) in seen.iter().zip(ends) {
            let near = |a: f64, b: f64| (a - b).abs() < 1e-9;
            assert!(
                near(seen.0, ends.low) && near(seen.1, ends.high),
                "{ends:?} but {seen:?}"
            );
            assert!(ends.low < ends.high);
        }
    }
}

/// Moves every game the two don't play to the result that takes `of`'s
/// strength of `kind` furthest, as the standings code counts it.
fn push(
    field: &Field,
    finish: &mut [Outcome],
    tied: [Team; 2],
    of: Team,
    most: bool,
    kind: Strength,
) -> f64 {
    let mut best = share(field, finish, of, kind);
    for index in 0..finish.len() {
        if tied.iter().any(|&team| field.left[index].has(team)) {
            continue;
        }
        for outcome in OUTCOMES {
            let before = std::mem::replace(&mut finish[index], outcome);
            let now = share(field, finish, of, kind);
            if (now > best) == most && (now - best).abs() > 1e-12 {
                best = now;
            } else {
                finish[index] = before;
            }
        }
    }
    best
}

fn share(field: &Field, finish: &[Outcome], of: Team, kind: Strength) -> f64 {
    let standings = played(field, |index| finish[index]);
    match kind {
        Strength::Victory => standings.strength_of_victory(of).pct(),
        Strength::Schedule => standings.strength_of_schedule(of).pct(),
    }
}
