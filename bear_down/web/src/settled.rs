//! Picks for a team that is out of the playoffs: its own game, when it is
//! and where to watch it, with no ranking, since no game
//! can change its odds. `cli/src/settled.rs` draws the same page before the
//! app runs; both take their words from `bear_down_core::words::settled`.

use bear_down_core::kickoff::{self, Status};
use bear_down_core::words::schedule::{matchup, pick_label};
use bear_down_core::words::settled as words;
use dioxus::prelude::*;

use crate::data::Rooting;
use crate::game_links::{GameLinks, listen_way};
use crate::live::Score;
use crate::view::{self, Place};
use crate::{teams, watch, watch_view};

/// The team's own game, from the week's games or, once this week's is in
/// the guide, from the rest of its schedule in the watch plan.
#[derive(Clone, Debug, PartialEq)]
pub struct OwnGame {
    pub id: String,
    pub matchup: String,
    gameday: String,
    gametime: Option<String>,
    away: String,
    home: String,
}

/// The game to show at `now_ms`: this week's while the guide lists it, then
/// the next one. `None` in the playoffs, which the team isn't in, and once
/// its season is over.
pub fn own_game(rooting: &Rooting, now_ms: f64) -> Option<OwnGame> {
    if rooting.round.is_some() {
        return None;
    }
    let team = &rooting.team;
    let this_week = rooting
        .games
        .iter()
        .find(|g| g.away == *team || g.home == *team)
        .map(|g| OwnGame {
            id: g.id.clone(),
            matchup: matchup(&g.away, &g.home),
            gameday: g.gameday.clone(),
            gametime: g.gametime.clone(),
            away: g.away.clone(),
            home: g.home.clone(),
        });
    this_week.or_else(|| {
        let games = &rooting.watch.as_ref()?.in_market.games;
        games
            .iter()
            .find(|g| kickoff::status(&g.gameday, g.gametime.as_deref(), now_ms) != Status::Played)
            .map(|g| OwnGame {
                id: g.id.clone(),
                matchup: matchup(&g.away, &g.home),
                gameday: g.gameday.clone(),
                gametime: g.gametime.clone(),
                away: g.away.clone(),
                home: g.home.clone(),
            })
    })
}

/// The games column of a team that is out.
#[component]
pub fn Settled(
    rooting: Rooting,
    /// This week's guide, not a past week's.
    live: bool,
    /// The page's clock, in ms since the epoch.
    now: f64,
    /// The own game's live score, when there is a fresh one.
    score: Option<Score>,
    prefs: watch_view::Prefs,
) -> Element {
    let game = own_game(&rooting, now);
    let line = words::out_line(teams::nickname(&rooting.team), game.is_some());
    rsx! {
        p { class: "status settled-line", "{line}" }
        if let Some(game) = game {
            ol { class: "picks",
                OwnCard { rooting, game, live, now, score, prefs }
            }
        }
        if live {
            p { class: "status settled-next",
                a {
                    href: "{view::href(Place::Schedule)}",
                    onclick: move |event: MouseEvent| {
                        event.prevent_default();
                        view::show(prefs.view, Place::Schedule);
                    },
                    "{words::SCHEDULE_LINK}"
                }
            }
        }
    }
}

/// The team's own game, drawn like a pick (`GameRow`) without a rank or a
/// swing: there is nothing to rank it by.
#[component]
fn OwnCard(
    rooting: Rooting,
    game: OwnGame,
    live: bool,
    now: f64,
    score: Option<Score>,
    prefs: watch_view::Prefs,
) -> Element {
    let status = match &score {
        _ if !live => Status::Upcoming,
        Some(score) if score.on => Status::InProgress,
        Some(_) => Status::Played,
        None => kickoff::status(&game.gameday, game.gametime.as_deref(), now),
    };
    let played = status == Status::Played;
    let meta = kickoff::game_label(&game.id, &game.gameday, game.gametime.as_deref());
    let watch_on = rooting
        .watch
        .as_ref()
        .filter(|_| live)
        .and_then(|plan| watch::guide_line(plan, &game.id, (prefs.in_market)()));
    let pick = pick_label(teams::name(&rooting.team), false);
    let listen = (!played)
        .then_some((game.away.as_str(), game.home.as_str()))
        .and_then(|sides| {
            listen_way(
                &game.gameday,
                game.gametime.as_deref(),
                sides,
                &rooting.team,
                (prefs.in_market)(),
                now,
            )
        });
    rsx! {
        li {
            class: if played { "game played" } else { "game top-pick" },
            "data-game": "{game.id}",
            div { class: "game-main",
                div { class: "matchup",
                    div { class: "teams",
                        h3 { class: "game-name", "{game.matchup}" }
                        if score.is_none() && status == Status::InProgress {
                            span { class: "ds-pill live", "In progress" }
                        }
                    }
                    if let Some(score) = &score {
                        span { class: if score.on { "ds-num live-score on" } else { "ds-num live-score" },
                            "{score.line} · {score.detail}"
                            if score.delayed {
                                " "
                                span { class: "ds-pill delayed", "Delayed" }
                            }
                        }
                    }
                    span { class: "ds-num meta", "{meta}" }
                    if let Some(line) = watch_on {
                        span { class: "watch-on",
                            "Watch: {line} · "
                            watch_view::WatchLink { prefs, text: "Watch plan".to_string() }
                        }
                    }
                    GameLinks { id: game.id.clone(), team: rooting.team.clone(), listen }
                }
                div { class: "pick",
                    if played {
                        span { class: "ds-pill root", "Played, updating soon" }
                    } else {
                        span { class: "ds-pill root", "data-tone": "accent", "{pick}" }
                    }
                }
            }
        }
    }
}
