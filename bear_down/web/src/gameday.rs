//! The header at the top of the scoreboard, worked out in the browser from
//! the guide's schedule so it is right on the day, not only on the night of
//! the last build (Jim, 2026-12-06: "replace our header about lions win with
//! something relevant since it's gameday ... generic for all teams").
//!
//! On the team's game day it is hype for that game: the opponent, kickoff
//! and the team's rallying cry (`cries.rs`), then "Game on!" once it kicks
//! off. Other days it is the nightly build's win banner for a few days
//! after a win, then the team's next game. Its colours are the team's,
//! since the header uses the theme's accent (decision 0012).

use crate::cries;
use crate::data::Rooting;
use crate::kickoff::{self, Status};
use crate::teams;

const DAY_MS: f64 = 24.0 * 60.0 * 60.0 * 1000.0;

/// How long a win banner stays up after the game, before the next game
/// takes the header.
const WIN_DAYS: f64 = 3.0;

/// What the header shows.
#[derive(Clone, Debug, PartialEq)]
pub struct Header {
    pub headline: String,
    pub lines: Vec<String>,
    /// The team's rallying cry, shown large; `None` for the win banner,
    /// which the nightly build words.
    pub cry: Option<String>,
}

/// One of the team's games, as the header needs it.
#[derive(Clone, Debug, PartialEq)]
struct Matchup {
    gameday: String,
    gametime: Option<String>,
    home: bool,
    opponent: String,
}

/// The team's earliest game not yet over at `now_ms`, from the week's
/// games and the remaining schedule in the `watch` section.
fn next_game(rooting: &Rooting, now_ms: f64) -> Option<Matchup> {
    let team = rooting.team.as_str();
    let week = rooting
        .games
        .iter()
        .map(|g| (&g.gameday, &g.gametime, &g.home, &g.away));
    let rest = rooting.watch.iter().flat_map(|w| {
        w.in_market
            .games
            .iter()
            .map(|g| (&g.gameday, &g.gametime, &g.home, &g.away))
    });
    week.chain(rest)
        .filter(|(_, _, home, away)| home.as_str() == team || away.as_str() == team)
        .filter(|(day, time, _, _)| {
            kickoff::status(day, time.as_deref(), now_ms) != Status::Played
                && !day_over(day, now_ms)
        })
        .min_by(|a, b| (a.0, a.1).cmp(&(b.0, b.1)))
        .map(|(day, time, home, away)| Matchup {
            gameday: day.clone(),
            gametime: time.clone(),
            home: home.as_str() == team,
            opponent: if home.as_str() == team { away } else { home }.clone(),
        })
}

/// Midnight US Eastern at the start of `gameday`.
fn day_start(gameday: &str) -> Option<f64> {
    kickoff::kickoff_ms(gameday, Some("00:00"))
}

fn day_over(gameday: &str, now_ms: f64) -> bool {
    day_start(gameday).is_some_and(|start| now_ms >= start + DAY_MS)
}

fn is_today(gameday: &str, now_ms: f64) -> bool {
    day_start(gameday).is_some_and(|start| now_ms >= start && now_ms < start + DAY_MS)
}

/// The cry as a shout: "Bear Down!", "Whose House? Rams House!".
fn shout(team: &str) -> String {
    let words = cries::words(team);
    if words.ends_with(['!', '?']) {
        words.to_string()
    } else {
        format!("{words}!")
    }
}

/// The header for the guide at `now_ms`, or `None` when there is nothing
/// to say (no game left and no recent win).
pub fn header(rooting: &Rooting, now_ms: f64) -> Option<Header> {
    let team = rooting.team.as_str();
    let next = next_game(rooting, now_ms);
    let matchup = |game: &Matchup| {
        format!(
            "{} {} {}",
            teams::nickname(team),
            if game.home { "vs" } else { "at" },
            teams::nickname(&game.opponent)
        )
    };
    let hype = |headline: String, line: String| Header {
        headline,
        lines: vec![line],
        cry: Some(shout(team)),
    };
    if let Some(game) = &next {
        let time = game.gametime.as_deref();
        match kickoff::status(&game.gameday, time, now_ms) {
            Status::InProgress => {
                return Some(hype(
                    format!("Game on! {}.", matchup(game)),
                    format!("Kicked off {}.", kickoff::label(&game.gameday, time)),
                ));
            }
            Status::Upcoming if is_today(&game.gameday, now_ms) => {
                return Some(hype(
                    format!("Gameday! {}.", matchup(game)),
                    format!("Kickoff {}.", kickoff::label(&game.gameday, time)),
                ));
            }
            _ => {}
        }
    }
    let recent_win = rooting.banner.as_ref().filter(|_| {
        rooting.latest_game.as_ref().is_some_and(|latest| {
            day_start(&latest.gameday).is_some_and(|start| now_ms < start + WIN_DAYS * DAY_MS)
        })
    });
    if let Some(banner) = recent_win {
        return Some(Header {
            headline: banner.headline.clone(),
            lines: banner.lines.clone(),
            cry: None,
        });
    }
    next.map(|game| {
        hype(
            format!("Next up: {}.", matchup(&game)),
            format!(
                "{}.",
                kickoff::label(&game.gameday, game.gametime.as_deref())
            ),
        )
    })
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
