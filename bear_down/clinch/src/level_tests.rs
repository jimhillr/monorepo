//! What is said about a level strength of victory, against finishes played
//! out by the standings code.

use std::cmp::Ordering;

use bear_down_core::{Outcome, Schedule, Score, Team};

use crate::field::{Field, Goal};
use crate::level::{Level, level};
use crate::rules::played;
use crate::strength_range::after;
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

/// Each `winner` beating `loser`.
fn wins(field: &Field, results: &[(&str, &str)]) -> Vec<Result> {
    let find = |&(winner, loser): &(&str, &str)| {
        let (winner, loser) = (team(winner), team(loser));
        let mut left = field.left.iter();
        match left.position(|game| game.has(winner) && game.has(loser)) {
            Some(game) => Result {
                game,
                winner,
                or_tie: false,
            },
            None => panic!("{winner} and {loser} don't meet"),
        }
    };
    results.iter().map(find).collect()
}

/// Both of the Bears' ways that can come down to strength of victory.
const WAYS: [&[(&str, &str)]; 2] = [
    &[("CHI", "DET"), ("CHI", "MIN"), ("KC", "SF"), ("ARI", "SF")],
    &[("CHI", "DET"), ("KC", "SF"), ("ARI", "SF"), ("PHI", "SF")],
];

fn said(field: &Field, results: &[Result]) -> Level {
    match level(field, team("CHI"), Goal::TOP_SEED, team("SF"), results) {
        Some(level) => level,
        None => panic!("a finish has them level"),
    }
}

/// How many more games the teams `rival` beat win than the teams `team`
/// beat, in the games of `finish` neither plays in, in half wins.
fn gained(season: &Field, finish: &[Outcome], us: Team, rival: Team) -> i64 {
    let standings = played(season, |index| finish[index]);
    let weight = |of: Team| {
        i64::from(standings.record_against(rival, of).wins)
            - i64::from(standings.record_against(us, of).wins)
    };
    let games = season.left.iter().zip(finish);
    games
        .filter(|(game, _)| !game.has(us) && !game.has(rival))
        .map(|(game, result)| match result {
            Outcome::HomeWin => 2 * weight(game.home),
            Outcome::AwayWin => 2 * weight(game.away),
            Outcome::Tie => weight(game.home) + weight(game.away),
        })
        .sum()
}

/// The finish shown is a real one, and in thousands of others, tied games
/// included, the two are level just when the gap says so and the Bears win
/// every one of those on strength of schedule.
#[test]
fn level_just_when_the_gap_says_so_and_the_bears_win_it() {
    let field = field();
    let (bears, niners) = (team("CHI"), team("SF"));
    let mut dice = Dice(88_172_645_463_325_252);
    for way in WAYS {
        let results = wins(&field, way);
        let level = said(&field, &results);
        assert!(!level.always);
        assert_eq!(level.winner, Some(bears));
        let Some(gap) = level.gap else {
            panic!("both end on as many wins");
        };
        let Some(season) = after(&field, &results) else {
            panic!("the results are games left");
        };
        let shown = played(&season, |index| level.finish[index]);
        assert_eq!(shown.record(bears), shown.record(niners));
        let victory = |s: &bear_down_core::Standings, of| s.strength_of_victory(of).pct();
        assert!((victory(&shown, bears) - victory(&shown, niners)).abs() < 1e-12);

        let (mut even, mut uneven) = (0, 0);
        while even < 300 || uneven < 300 {
            let finish: Vec<Outcome> = season.left.iter().map(|_| dice.result()).collect();
            let standings = played(&season, |index| finish[index]);
            let half = |of| 2 * standings.record(of).wins + standings.record(of).ties;
            if half(bears) != half(niners) {
                continue;
            }
            let ours = standings.strength_of_victory(bears);
            let its = standings.strength_of_victory(niners);
            let is_level = ours.cmp_pct(its) == Ordering::Equal;
            assert_eq!(is_level, gained(&season, &finish, bears, niners) == 2 * gap);
            if is_level {
                even += 1;
                let ours = standings.strength_of_schedule(bears).pct();
                assert!(ours > standings.strength_of_schedule(niners).pct());
            } else {
                uneven += 1;
            }
        }
    }
}

/// The other way around: the same tie is the 49ers' to lose.
#[test]
fn both_teams_are_told_the_same() {
    let field = field();
    let (bears, niners) = (team("CHI"), team("SF"));
    for way in WAYS {
        let results = wins(&field, way);
        let ours = said(&field, &results);
        let its = level(&field, niners, Goal::TOP_SEED, bears, &results);
        assert_eq!(its.as_ref().and_then(|level| level.winner), Some(bears));
        assert_eq!(its.and_then(|level| level.gap), ours.gap.map(|gap| -gap));
    }
}

/// Ranges that overlap don't make a tie possible: with every other game in,
/// and strength of victory apart, nothing is said.
#[test]
fn no_finish_no_word() {
    let field = field();
    let results = wins(&field, WAYS[0]);
    let level_end = said(&field, &results).finish;
    let Some(season) = after(&field, &results) else {
        panic!("the results are games left");
    };
    // Plays all but one game the way the two end level, and that one the
    // other way when it moves the margin.
    let (bears, niners) = (team("CHI"), team("SF"));
    let mut apart = 0;
    for turned in 0..season.left.len() {
        let mut finish = level_end.clone();
        finish[turned] = match finish[turned] {
            Outcome::HomeWin => Outcome::AwayWin,
            _ => Outcome::HomeWin,
        };
        let mut end = season.clone();
        for index in (0..finish.len()).rev() {
            end = end.after(index, finish[index]);
        }
        let found = level(&end, bears, Goal::TOP_SEED, niners, &[]);
        let even =
            gained(&season, &finish, bears, niners) == gained(&season, &level_end, bears, niners);
        if !even || season.left[turned].has(niners) {
            assert_eq!(found, None);
            apart += 1;
        } else if let Some(found) = found {
            assert!(found.always, "every game is in");
        }
    }
    assert!(apart > 5, "{apart}");
}
