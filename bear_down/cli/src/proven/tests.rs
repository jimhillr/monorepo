//! On 2026 before Sunday of week 16, and before week 5.

use bear_down_clinch::curve::YEARLY;
use bear_down_clinch::version::PROVEN;
use bear_down_clinch::{Field, tally};
use bear_down_core::{Schedule, Score, Team};

use super::{Proven, before_week, proven, refresh, refresh_before, with_curve};

/// The 2026 season through week 15.
const WEEK_15: &str = include_str!("../../../core/fixtures/season-2026-week-15.csv");

/// The six games of week 16 played by then.
const BEFORE_SUNDAY: [(&str, u16, u16); 6] = [
    ("2026_16_GB_CHI", 19, 21),
    ("2026_16_HOU_PHI", 17, 13),
    ("2026_16_BUF_DEN", 24, 20),
    ("2026_16_LA_SEA", 13, 20),
    ("2026_16_CIN_IND", 41, 23),
    ("2026_16_WAS_MIN", 17, 10),
];

fn bears() -> Team {
    Team::from_abbr("CHI").unwrap_or_else(|| panic!("CHI is no team"))
}

fn before_sunday() -> Schedule {
    let schedule = Schedule::parse(WEEK_15).unwrap_or_else(|error| panic!("{error}"));
    let mut games = schedule.games().to_vec();
    for (id, away, home) in BEFORE_SUNDAY {
        match games.iter_mut().find(|game| game.id == id) {
            Some(game) => game.score = Some(Score { home, away }),
            None => panic!("no game {id}"),
        }
    }
    Schedule::from_games(games)
}

fn field(schedule: &Schedule) -> Field {
    match schedule.season(2026).map(|season| Field::new(&season)) {
        Some(Ok(field)) => field,
        _ => panic!("2026 should be ranked by wins"),
    }
}

#[test]
fn the_guide_file_has_the_bears_proven_sides_in_order() {
    let schedule = before_sunday();
    let found = schedule
        .season(2026)
        .and_then(|season| proven(&season, None, bears()));
    let Some(proven) = found else {
        panic!("the Bears have two games left");
    };
    let sides: Vec<_> = proven
        .sides
        .iter()
        .map(|side| (side.root_for.as_str(), side.by.as_str()))
        .collect();
    assert_eq!(sides[..2], [("KC", "every_finish"), ("NYG", "curve")]);
    let mut others: Vec<_> = sides[2..].to_vec();
    others.sort_unstable();
    let strength = ["CAR", "JAX", "MIA", "NO", "TEN"].map(|abbr| (abbr, "every_finish"));
    assert_eq!(others, strength);
    let swings: Vec<i64> = proven.sides.iter().map(|side| side.swing).collect();
    assert!(swings.is_sorted_by(|bigger, smaller| bigger >= smaller));
    // 0.77 and 0.29 points of the chance of winning the Super Bowl.
    assert_eq!(swings[0] / 100_000, 77);
    assert_eq!(swings[1] / 100_000, 29);
    let mut none = proven.cannot_matter;
    none.sort_unstable();
    assert_eq!(
        none,
        ["2026_16_CLE_BAL", "2026_16_NE_NYJ", "2026_16_TB_ATL"]
    );
    assert!(proven.not_proven.is_empty() && proven.out_of_time.is_empty());
}

#[test]
fn a_stored_guide_gains_the_answers_and_keeps_the_rest() {
    let schedule = before_sunday();
    let Some(season) = schedule.season(2026) else {
        panic!("the fixture has 2026");
    };
    let mut guide = serde_json::json!({"team": "CHI", "clinch": {"goals": []}});
    if let Err(error) = refresh(&mut guide, &season, None, bears()) {
        panic!("{error}");
    }
    let sides = guide["proven"]["sides"].as_array().map(Vec::len);
    assert_eq!(sides, Some(7));
    assert_eq!(guide["proven"]["version"], PROVEN.to_string());
    guide["proven"].take();
    let rest = serde_json::json!({"team": "CHI", "clinch": {"goals": []}, "proven": null});
    assert_eq!(guide, rest);
}

#[test]
fn a_curve_for_another_season_proves_nothing_and_the_build_says_so() {
    let field = field(&before_sunday());
    let proven: Option<Proven> = with_curve(&field, 2027, None, bears(), YEARLY);
    assert_eq!(proven, None);
    assert_eq!(with_curve(&field, 2026, None, bears(), "not a curve"), None);
    // Other tests count at the same time, so only what this one added.
    let why = tally::take().no_sides.unwrap_or_default();
    assert!(why.contains("the yearly win chances"), "{why}");
}

/// Every week is asked the same question. A season with too much left to
/// work through says so, for each game, and never makes a side up.
#[test]
fn a_week_out_of_reach_says_so() {
    let schedule = before_sunday();
    let Ok(before) = schedule.as_of(2026, 5) else {
        panic!("2026 should go back to week 5");
    };
    let field = field(&before);
    let Some(proven) = with_curve(&field, 2026, None, bears(), YEARLY) else {
        panic!("week 5 should have an answer");
    };
    let week = field
        .left
        .iter()
        .filter(|game| Some(game.week) == field.week);
    let others = week.filter(|game| !game.has(bears())).count();
    assert_eq!(proven.out_of_time.len(), others);
    assert!(proven.sides.is_empty());
}

/// A finished game is good or bad for the side the page named before it.
#[test]
fn what_was_proven_before_the_weeks_first_game_covers_its_finished_games() {
    let Ok(unplayed) = Schedule::parse(WEEK_15) else {
        panic!("the fixture should parse");
    };
    // Nothing of week 16 is played: the guide's `proven` is it.
    assert_eq!(before_week(&unplayed, bears()), None);
    let schedule = before_sunday();
    let Some(before) = before_week(&schedule, bears()) else {
        panic!("six games of the week are played");
    };
    let expected = unplayed
        .season(2026)
        .and_then(|season| proven(&season, unplayed.season(2025).as_ref(), bears()));
    assert_eq!(Some(&before), expected.as_ref());
    // Every one of them is in a list, the Bears' own game aside.
    let mut ids: Vec<&str> = before.sides.iter().map(|side| side.id.as_str()).collect();
    let lists = [
        &before.cannot_matter,
        &before.not_proven,
        &before.out_of_time,
    ];
    ids.extend(lists.into_iter().flatten().map(String::as_str));
    for (id, ..) in &BEFORE_SUNDAY[1..] {
        assert!(ids.contains(id), "{id}: {ids:?}");
    }
    assert!(!ids.contains(&BEFORE_SUNDAY[0].0));
    let mut guide = serde_json::json!({"team": "CHI", "proven_before": {"sides": []}});
    for (schedule, said) in [(&schedule, Some(before)), (&unplayed, None)] {
        if let Err(error) = refresh_before(&mut guide, schedule, bears()) {
            panic!("{error}");
        }
        let kept: Option<Proven> = serde_json::from_value(guide["proven_before"].clone()).ok();
        assert_eq!(kept, said);
    }
}
