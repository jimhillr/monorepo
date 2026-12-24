//! Picks for a team that is out of the playoffs: its own game and where to
//! go next, in place of a ranking of games that can't change its season.
//! For `web/src/settled.rs` and `cli/src/settled.rs`, which each draw it
//! from `rooting.json`.

/// The link to the menu's Schedule under the team's own game.
pub const SCHEDULE_LINK: &str = "See every game this week";

/// Why there is no ranking, and what is left to play for: `plays` when the
/// team has a game to show.
pub fn out_line(nickname: &str, plays: bool) -> String {
    let left = if plays {
        "no result can change their chances. Now they play for pride."
    } else {
        "there is nothing left to root for this season."
    };
    format!("The {nickname} have been eliminated from the playoffs, so {left}")
}

/// The home team's win chance on a card, with where it comes from when the
/// guide says: "Eagles 27% to win (betting line)".
pub fn chance_line(home: &str, chance: &str, source: Option<&str>) -> String {
    match source {
        Some(source) => format!("{home} {chance} to win ({source})"),
        None => format!("{home} {chance} to win"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_team_that_is_out_plays_for_pride_while_it_has_a_game() {
        assert_eq!(
            out_line("Eagles", true),
            "The Eagles have been eliminated from the playoffs, so no result can change their chances. Now they play for pride."
        );
        assert_eq!(
            out_line("Bears", false),
            "The Bears have been eliminated from the playoffs, so there is nothing left to root for this season."
        );
    }

    #[test]
    fn the_chance_names_its_source_when_there_is_one() {
        assert_eq!(
            chance_line("Eagles", "27%", Some("betting line")),
            "Eagles 27% to win (betting line)"
        );
        assert_eq!(chance_line("Eagles", "27%", None), "Eagles 27% to win");
    }
}
