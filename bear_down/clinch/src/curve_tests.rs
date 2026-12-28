use bear_down_core::Record;

use crate::curve::{Form, Site, YEARLY, Yearly};

fn yearly() -> Yearly {
    Yearly::parse(YEARLY).unwrap_or_else(|error| panic!("{error}"))
}

fn record(wins: u32, losses: u32) -> Record {
    Record {
        wins,
        losses,
        ties: 0,
    }
}

fn form(now: Record, last: Record) -> Form {
    Form {
        now,
        last: Some(last),
    }
}

/// `chance` as a whole percentage.
fn percent(chance: f64) -> f64 {
    (chance * 100.0).round()
}

#[test]
fn close_records_are_close() {
    let yearly = yearly();
    let even = record(8, 8);
    let (better, worse) = (form(record(7, 6), even), form(record(6, 7), even));
    let at = |home, away, site| percent(yearly.season_chance(home, away, site));
    assert_eq!(at(better, worse, Site::Home), 61.0);
    assert_eq!(at(worse, better, Site::Home), 53.0);
    assert_eq!(at(better, better, Site::Home), 57.0);
    assert_eq!(at(better, better, Site::Neutral), 50.0);
}

#[test]
fn a_neutral_site_favors_nobody() {
    let yearly = yearly();
    let (a, b) = (
        form(record(5, 2), record(4, 13)),
        form(record(3, 4), record(12, 5)),
    );
    let one = yearly.season_chance(a, b, Site::Neutral);
    let other = yearly.season_chance(b, a, Site::Neutral);
    assert!((one + other - 1.0).abs() < 1e-12);
}

#[test]
fn week_one_starts_from_last_seasons_record() {
    let yearly = yearly();
    let good = form(Record::default(), record(12, 4));
    let bad = form(Record::default(), record(4, 12));
    let at = |home, away| percent(yearly.season_chance(home, away, Site::Home));
    assert_eq!(at(good, bad), 75.0);
    assert_eq!(at(bad, good), 37.0);
    assert_eq!(at(good, good), 57.0);
}

#[test]
fn a_team_new_to_the_league_starts_even() {
    let opening = yearly().opening;
    let new = Form::default();
    assert_eq!(opening.rating(new), 0.5);
    assert_eq!(opening.rating(form(Record::default(), record(8, 8))), 0.5);
}

#[test]
fn this_seasons_games_take_over() {
    let opening = yearly().opening;
    let last = record(2, 15);
    let ratings: Vec<f64> = [0, 4, 8, 16]
        .map(|wins| opening.rating(form(record(wins, 0), last)))
        .to_vec();
    assert!(ratings.is_sorted());
    assert!(ratings.first().is_some_and(|rating| *rating < 0.5));
    assert!(ratings.last().is_some_and(|rating| *rating > 0.7));
}

#[test]
fn an_unknown_field_is_refused() {
    assert!(Yearly::parse(&format!("spread = 3\n{YEARLY}")).is_err());
}

#[test]
fn a_file_is_for_the_season_after_its_last() {
    let yearly = yearly();
    let next = yearly.seasons.to + 1;
    assert!(yearly.is_for(next));
    assert!(!yearly.is_for(next - 1));
    assert!(!yearly.is_for(next + 1));
}
