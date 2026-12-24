//! The header at the top of the scoreboard (Jim, 2026-12-06: "replace our
//! header about lions win with something relevant since it's gameday ...
//! generic for all teams"). The web app works it out in the browser from
//! the guide's schedule, so it is right on the day, not only on the night
//! of the last build; `bear_down page` works it out at build time for the
//! prerendered page, so the page has the same header before the app runs.
//!
//! On the team's game day it is hype for that game: the opponent, kickoff
//! and the team's rallying cry ([`crate::cries`]), then "Game on!" once it
//! kicks off. Other days it is the nightly build's win banner for a few
//! days after a win, then the team's next game.

use crate::kickoff::{self, Status};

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

/// One game on the schedule, as the header needs it.
#[derive(Clone, Copy, Debug)]
pub struct Fixture<'a> {
    /// The nflverse game id.
    pub id: &'a str,
    pub gameday: &'a str,
    pub gametime: Option<&'a str>,
    pub home: &'a str,
    pub away: &'a str,
}

/// What the header is worked out from.
pub struct Schedule<'a> {
    /// The guide's team.
    pub team: &'a str,
    /// The week's games, then the rest of the team's schedule.
    pub games: Vec<Fixture<'a>>,
    /// The nightly build's win banner: headline and lines.
    pub banner: Option<(&'a str, &'a [String])>,
    /// The day of the latest game the guide includes.
    pub latest_gameday: Option<&'a str>,
    /// A team's nickname ("Bears") from its abbreviation.
    pub nickname: fn(&str) -> &str,
}

/// One of the team's games.
struct Matchup<'a> {
    id: &'a str,
    gameday: &'a str,
    gametime: Option<&'a str>,
    home: bool,
    opponent: &'a str,
}

/// The team's earliest game not yet over at `now_ms`.
fn next_game<'a>(schedule: &Schedule<'a>, now_ms: f64) -> Option<Matchup<'a>> {
    let team = schedule.team;
    schedule
        .games
        .iter()
        .filter(|g| g.home == team || g.away == team)
        .filter(|g| {
            kickoff::status(g.gameday, g.gametime, now_ms) != Status::Played
                && !day_over(g.gameday, now_ms)
        })
        .min_by(|a, b| (a.gameday, a.gametime).cmp(&(b.gameday, b.gametime)))
        .map(|g| Matchup {
            id: g.id,
            gameday: g.gameday,
            gametime: g.gametime,
            home: g.home == team,
            opponent: if g.home == team { g.away } else { g.home },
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
    let words = crate::cries::words(team);
    if words.ends_with(['!', '?']) {
        words.to_string()
    } else {
        format!("{words}!")
    }
}

/// The header at `now_ms`, or `None` when there is nothing to say (no game
/// left and no recent win).
pub fn header(schedule: &Schedule<'_>, now_ms: f64) -> Option<Header> {
    let team = schedule.team;
    let nickname = schedule.nickname;
    let next = next_game(schedule, now_ms);
    let matchup = |game: &Matchup| {
        format!(
            "{} {} {}",
            nickname(team),
            if game.home { "vs" } else { "at" },
            nickname(game.opponent)
        )
    };
    let hype = |headline: String, line: String| Header {
        headline,
        lines: vec![line],
        cry: Some(shout(team)),
    };
    if let Some(game) = &next {
        match kickoff::status(game.gameday, game.gametime, now_ms) {
            Status::InProgress => {
                return Some(hype(
                    format!("Game on! {}.", matchup(game)),
                    format!(
                        "Kicked off {}.",
                        kickoff::game_label(game.id, game.gameday, game.gametime)
                    ),
                ));
            }
            Status::Upcoming
                if is_today(game.gameday, now_ms)
                    && !kickoff::day_not_set(game.id, game.gametime) =>
            {
                return Some(hype(
                    format!("Gameday! {}.", matchup(game)),
                    format!(
                        "Kickoff {}.",
                        kickoff::game_label(game.id, game.gameday, game.gametime)
                    ),
                ));
            }
            _ => {}
        }
    }
    let recent_win = schedule.banner.filter(|_| {
        schedule.latest_gameday.is_some_and(|day| {
            day_start(day).is_some_and(|start| now_ms < start + WIN_DAYS * DAY_MS)
        })
    });
    if let Some((headline, lines)) = recent_win {
        return Some(Header {
            headline: headline.to_string(),
            lines: lines.to_vec(),
            cry: None,
        });
    }
    next.map(|game| {
        hype(
            format!("Next up: {}.", matchup(&game)),
            format!(
                "{}.",
                kickoff::game_label(game.id, game.gameday, game.gametime)
            ),
        )
    })
}
