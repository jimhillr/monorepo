//! The week bar (BEAR-025): one picked week for every page, in the same spot
//! on each, with how far that week has come. The web app draws it
//! (`web/src/week_bar.rs`) on Picks, Schedule and Watch, and
//! `cli/src/prerender.rs` writes the same bar for the week being played, so
//! nothing moves when the app takes over (WEB-201). Standings, Injuries and
//! Stats have it from `cli/src/static_weeks.rs`.

/// The picker's name for a screen reader.
pub const PICKER: &str = "Week to show on every page";

/// The arrow to the week before, and the one after, at the end of the list.
pub const NO_EARLIER: &str = "No earlier week";
pub const NO_LATER: &str = "No later week";

/// A week in the picker: "Week 17".
pub fn option(week: u8) -> String {
    format!("Week {week}")
}

/// The week being played, in the picker: "Week 16 (now)", or "Wild card
/// round (now)", from the guide's heading ("Week 16, 2026 season").
pub fn now_option(when: &str) -> String {
    let name = when.split_once(", ").map_or(when, |(name, _)| name);
    format!("{name} (now)")
}

/// An arrow's name: "Go to week 17".
pub fn go_to(option: &str) -> String {
    match option.strip_prefix("Week ") {
        Some(week) => format!("Go to week {week}"),
        None => format!("Go to {option}"),
    }
}

/// How far the week has come: "Starts Dec 31", "14 of 16 played" or
/// "Final". `first_day` is the day of its first game; empty for a week
/// without games.
pub fn status(finals: usize, total: usize, first_day: &str) -> String {
    match finals {
        _ if total == 0 => String::new(),
        0 => {
            // Without the weekday, so a phone fits it beside the picker.
            let day = first_day.split_once(", ").map_or(first_day, |(_, day)| day);
            format!("Starts {day}")
        }
        n if n >= total => "Final".to_string(),
        n => format!("{n} of {total} played"),
    }
}

/// The note on a week still to come. It names no count: the results the
/// picks were made from can be a few hours older than the live ones.
pub fn ahead_note(week: u8) -> String {
    format!(
        "Picks from the results so far. Games before week {week} are still to be played, so they can change."
    )
}

/// The team's game in the picked week, on Watch: "Week 17: Lions at Bears,
/// Sun, Jan 3 \u{b7} 4:25 PM ET. FOX".
pub fn own_game(week: u8, matchup: &str, when: &str, where_to_watch: Option<&str>) -> String {
    let game = format!("Week {week}: {matchup}, {when}.");
    match where_to_watch {
        Some(channel) => format!("{game} {channel}"),
        None => game,
    }
}

/// The same once it is over: "Week 12: Bears 27, Lions 20. The plan below is
/// for the games still to come."
pub fn own_final(week: u8, score: &str) -> String {
    format!("Week {week}: {score}. The plan below is for the games still to come.")
}

/// A week the team doesn't play in.
pub fn bye(week: u8, nick: &str) -> String {
    format!("Week {week}: the {nick} have a bye.")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_week_says_how_far_it_has_come() {
        let status = |finals, total| status(finals, total, "Thu, Dec 31");
        assert_eq!(status(0, 16), "Starts Dec 31");
        assert_eq!(status(14, 16), "14 of 16 played");
        assert_eq!(status(16, 16), "Final");
        assert_eq!(status(0, 0), "");
    }

    #[test]
    fn the_picker_and_its_arrows_name_their_weeks() {
        assert_eq!(now_option("Week 16, 2026 season"), "Week 16 (now)");
        assert_eq!(
            now_option("Wild card round, 2026 season"),
            "Wild card round (now)"
        );
        assert_eq!(go_to(&option(17)), "Go to week 17");
        assert_eq!(go_to("Week 16 (now)"), "Go to week 16 (now)");
        assert_eq!(go_to("Super Bowl (now)"), "Go to Super Bowl (now)");
    }

    #[test]
    fn watch_names_the_teams_game_in_the_picked_week() {
        assert_eq!(
            own_game(
                17,
                "Lions at Bears",
                "Sun, Jan 3 \u{b7} 4:25 PM ET",
                Some("FOX")
            ),
            "Week 17: Lions at Bears, Sun, Jan 3 \u{b7} 4:25 PM ET. FOX"
        );
        assert_eq!(bye(7, "Bears"), "Week 7: the Bears have a bye.");
    }
}
