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

/// Picking a team keeps the week (BEAR-025), in the picked team's own guide
/// (its file is `ArchiveWeek::path`).
#[test]
fn every_team_has_every_week_and_picking_a_team_keeps_it() {
    let weeks = [ArchiveWeek {
        season: 2026,
        week: 11,
    }];
    let mut screen = browsing("CHI", &weeks, None);
    screen.pick(PICKER, "GB");
    screen.pick(bear_down_core::words::week::PICKER, "2026-11");
    assert!(team_shown(&screen).starts_with("Green Bay Packers"));
    assert_eq!(week_shown(&screen), "Week 11");
    assert_eq!(by_class(&screen.html(), "archived").len(), 1);

    screen.pick(PICKER, "CHI");
    assert!(team_shown(&screen).starts_with("Chicago Bears"));
    assert_eq!(week_shown(&screen), "Week 11");
    assert_eq!(by_class(&screen.html(), "archived").len(), 1);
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
