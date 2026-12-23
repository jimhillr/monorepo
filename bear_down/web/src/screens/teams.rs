//! Any team (BEAR-012): what picking a team changes on the page. The
//! address, the star, the team's colors and loading its file stay browser
//! tests (`web/tests/teams.spec.ts`); which team a link or a star opens
//! on is `teams::opening`.

use super::past_weeks::{browsing, week_shown};
use super::*;
use crate::data::ArchiveWeek;

/// Finds the "Your team" picker, whose name is its label's: the pretend
/// device finds a select to change by its own words, its first option's.
const PICKER: &str = "Arizona Cardinals";

/// The team whose guide shows, from the scoreboard's heading.
fn team_shown(screen: &Screen) -> String {
    let html = screen.html();
    let board = one(&html, "hero-head");
    let at = board.find("<h2").unwrap_or_else(|| panic!("no h2"));
    text(element(board, at, "h2"))
}

/// Whether the goal button named `name` is pressed.
fn pressed(html: &str, name: &str) -> bool {
    let toggle = one(html, "toggle");
    let mut at = 0;
    while let Some(i) = toggle[at..].find("<button") {
        let button = element(toggle, at + i, "button");
        if text(button) == name {
            return button[..button.find('>').unwrap_or(0)].contains("aria-pressed=true");
        }
        at += i + button.len();
    }
    panic!("no goal {name}");
}

#[test]
fn an_nfc_north_team_keeps_that_goal_and_another_falls_back_to_the_super_bowl() {
    let all_four = "All four NFC North teams in the divisional round";
    let mut screen = browsing("DET", &[], None);
    assert!(team_shown(&screen).starts_with("Detroit Lions"));
    screen.click("NFC North");
    let html = screen.html();
    assert!(text(one(&html, "explain")).contains("all four NFC North teams"));
    assert!(text(one(&html, "odds")).contains(all_four));
    assert!(pressed(&html, "NFC North"));

    screen.pick(PICKER, "BUF");
    assert!(team_shown(&screen).starts_with("Buffalo Bills"));
    let html = screen.html();
    assert!(pressed(&html, "Bills Super Bowl"));
    assert!(!screen.has_role("button", "NFC North"));
    assert!(!text(one(&html, "odds")).contains(all_four));
}

/// Picking a team goes back to this week, so a past week is always the
/// picked team's own (its file is `ArchiveWeek::path`).
#[test]
fn every_team_has_past_weeks_and_picking_a_team_goes_back_to_this_week() {
    let weeks = [ArchiveWeek {
        season: 2026,
        week: 11,
    }];
    let mut screen = browsing("CHI", &weeks, None);
    screen.pick(PICKER, "GB");
    screen.pick("See what the guide says about an earlier week", "2026-11");
    assert!(team_shown(&screen).starts_with("Green Bay Packers"));
    assert_eq!(week_shown(&screen), "Week 11, 2026 season");
    assert_eq!(by_class(&screen.html(), "archived").len(), 1);

    screen.pick(PICKER, "CHI");
    assert!(team_shown(&screen).starts_with("Chicago Bears"));
    assert_eq!(week_shown(&screen), "Week 12, 2026 season");
    assert!(by_class(&screen.html(), "archived").is_empty());
}

/// The heading is the picked team's cry; the tab's title is
/// `cries::title`, tested there.
#[test]
fn the_heading_is_the_picked_teams_cry() {
    let mut screen = browsing("CIN", &[], None);
    screen.assert_role("combobox", "Your team");
    screen.assert_role("heading", "Who Dey");
    screen.pick(PICKER, "LA");
    screen.assert_role("heading", "Whose House? Rams House!");
    assert_eq!(by_class(&screen.html(), "brand-wordmark-long").len(), 1);
    screen.pick(PICKER, "CHI");
    screen.assert_role("heading", "Bear Down");
    assert!(by_class(&screen.html(), "brand-wordmark-long").is_empty());
}
