//! Threats (BEAR-030): the list for a file as the deploy wrote it, on the
//! pretend device. The fixture is the Bears' rows before week 12 of 2026,
//! as `bear_down threats --team CHI --week 12` printed them, the sample
//! guide's week. Fetching the file, the feedback form's send, layout and
//! axe stay browser tests (`web/tests/threats.spec.ts`).

use bear_down_core::threats::{self as words, File, State};

use super::*;
use crate::threats::{ThreatsView, ThreatsViewProps};

const THREATS: &str = include_str!("../../tests/fixtures/threats-chi.json");
const PRERENDERED: &str = include_str!("../../tests/fixtures/prerender/threats.html");

fn file() -> File {
    File::parse(THREATS).unwrap_or_else(|e| panic!("{e}"))
}

/// Threats for the sample guide at `now`, with `file` as loaded.
fn threats(file: Option<Result<File, String>>, now: &str) -> Screen {
    let props = ThreatsViewProps {
        rooting: rooting(&sample()),
        file,
        line: Arm::A.line(),
        now: ms(now),
    };
    Screen::new(ThreatsView, props, &[])
}

fn section(html: &str) -> &str {
    one(html, "threats")
}

/// One list, the biggest threat first, under the words that say it is an
/// estimate; each row has its total, a bar in three parts and its game of
/// the week with the pick Schedule shows, and the numbers start closed.
#[test]
fn the_list_is_one_row_a_rival_biggest_first_with_the_weeks_pick() {
    let file = file();
    let State::Open(list) = file.state.clone() else {
        panic!("the fixture is an open list");
    };
    let html = threats(Some(Ok(file)), BEFORE_THE_WEEK).html();
    let section = section(&html);
    assert_eq!(text(one(section, "threat-estimate")), list.basis);
    let estimate = section.find("threat-estimate").unwrap_or(usize::MAX);
    assert!(estimate < section.find("threat-list").unwrap_or(0));
    let rows = by_class(section, "threat");
    let order: Vec<&str> = rows
        .iter()
        .filter_map(|row| attr(&row[..row.find('>').unwrap_or(0)], "data-rival"))
        .collect();
    assert_eq!(order.join("-"), "SF-DET-MIN-GB-LA-SEA-NYG");
    assert_eq!(order.join("-"), list.shown());
    assert_eq!(text(one(rows[0], "threat-name")), "49ers");
    assert_eq!(text(one(rows[0], "threat-total")), "4.3 points");
    assert_eq!(
        text(one(rows[0], "threat-game")),
        "This week: Seahawks at 49ers. Root for the Seahawks."
    );
    // The Lions had played their game of the week: the row has no game.
    assert!(!rows[1].contains("threat-game"));
    for row in &rows {
        assert_eq!(row.matches("<svg").count(), 1);
        assert!(row.contains("<details>"), "the numbers start closed");
        assert!(text(one(row, "threat-numbers")).starts_with("The 1 seed"));
    }
    // The Vikings are a threat three ways at once: three parts in the bar.
    assert_eq!(rows[2].matches("<rect").count(), 3);
    assert_eq!(
        text(one(section, "threat-rest")),
        "8 more rivals are under 0.05 points each."
    );
    assert_eq!(text(one(section, "threat-why")), words::NOT_A_PICK);
    assert!(text(one(section, "disagree-button")).contains(words::DISAGREE_BUTTON));
    // Nothing off the site and no betting line.
    assert!(!section.contains("href=\"http"));
    assert!(!section.to_lowercase().contains("betting"));
}

/// Once a rival's game has kicked off the row names the game and no pick,
/// as Schedule stops showing one.
#[test]
fn a_game_under_way_has_no_pick() {
    let html = threats(Some(Ok(file())), SUNDAY_EVENING).html();
    let rows = by_class(section(&html), "threat");
    assert_eq!(
        text(one(rows[0], "threat-game")),
        "This week: Seahawks at 49ers."
    );
}

/// The app's list reads the same as the one the deploy prerenders
/// (`cli/src/places/threats.rs`), at the moment the guide was built.
#[test]
fn the_app_reads_the_same_as_the_prerendered_page() {
    let sample = sample();
    let built = sample["generated_at"].as_str().unwrap_or_default();
    let html = threats(Some(Ok(file())), built).html();
    assert_eq!(text(section(&html)), text(section(PRERENDERED)));
}

#[test]
fn a_list_that_isnt_open_says_why() {
    let with = |state| Some(Ok(File { state, ..file() }));
    for (file, says) in [
        (
            with(State::Early {
                opens_after_week: 12,
            }),
            "The list opens after week 12.",
        ),
        (with(State::Over), words::OVER),
        (with(State::Unavailable), words::UNAVAILABLE),
        (None, words::LOADING),
        (
            Some(Err("The server answered 404.".to_string())),
            words::NOT_LOADED,
        ),
        // Another team's file, while the fan's own loads.
        (
            Some(Ok(File {
                team: "DET".to_string(),
                ..self::file()
            })),
            words::LOADING,
        ),
    ] {
        let html = threats(file, BEFORE_THE_WEEK).html();
        let section = section(&html);
        assert!(text(section).contains(says), "{says}: {section}");
        assert!(text(section).starts_with("The Bears' biggest threats"));
        assert!(!section.contains("threat-list"));
        assert!(!section.contains("disagree"));
    }
}

/// The button opens the shared form under a line that says what the fan
/// disagrees with; Cancel closes it without sending.
#[test]
fn disagree_opens_the_form_that_asks_which_rival() {
    let mut screen = threats(Some(Ok(file())), BEFORE_THE_WEEK);
    screen.click(words::DISAGREE_BUTTON);
    let html = screen.html();
    let section = section(&html);
    let shown = text(one(section, "disagree-shown"));
    assert_eq!(shown, "You disagree with the order of the Bears' threats.");
    assert!(text(section).contains(words::DISAGREE_PROMPT));
    assert!(text(section).contains("CHI.2026_12.threats"));
    assert!(text(section).contains("SF-DET-MIN-GB-LA-SEA-NYG"));
}
