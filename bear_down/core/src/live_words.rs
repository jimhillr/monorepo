//! How a live score is worded (BEAR-015), shared by the page
//! (`web/src/live.rs`) and the live Worker's first answer
//! (`live/src/first.rs`), so the score a fan sees before the app has started
//! reads the same once it has.

use crate::names::nickname;

/// "Lions 17, Vikings 14", away first as the cards list them.
#[must_use]
pub fn line(away: &str, away_score: u16, home: &str, home_score: u16) -> String {
    format!(
        "{} {away_score}, {} {home_score}",
        nickname(away),
        nickname(home)
    )
}

/// "Q3 4:12", "Halftime", "Final (OT)" or "Final, being checked"; `None` for
/// a game with no score to show. `state` and `final_check` are as
/// `bear-down-live/1` names them.
#[must_use]
pub fn detail(state: &str, period: u8, clock: &str, final_check: &str) -> Option<String> {
    Some(match state {
        "final" if final_check == "disputed" => "Final, being checked".to_string(),
        "final" if period > 4 => "Final (OT)".to_string(),
        "final" => "Final".to_string(),
        "halftime" => "Halftime".to_string(),
        "in_progress" => period_clock(period, clock),
        _ => return None,
    })
}

/// A score as a card shows it: "Lions 17, Vikings 14 · Q3 4:12".
#[must_use]
pub fn card(line: &str, detail: &str) -> String {
    format!("{line} \u{b7} {detail}")
}

/// "Q3 4:12", "OT 2:00", or the quarter alone when the clock is stopped.
fn period_clock(period: u8, clock: &str) -> String {
    let period = match period {
        0 => return "Kicked off".to_string(),
        1..=4 => format!("Q{period}"),
        5 => "OT".to_string(),
        n => format!("{}OT", n - 4),
    };
    if clock.is_empty() {
        period
    } else {
        format!("{period} {clock}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn words_every_state_of_a_game() {
        let said = |state, period, clock, check| detail(state, period, clock, check);
        assert_eq!(
            said("in_progress", 3, "4:12", "").as_deref(),
            Some("Q3 4:12")
        );
        assert_eq!(
            said("in_progress", 5, "2:00", "").as_deref(),
            Some("OT 2:00")
        );
        assert_eq!(said("in_progress", 6, "", "").as_deref(), Some("2OT"));
        assert_eq!(
            said("in_progress", 0, "", "").as_deref(),
            Some("Kicked off")
        );
        assert_eq!(said("halftime", 2, "", "").as_deref(), Some("Halftime"));
        assert_eq!(said("final", 4, "", "unchecked").as_deref(), Some("Final"));
        assert_eq!(said("final", 5, "", "").as_deref(), Some("Final (OT)"));
        assert_eq!(
            said("final", 4, "", "disputed").as_deref(),
            Some("Final, being checked")
        );
        assert_eq!(said("scheduled", 0, "", ""), None);
        assert_eq!(said("off", 2, "", ""), None);
        assert_eq!(
            card(&line("DET", 17, "MIN", 14), "Halftime"),
            "Lions 17, Vikings 14 \u{b7} Halftime"
        );
    }
}
