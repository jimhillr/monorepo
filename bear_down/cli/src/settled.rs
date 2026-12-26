//! Picks for a team that is out of the playoffs, as the app first draws it
//! (`Settled` in `web/src/settled.rs`): its own game, when it is and where
//! to watch it, in place of a ranking.

use std::fmt::Write as _;

use bear_down_core::kickoff::{self, Status};
use bear_down_core::names::{name, nickname};
use bear_down_core::nav::Place;
use bear_down_core::words::schedule::{matchup, pick_label};
use bear_down_core::words::settled as words;

use crate::clinch::Goal;
use crate::prerender::{escape, percent, watch_line};
use crate::rooting::Guide;

/// Whether the guide's team can no longer make the playoffs or, in them,
/// has been knocked out: by the rules where the guide says so, and only then
/// by the simulated seasons.
pub fn is_out(guide: &Guide) -> bool {
    let certain = guide.clinch.as_ref().and_then(|c| c.out(Goal::Playoffs));
    if let Some(out) = certain {
        return out;
    }
    guide.focus.odds.playoffs <= 0.0 || (guide.round.is_some() && guide.focus.odds.champion <= 0.0)
}

/// The team's own game.
struct OwnGame<'a> {
    id: &'a str,
    matchup: String,
    gameday: &'a str,
    gametime: Option<&'a str>,
    chance: Option<String>,
}

/// This week's own game while the guide lists it, then the next one in the
/// watch plan; none in the playoffs or once the season is over.
fn own_game(guide: &Guide, now: f64) -> Option<OwnGame<'_>> {
    if guide.round.is_some() {
        return None;
    }
    let team = &guide.team;
    let this_week = guide
        .games
        .iter()
        .find(|g| g.away == *team || g.home == *team)
        .map(|g| OwnGame {
            id: &g.id,
            matchup: matchup(&g.away, &g.home),
            gameday: &g.gameday,
            gametime: g.gametime.as_deref(),
            chance: Some(words::chance_line(
                nickname(&g.home),
                &percent(g.home_win_probability),
                match g.odds_source.as_str() {
                    "line" => Some("betting line"),
                    "elo" => Some("Elo, no line yet"),
                    _ => None,
                },
            )),
        });
    this_week.or_else(|| {
        let games = &guide.watch.as_ref()?.in_market.games;
        games
            .iter()
            .find(|g| kickoff::status(&g.gameday, g.gametime.as_deref(), now) != Status::Played)
            .map(|g| OwnGame {
                id: &g.id,
                matchup: matchup(&g.away, &g.home),
                gameday: &g.gameday,
                gametime: g.gametime.as_deref(),
                chance: None,
            })
    })
}

/// What goes in the games column.
pub fn body(guide: &Guide, now: f64) -> String {
    let game = own_game(guide, now);
    let mut html = format!(
        "<p class=\"status settled-line\">{}</p>\n",
        escape(&words::out_line(nickname(&guide.team), game.is_some()))
    );
    if let Some(game) = game {
        let _ = writeln!(
            html,
            "<ol class=\"picks\">\n{}</ol>",
            card(guide, &game, now)
        );
    }
    let _ = writeln!(
        html,
        "<p class=\"status settled-next\"><a href=\"{}\">{}</a></p>",
        Place::Schedule.href(Some(&guide.team)),
        words::SCHEDULE_LINK
    );
    html
}

/// The own game's card (`OwnCard`), as the clock has it at `now`; live
/// scores need the app.
fn card(guide: &Guide, game: &OwnGame<'_>, now: f64) -> String {
    let status = kickoff::status(game.gameday, game.gametime, now);
    let played = status == Status::Played;
    let mut meta = kickoff::game_label(game.id, game.gameday, game.gametime);
    if let Some(chance) = &game.chance {
        meta = format!("{meta} \u{b7} {chance}");
    }
    let mut html = format!(
        "<li class=\"{}\" data-game=\"{}\"><div class=\"game-main\"><div class=\"matchup\"><div class=\"teams\"><h3 class=\"game-name\">{}</h3>",
        if played {
            "game played"
        } else {
            "game top-pick"
        },
        escape(game.id),
        escape(&game.matchup),
    );
    if status == Status::InProgress {
        html += "<span class=\"ds-pill live\">In progress</span>";
    }
    let _ = write!(
        html,
        "</div><span class=\"ds-num meta\">{}</span>",
        escape(&meta)
    );
    if let Some(line) = watch_line(guide, game.id) {
        let _ = write!(
            html,
            "<span class=\"watch-on\">Watch: {} \u{b7} <a class=\"watch-link\" href=\"{}\">Watch plan</a></span>",
            escape(&line),
            Place::Watch.href(Some(&guide.team))
        );
    }
    html += "</div><div class=\"pick\">";
    if played {
        html += "<span class=\"ds-pill root\">Played, updating soon</span>";
    } else {
        let _ = write!(
            html,
            "<span class=\"ds-pill root\" data-tone=\"accent\">{}</span>",
            escape(&pick_label(name(&guide.team), false))
        );
    }
    html += "</div></div></li>\n";
    html
}
