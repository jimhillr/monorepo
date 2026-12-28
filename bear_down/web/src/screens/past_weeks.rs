//! The picked week (BEAR-025): the week bar, past weeks (BEAR-014), weeks
//! still to come, and "We said then" (BEAR-016): the note above a past
//! week's guide and what the page published that week.
//! Loading the files, telemetry and the picker's own journey stay a
//! browser test (`web/tests/archive.spec.ts`).

use super::clinch::{CLINCH, CLINCH_HTML};
use super::*;
use crate::data::{ArchiveIndex, ArchiveWeek, FinalScore};
use crate::said_then::{Note, NoteProps, Published};
use crate::week_bar::{Weeks, span_of};
use bear_down_core::words::week::PICKER;

fn week(week: u8) -> ArchiveWeek {
    ArchiveWeek { season: 2026, week }
}

/// The places as `App` shows them: the team picker, the cry, the menu and
/// this week's guide, or the picked week's, whose own guide is the sample
/// relabelled. The week in `broken` can't be loaded.
#[component]
pub(super) fn Browsing(
    team: String,
    weeks: Vec<ArchiveWeek>,
    broken: Option<ArchiveWeek>,
    place: Place,
) -> Element {
    let team = use_signal(|| team.clone());
    let showing = use_signal(|| None::<ArchiveWeek>);
    let goal = use_signal(Goal::default);
    let live_feed = use_signal(|| None::<Feed>);
    let clock = use_signal(|| ms(BEFORE_THE_WEEK));
    let prefs = watch_view::Prefs {
        in_market: use_signal(|| true),
        view: use_signal(|| place),
    };
    let mut live = rooting(&sample());
    live.team = team();
    let now = live.archive_week();
    let index = ArchiveIndex { weeks };
    let weeks = Weeks::new(now, Some(&index), Some(&index));
    let chosen = showing().map(|week| {
        let span = span_of(week, now);
        let guide = if broken == Some(week) {
            Err("The server answered 404.".to_string())
        } else {
            let mut guide = live.clone();
            guide.week = Some(week.week);
            guide.clinch = serde_json::from_str(CLINCH).ok();
            if span == crate::Span::Past {
                for game in &mut guide.games {
                    game.final_score = Some(FinalScore { away: 20, home: 27 });
                }
            }
            Ok(guide)
        };
        crate::Chosen {
            week,
            span,
            guide: Some(guide),
        }
    });
    rsx! {
        crate::TeamPicker { team }
        crate::Brand { team: team() }
        crate::view::SiteNav { view: prefs.view, team: team(), week: showing().filter(|week| weeks.offers(*week)) }
        crate::PickedWeek { live, chosen, weeks, now: ms(BEFORE_THE_WEEK), arm: Arm::A, prefs, goal, live_feed, clock, showing }
    }
}

pub(super) fn browsing(team: &str, weeks: &[ArchiveWeek], broken: Option<ArchiveWeek>) -> Screen {
    let props = BrowsingProps {
        team: team.to_string(),
        weeks: weeks.to_vec(),
        broken,
        place: Place::Picks,
    };
    Screen::new(Browsing, props, &[])
}

/// The week in the week bar.
pub(super) fn week_shown(screen: &Screen) -> String {
    let html = screen.html();
    let picker = one(&html, "week-picker");
    let options = picker.split("<option").skip(1);
    let picked: Vec<String> = options
        .filter(|option| {
            option
                .split('>')
                .next()
                .is_some_and(|tag| tag.contains("selected"))
        })
        .map(|option| text(&format!("<option{option}")))
        .collect();
    assert_eq!(picked.len(), 1, "{picker}");
    picked.concat()
}

#[test]
fn another_past_week_replaces_the_one_showing() {
    let mut screen = browsing("CHI", &[week(11), week(10)], None);
    screen.assert_role("combobox", PICKER);
    assert_eq!(week_shown(&screen), "Week 12 (now)");
    for (picked, shown) in [("2026-11", "Week 11"), ("2026-10", "Week 10")] {
        screen.pick(PICKER, picked);
        assert_eq!(week_shown(&screen), shown);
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
    assert_eq!(week_shown(&screen), "Week 12 (now)");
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
    assert_eq!(week_shown(&screen), "Week 12 (now)");
    assert!(!by_class(&screen.html(), "game").is_empty());
}

/// Until the lists of weeks are in, or without them, the bar is there and
/// offers this week alone.
#[test]
fn without_other_weeks_the_bar_offers_this_week_alone() {
    let screen = browsing("CHI", &[], None);
    screen.assert_role("combobox", PICKER);
    assert_eq!(week_shown(&screen), "Week 12 (now)");
    screen.assert_role("button", "No earlier week");
    screen.assert_role("button", "No later week");
}

/// Jim, 2026-12-28: what matters next week, given how things stand, though
/// this week isn't over.
#[test]
fn a_week_to_come_shows_its_picks_and_says_they_can_change() {
    let mut screen = browsing("CHI", &[week(11), week(13)], None);
    screen.click("Go to week 13");
    assert_eq!(week_shown(&screen), "Week 13");
    let html = screen.html();
    assert!(!by_class(&html, "game").is_empty());
    assert_eq!(
        text(one(&html, "purpose")),
        "Who to root for in week 13 to help the Bears."
    );
    assert_eq!(
        text(one(&html, "ahead-note")),
        "Picks from the results so far. Games before week 13 are still to be played, so they can change."
    );
    // It isn't a past week, and takes no feedback until it is played.
    assert!(by_class(&html, "archived").is_empty());
    assert!(by_class(&html, "disagree-button").is_empty());
    assert!(by_class(&html, "banner").is_empty());
    screen.click("Go to week 12 (now)");
    assert_eq!(week_shown(&screen), "Week 12 (now)");
    assert!(by_class(&screen.html(), "ahead-note").is_empty());
}

#[test]
fn the_picked_week_stays_from_place_to_place() {
    let mut screen = browsing("CHI", &[week(11), week(13)], None);
    screen.pick(PICKER, "2026-13");
    screen.click("Schedule");
    assert_eq!(week_shown(&screen), "Week 13");
    let html = screen.html();
    assert_eq!(
        text(element(&html, html.find("<h2").unwrap_or(0), "h2")),
        "Schedule: Week 13"
    );
    assert!(text(one(&html, "explain")).contains("Games before week 13 are still to be played"));
    screen.click("Watch");
    assert_eq!(week_shown(&screen), "Week 13");
    let html = screen.html();
    let line = text(one(&html, "watch-week"));
    assert!(line.starts_with("Week 13: "), "{line}");
    // The pages outside the app open on that week's own page.
    assert!(html.contains("href=\"/standings/2026-13\""), "{html}");
    screen.click("Picks");
    assert_eq!(week_shown(&screen), "Week 13");
}

#[test]
fn a_past_week_shows_its_finals() {
    let mut screen = browsing("CHI", &[week(11)], None);
    screen.pick(PICKER, "2026-11");
    let html = screen.html();
    assert_eq!(text(one(&html, "week-status")), "Final");
    assert!(
        by_class(&html, "live-score")
            .iter()
            .all(|score| text(score).ends_with("Final"))
    );
    screen.click("Schedule");
    let html = screen.html();
    let games = by_class(&html, "week-game");
    assert_eq!(games.len(), rooting(&sample()).games.len());
    assert!(games.iter().all(|game| text(game).starts_with("Final")));
    // The guide is rebuilt with today's model, so it doesn't say "we".
    assert!(!html.contains("We rooted for"), "{html}");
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
