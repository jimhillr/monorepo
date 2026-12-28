//! Past weeks (BEAR-014) and "We said then" (BEAR-016): the picker, the
//! note above a past week's guide and what the page published that week.
//! Loading the files, telemetry and the picker's own journey stay a
//! browser test (`web/tests/archive.spec.ts`).

use super::clinch::{CLINCH, CLINCH_HTML};
use super::*;
use crate::data::ArchiveWeek;
use crate::said_then::{Note, NoteProps, Published};

const PICKER: &str = "See what the guide says about an earlier week";

fn week(week: u8) -> ArchiveWeek {
    ArchiveWeek { season: 2026, week }
}

/// The guide as `App` shows it: the team picker, the cry and this week's
/// guide, or the past week picked, whose own guide is the sample
/// relabelled, with what was certain then ([`CLINCH`]). The week in `broken` can't be loaded.
#[component]
pub(super) fn Browsing(
    team: String,
    weeks: Vec<ArchiveWeek>,
    broken: Option<ArchiveWeek>,
) -> Element {
    let team = use_signal(|| team.clone());
    let showing = use_signal(|| None::<ArchiveWeek>);
    let goal = use_signal(Goal::default);
    let live_feed = use_signal(|| None::<Feed>);
    let clock = use_signal(|| ms(BEFORE_THE_WEEK));
    let prefs = watch_view::Prefs {
        in_market: use_signal(|| true),
        view: use_signal(|| Place::Picks),
    };
    let mut guide = rooting(&sample());
    guide.team = team();
    let body = match showing() {
        None => rsx! {
            Guide { key: "{team}", rooting: guide, archived: false, arm: Arm::A, prefs, goal, live_feed, clock, weeks, showing }
        },
        Some(week) => {
            let loaded = if broken == Some(week) {
                Err("The server answered 404.".to_string())
            } else {
                guide.week = Some(week.week);
                guide.clinch = serde_json::from_str(CLINCH).ok();
                Ok(guide)
            };
            rsx! {
                crate::PastWeek { week, team: team(), loaded: Some(loaded), arm: Arm::A, prefs, goal, live_feed, clock, weeks, showing }
            }
        }
    };
    rsx! {
        crate::TeamPicker { team, showing }
        crate::Brand { team: team() }
        {body}
    }
}

pub(super) fn browsing(team: &str, weeks: &[ArchiveWeek], broken: Option<ArchiveWeek>) -> Screen {
    let props = BrowsingProps {
        team: team.to_string(),
        weeks: weeks.to_vec(),
        broken,
    };
    Screen::new(Browsing, props, &[])
}

/// The week's name over the scoreboard.
pub(super) fn week_shown(screen: &Screen) -> String {
    text(one(&screen.html(), "week"))
}

#[test]
fn another_past_week_replaces_the_one_showing() {
    let mut screen = browsing("CHI", &[week(11), week(10)], None);
    screen.assert_role("combobox", PICKER);
    assert_eq!(week_shown(&screen), "Week 12, 2026 season");
    for (picked, shown) in [("2026-11", "Week 11"), ("2026-10", "Week 10")] {
        screen.pick(PICKER, picked);
        assert_eq!(week_shown(&screen), format!("{shown}, 2026 season"));
        let html = screen.html();
        let note = text(one(&html, "archived"));
        assert!(
            note.starts_with(&format!("You're looking at {shown}, 2026 season, rebuilt")),
            "{note}"
        );
        // A past week takes no feedback.
        assert!(!by_class(&html, "game").is_empty());
        assert!(by_class(&html, "disagree-button").is_empty());
    }
    screen.pick(PICKER, "");
    assert_eq!(week_shown(&screen), "Week 12, 2026 season");
    assert!(by_class(&screen.html(), "archived").is_empty());
    assert!(!by_class(&screen.html(), "disagree-button").is_empty());
}

/// Only the past week's own answer shows, in the same place and words as
/// this week's (decision 0028 point 3).
#[test]
fn a_past_week_shows_what_was_certain_then() {
    let mut screen = browsing("CHI", &[week(11)], None);
    assert!(by_class(&screen.html(), "clinch").is_empty());
    screen.pick(PICKER, "2026-11");
    let html = screen.html();
    assert_eq!(text(one(&html, "clinch")), text(CLINCH_HTML));
    screen.click("Back to this week");
    assert!(by_class(&screen.html(), "clinch").is_empty());
}

#[test]
fn a_past_week_that_fails_to_load_says_so_and_goes_back() {
    let mut screen = browsing("CHI", &[week(11)], Some(week(11)));
    screen.pick(PICKER, "2026-11");
    let html = screen.html();
    assert_eq!(
        text(one(&html, "status error")),
        "Couldn't load the guide for Week 11, 2026 season. The server answered 404."
    );
    assert!(by_class(&html, "game").is_empty());
    screen.click("Back to this week");
    assert_eq!(week_shown(&screen), "Week 12, 2026 season");
    assert!(!by_class(&screen.html(), "game").is_empty());
}

#[test]
fn without_an_archive_there_is_no_picker() {
    let screen = browsing("CHI", &[], None);
    assert!(!by_class(&screen.html(), "game").is_empty());
    assert!(!screen.has_role("combobox", PICKER));
}

/// What the page published for week 11.
const PUBLISHED: &str = r#"{"weeks": [{
    "season": 2026, "week": 11, "published_at": "2026-11-17T06:00:00Z", "model": "2026-11-15",
    "teams": {"CHI": {"playoffs": 0.41, "champion": 0.031}, "GB": {"playoffs": 0.8, "champion": 0.1}},
    "games": [
        {"id": "2026_11_CHI_GB", "away": "CHI", "home": "GB", "home_win_probability": 0.62, "model": "2026-11-15"},
        {"id": "2026_11_DET_MIN", "away": "DET", "home": "MIN", "home_win_probability": 0.3, "model": "2026-11-19"}
    ]
}]}"#;

fn note(number: u8, published: Option<&str>) -> String {
    let props = NoteProps {
        week: week(number),
        team: "CHI".to_string(),
        published: published.map(|p| Published::parse(p).unwrap_or_else(|e| panic!("{e}"))),
    };
    let html = Screen::new(Note, props, &[]).html();
    assert!(text(&html).contains("rebuilt with today's model"), "{html}");
    html
}

#[test]
fn a_recorded_week_shows_the_odds_published_then_with_their_model() {
    let html = note(11, Some(PUBLISHED));
    let said = one(&html, "said-then");
    let words = text(said);
    assert!(
        words.starts_with(
            "We said then: Bears: 41% to make the playoffs, 3.1% to win the Super Bowl. \
             Published Tue, Nov 17 · 1:00 AM ET by model 2026-11-15."
        ),
        "{words}"
    );
    assert!(!words.contains("to beat the"), "{words}");
}

#[test]
fn a_week_from_before_the_record_or_without_one_keeps_the_note_alone() {
    for html in [note(10, Some(PUBLISHED)), note(11, None)] {
        assert!(by_class(&html, "said-then").is_empty(), "{html}");
    }
}

/// A newcomer's first question, answered in the scoreboard: what the page
/// is for. A past week's picks are over, so it doesn't say it there.
#[test]
fn this_week_says_what_the_page_is_for_and_a_past_week_does_not() {
    let mut screen = browsing("DET", &[week(11)], None);
    assert_eq!(
        text(one(&screen.html(), "purpose")),
        "Who to root for this week to help the Lions."
    );
    screen.pick(PICKER, "2026-11");
    assert!(!screen.html().contains("purpose"));
}
