use bear_down_clinch::curve::{Form, Opening, YEARLY, Yearly, logistic};
use bear_down_core::{Record, Team};

use super::before::{Before, each};
use super::fit::{Sample, fit};
use super::games::{Played, last_finished, read};
use super::{Args, LAST_SEASON, build, late_gap, opened_gap, parse_args, samples};

/// The committed games the committed curve was fitted to.
const GAMES: &str = include_str!("../../../data/yearly-curve/games.csv");

fn games(csv: &str) -> Vec<Played> {
    read(csv).unwrap_or_else(|error| panic!("{error:#}"))
}

fn built(csv: &str) -> super::Files {
    build(csv).unwrap_or_else(|error| panic!("{error:#}"))
}

fn yearly() -> Yearly {
    Yearly::parse(YEARLY).unwrap_or_else(|error| panic!("{error}"))
}

#[track_caller]
fn close(value: f64, expected: f64, within: f64) {
    assert!(
        (value - expected).abs() < within,
        "{value} is not {expected}"
    );
}

#[test]
fn the_committed_curve_is_what_its_games_give() {
    let files = built(GAMES);
    assert_eq!(files.curve, YEARLY, "run `bear_down curve`");
    assert_eq!(files.games, GAMES, "run `bear_down curve`");
}

/// Decision 0027, point 3. A new year moves these: change them with the
/// decision's and the proof's numbers when the curve is refitted.
#[test]
fn the_curve_has_the_decisions_numbers() {
    let yearly = yearly();
    assert_eq!((yearly.seasons.from, yearly.seasons.to), (2001, 2025));
    assert_eq!((yearly.counts.played, yearly.counts.ties), (6471, 15));
    assert_eq!(yearly.late.games, 3143);
    close(yearly.late.home_edge, 0.273, 0.0005);
    close(yearly.late.home_edge_error, 0.038, 0.0005);
    close(yearly.late.slope, 2.498, 0.0005);
    close(yearly.late.slope_error, 0.143, 0.0005);
    close(yearly.home_range.low, 0.513, 0.0005);
    close(yearly.home_range.high, 0.593, 0.0005);
}

/// The whole-season formula in the plan for picks from week 1.
#[test]
fn the_whole_season_curve_has_the_plans_numbers() {
    let curve = yearly().whole_season.curve;
    assert_eq!(curve.games, 6391);
    close(curve.home_edge, 0.285, 0.0005);
    close(curve.home_edge_error, 0.027, 0.0005);
    close(curve.slope, 4.126, 0.0005);
    close(curve.slope_error, 0.180, 0.0005);
}

#[test]
fn a_season_under_way_changes_nothing() {
    let under_way = format!(
        "{GAMES}2026,REG,1,CHI,31,GB,3,Home\n2026,REG,2,CHI,20,DET,20,Home\n2026,REG,3,GB,,CHI,,Home\n"
    );
    assert_eq!(built(&under_way), built(GAMES));
}

#[test]
fn betting_columns_are_never_read() {
    let mut lines = GAMES.lines();
    let header = lines.next().unwrap_or_default();
    let mut with_lines = format!("{header},spread_line,home_moneyline\n");
    for line in lines {
        with_lines.push_str(line);
        with_lines.push_str(",not a number,not a number\n");
    }
    assert_eq!(built(&with_lines), built(GAMES));
}

#[test]
fn a_new_finished_season_moves_the_window_by_one() {
    let super_bowl_only = format!("{GAMES}2026,SB,22,CHI,31,KC,3,Neutral\n");
    assert!(
        build(&super_bowl_only).is_err(),
        "2026 has no regular season"
    );
    let finished = format!("{super_bowl_only}2026,REG,1,CHI,31,GB,3,Home\n");
    let kept = last_finished(games(&finished), 25).unwrap_or_else(|error| panic!("{error:#}"));
    let seasons: Vec<u16> = kept
        .chunk_by(|a, b| a.season == b.season)
        .map(|games| games[0].season)
        .collect();
    assert_eq!(seasons, (2001..=2026).collect::<Vec<_>>());
}

#[test]
fn too_few_seasons_are_refused() {
    let error = last_finished(games(GAMES), 26).map_err(|error| error.to_string());
    assert!(error.is_err_and(|error| error.contains("1999")));
}

#[test]
fn a_broken_row_is_refused() {
    let header = GAMES.lines().next().unwrap_or_default();
    for row in [
        "2025,REG,1,CHI,31,GB,,Home",
        "2025,REG,1,XYZ,31,GB,3,Home",
        "2025,REG,1,CHI,31,GB,3,Moon",
        "2025,PRE,1,CHI,31,GB,3,Home",
    ] {
        assert!(read(&format!("{header}\n{row}\n")).is_err(), "{row}");
    }
}

#[test]
fn records_are_from_before_the_week() {
    let header = GAMES.lines().next().unwrap_or_default();
    let csv = format!(
        "{header}\n2024,REG,1,OAK,3,CHI,7,Home\n2024,SB,22,GB,3,CHI,7,Neutral\n\
         2025,REG,1,LV,3,CHI,7,Home\n2025,REG,1,GB,3,DET,3,Home\n2025,REG,2,DET,3,LV,7,Home\n"
    );
    let games = games(&csv);
    let before = each(&games);
    let find = |week, home| -> Before<'_> {
        *before
            .iter()
            .find(|before| {
                before.game.week == week && Some(before.game.home) == Team::from_abbr(home)
            })
            .unwrap_or_else(|| panic!("no game in week {week} at {home}"))
    };
    let record = |wins, losses, ties| Record { wins, losses, ties };
    assert_eq!(before.len(), 3, "2024 only gives 2025 its last records");
    let opener = find(1, "CHI");
    assert_eq!(opener.home.now, record(0, 0, 0));
    // The Super Bowl is not in a team's record, and OAK is LV.
    assert_eq!(opener.home.last, Some(record(1, 0, 0)));
    assert_eq!(opener.away.last, Some(record(0, 1, 0)));
    let second = find(2, "LV");
    assert_eq!(second.home.now, record(0, 1, 0));
    assert_eq!(
        second.away,
        Form {
            now: record(0, 0, 1),
            last: None
        }
    );
}

#[test]
fn a_fit_finds_the_curve_behind_its_games() {
    // Exact shares: at each gap, 1,000 games won as often as the curve says.
    let mut games = Vec::new();
    for step in -8..=8 {
        let gap = f64::from(step) / 10.0;
        let wins = (1000.0 * logistic(0.3 + 2.0 * gap)).round();
        games.extend((0..1000).map(|game| Sample {
            gap,
            home_won: f64::from(game) < wins,
        }));
    }
    let curve = fit(&games).unwrap_or_else(|error| panic!("{error:#}"));
    close(curve.home_edge, 0.3, 0.001);
    close(curve.slope, 2.0, 0.005);
}

#[test]
fn games_that_settle_nothing_are_refused() {
    let same = |home_won| Sample { gap: 0.1, home_won };
    assert!(fit(&[]).is_err());
    assert!(fit(&[same(true), same(false)]).is_err());
}

/// Chances for the games of 2011 to 2025, each season on a curve fitted
/// only to the seasons before it, and whether the home team won.
fn held_out(games: &[Played], gap: impl Fn(&Before<'_>) -> Option<f64>) -> Vec<(f64, bool)> {
    let before = each(games);
    let mut said = Vec::new();
    for season in 2011..=2025 {
        let in_seasons = |keep: fn(u16, u16) -> bool| {
            samples(&before, |game| {
                gap(game).filter(|_| keep(game.game.season, season))
            })
        };
        let curve = fit(&in_seasons(|year, season| year < season))
            .unwrap_or_else(|error| panic!("{error:#}"));
        said.extend(
            in_seasons(|year, season| year == season)
                .iter()
                .map(|game| {
                    let chance = logistic(curve.home_edge + curve.slope * game.gap);
                    (chance, game.home_won)
                }),
        );
    }
    said
}

/// The largest difference, in points, between what was said and what
/// happened, over every tenth of chances with 200 games or more.
fn worst_tenth(said: &[(f64, bool)]) -> f64 {
    (0..10)
        .filter_map(|tenth| {
            let low = f64::from(tenth) / 10.0;
            let games: Vec<_> = said
                .iter()
                .filter(|(chance, _)| (low..low + 0.1).contains(chance))
                .collect();
            let count = games.len() as f64;
            let expected: f64 = games.iter().map(|(chance, _)| chance).sum();
            let won = games.iter().filter(|(_, won)| *won).count() as f64;
            (games.len() >= 200).then(|| 100.0 * (expected - won).abs() / count)
        })
        .fold(0.0, f64::max)
}

fn likelihood(said: &[(f64, bool)]) -> f64 {
    said.iter()
        .map(|(chance, won)| {
            if *won {
                chance.ln()
            } else {
                (1.0 - chance).ln()
            }
        })
        .sum()
}

#[test]
fn yearly_curve_holds_on_seasons_it_was_not_fitted_to() {
    let games = games(GAMES);
    let late = held_out(&games, late_gap);
    assert_eq!(late.len(), 1890);
    let worst = worst_tenth(&late);
    assert!(worst < 4.0, "off by {worst} points");
    let whole = held_out(&games, |game| Some(opened_gap(LAST_SEASON, game)));
    let worst = worst_tenth(&whole);
    assert!(worst < 5.0, "the whole season is off by {worst} points");
}

/// Every pair is judged only on seasons its curve wasn't fitted to. About 2
/// is what chance alone would give.
#[test]
fn last_seasons_record_counts_about_as_much_as_it_should() {
    let games = games(GAMES);
    let score = |opening| likelihood(&held_out(&games, |game| Some(opened_gap(opening, game))));
    let ours = score(LAST_SEASON);
    for games in [6.0, 8.0, 10.0, 12.0, 14.0] {
        for kept in [0.2, 0.4, 0.6, 0.8, 1.0] {
            let other = score(Opening { games, kept });
            assert!(other < ours + 2.0, "{games} games, {kept} kept: {other}");
        }
    }
    // Starting every team even is much worse.
    let all_equal = score(Opening {
        games: 10.0,
        kept: 0.0,
    });
    assert!(all_equal < ours - 20.0, "{all_equal} against {ours}");
}

#[test]
fn arguments_are_read() {
    let args = |list: &[&str]| parse_args(list.iter().map(|arg| (*arg).to_string()));
    assert_eq!(
        args(&["--games", "g.csv", "--out", "o"]).ok(),
        Some(Args {
            games: "g.csv".to_string(),
            out: "o".to_string(),
        })
    );
    assert_eq!(
        args(&[]).ok().map(|args| args.out),
        Some("data/yearly-curve".to_string())
    );
    assert!(args(&["--week", "3"]).is_err());
    assert!(args(&["--out"]).is_err());
}
