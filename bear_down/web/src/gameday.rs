//! The header at the top of the scoreboard, worked out in the browser from
//! the guide's schedule so it is right on the day (`bear_down_core::gameday`,
//! which the prerendered page shares).

use crate::data::Rooting;
use crate::teams;
pub use bear_down_core::gameday::Header;
use bear_down_core::gameday::{Fixture, Schedule};
#[cfg(test)]
use bear_down_core::kickoff;

/// The header for the guide at `now_ms`, or `None` when there is nothing
/// to say (no game left and no recent win).
pub fn header(rooting: &Rooting, now_ms: f64) -> Option<Header> {
    let week = rooting.games.iter().map(|g| Fixture {
        id: &g.id,
        gameday: &g.gameday,
        gametime: g.gametime.as_deref(),
        home: &g.home,
        away: &g.away,
    });
    let rest = rooting.watch.iter().flat_map(|w| {
        w.in_market.games.iter().map(|g| Fixture {
            id: &g.id,
            gameday: &g.gameday,
            gametime: g.gametime.as_deref(),
            home: &g.home,
            away: &g.away,
        })
    });
    let schedule = Schedule {
        team: &rooting.team,
        games: week.chain(rest).collect(),
        banner: rooting
            .banner
            .as_ref()
            .map(|b| (b.headline.as_str(), b.lines.as_slice())),
        // The banner's days count from the team's own win (BEAR-023). An
        // older guide doesn't have its day, so there it is the league's
        // latest game.
        latest_gameday: rooting
            .banner
            .as_ref()
            .and_then(|b| b.gameday.as_deref())
            .or(rooting.latest_game.as_ref().map(|g| g.gameday.as_str())),
        nickname: teams::nickname,
    };
    bear_down_core::gameday::header(&schedule, now_ms)
}

#[cfg(test)]
mod tests {
    use super::*;

    const HOUR: f64 = 3_600_000.0;
    // The committed guide: the Bears beat the Lions on Thanksgiving,
    // 2026-11-26, and its week's games are all on 2026-11-26 to 11-30.
    const SAMPLE: &str = include_str!("../public/rooting.json");

    fn guide() -> Rooting {
        match Rooting::parse(SAMPLE) {
            Ok(rooting) => rooting,
            Err(error) => panic!("sample should parse: {error}"),
        }
    }

    /// The guide with one more game: `away` at `home` on `day` at `time`.
    fn with_game(away: &str, home: &str, day: &str, time: &str) -> Rooting {
        let mut rooting = guide();
        let mut game = rooting.games[0].clone();
        game.id = format!("2026_14_{away}_{home}");
        game.gameday = day.to_string();
        game.gametime = Some(time.to_string());
        game.away = away.to_string();
        game.home = home.to_string();
        rooting.games.push(game);
        rooting
    }

    fn at(day: &str, time: &str) -> f64 {
        kickoff::kickoff_ms(day, Some(time)).unwrap_or(f64::NAN)
    }

    fn shown(rooting: &Rooting, now_ms: f64) -> Header {
        match header(rooting, now_ms) {
            Some(header) => header,
            None => panic!("no header at {now_ms}"),
        }
    }

    #[test]
    fn gameday_is_hype_for_the_game() {
        let r = with_game("JAX", "CHI", "2026-12-06", "13:00");
        let morning = header(&r, at("2026-12-06", "09:00"));
        assert_eq!(
            morning,
            Some(Header {
                headline: "Gameday! Bears vs Jaguars.".to_string(),
                lines: vec!["Kickoff Sun, Dec 6 · 1:00 PM ET.".to_string()],
                cry: Some("Bear Down!".to_string()),
            })
        );
        let live = shown(&r, at("2026-12-06", "14:30"));
        assert_eq!(live.headline, "Game on! Bears vs Jaguars.");
        assert_eq!(live.lines, vec!["Kicked off Sun, Dec 6 · 1:00 PM ET."]);
    }

    #[test]
    fn works_for_any_team_with_its_own_cry() {
        let mut r = with_game("JAX", "CHI", "2026-12-06", "13:00");
        r.team = "JAX".to_string();
        let h = shown(&r, at("2026-12-06", "09:00"));
        assert_eq!(h.headline, "Gameday! Jaguars at Bears.");
        assert_eq!(h.cry.as_deref(), Some("DUUUVAL!"));
        let mut rams = with_game("LA", "SF", "2026-12-06", "16:25");
        rams.team = "LA".to_string();
        let h = shown(&rams, at("2026-12-06", "09:00"));
        assert_eq!(h.headline, "Gameday! Rams at 49ers.");
        assert_eq!(h.cry.as_deref(), Some("Whose House? Rams House!"));
    }

    #[test]
    fn a_win_banner_shows_for_a_few_days_then_the_next_game() {
        let r = with_game("CHI", "BUF", "2026-12-13", "13:00");
        // Two days after the Thanksgiving win: the banner.
        let h = shown(&r, at("2026-11-28", "12:00"));
        assert_eq!(h.headline, "Bears win! Chicago 39, Lions 35.");
        assert_eq!(h.cry, None);
        // Ten days later the win is stale: the next game instead.
        let h = shown(&r, at("2026-12-06", "12:00"));
        assert_eq!(h.headline, "Next up: Bears at Bills.");
        assert_eq!(h.lines, vec!["Sun, Dec 13 · 1:00 PM ET."]);
        assert_eq!(h.cry.as_deref(), Some("Bear Down!"));
    }

    #[test]
    fn a_later_game_between_other_teams_does_not_keep_the_win_up() {
        let mut r = with_game("CHI", "BUF", "2026-12-13", "13:00");
        let Some(banner) = r.banner.as_mut() else {
            panic!("the sample has a win");
        };
        assert_eq!(banner.gameday.as_deref(), Some("2026-11-26"));
        let Some(latest) = r.latest_game.as_mut() else {
            panic!("the sample has a latest game");
        };
        latest.gameday = "2026-11-30".to_string();
        // Three days from Thursday's win: up on Saturday, gone on Sunday,
        // though Monday's game between others is the latest one.
        assert_eq!(shown(&r, at("2026-11-28", "23:00")).cry, None);
        let h = shown(&r, at("2026-11-29", "00:30"));
        assert_eq!(h.headline, "Next up: Bears at Bills.");
        assert_eq!(shown(&r, at("2026-12-01", "12:00")).headline, h.headline);
        // A guide from before the day was kept counts from the latest game.
        r.banner.as_mut().map(|b| b.gameday.take());
        assert_eq!(shown(&r, at("2026-12-01", "12:00")).cry, None);
    }

    #[test]
    fn a_finished_game_gives_way_to_the_next_one() {
        let mut r = with_game("JAX", "CHI", "2026-12-06", "13:00");
        let mut next = r.games[r.games.len() - 1].clone();
        next.gameday = "2026-12-13".to_string();
        next.away = "CHI".to_string();
        next.home = "BUF".to_string();
        r.games.push(next);
        // Five hours after kickoff the game is over.
        let h = shown(&r, at("2026-12-06", "13:00") + 5.0 * HOUR);
        assert_eq!(h.headline, "Next up: Bears at Bills.");
    }

    #[test]
    fn nothing_to_say_without_a_game_or_a_recent_win() {
        let r = guide();
        assert_eq!(header(&r, at("2026-12-20", "12:00")), None);
    }
}
