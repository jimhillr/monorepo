//! Picks for a team that is out of the playoffs: its own game, when it is
//! and where to watch it, with no ranking and no goal tabs, since no game
//! can change its odds. `cli/src/settled.rs` draws the same page before the
//! app runs; both take their words from `bear_down_core::words::settled`.

use bear_down_core::kickoff::{self, Status};
use bear_down_core::words::schedule::{matchup, pick_label};
use bear_down_core::words::settled as words;
use dioxus::prelude::*;

use crate::data::{Rooting, percent};
use crate::live::Score;
use crate::view::{self, Place};
use crate::{pick_words, teams, watch, watch_view};

/// The team's own game, from the week's games or, once this week's is in
/// the guide, from the rest of its schedule in the watch plan.
#[derive(Clone, Debug, PartialEq)]
pub struct OwnGame {
    pub id: String,
    pub matchup: String,
    gameday: String,
    gametime: Option<String>,
    /// Who is favored, and the win chance behind a tap; only the week's
    /// games have them.
    odds: Option<Odds>,
}

/// The own game's chance: the home team's, and its line for the card.
#[derive(Clone, Debug, PartialEq)]
struct Odds {
    home: String,
    away: String,
    home_win_probability: f64,
    line: String,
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
            odds: Some(Odds {
                home: g.home.clone(),
                away: g.away.clone(),
                home_win_probability: g.home_win_probability,
                line: words::chance_line(
                    teams::nickname(&g.home),
                    &percent(g.home_win_probability),
                    g.odds_source_label(),
                ),
            }),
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
                odds: None,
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
    let mut meta = kickoff::game_label(&game.id, &game.gameday, game.gametime.as_deref());
    if let Some(odds) = &game.odds {
        let favorite =
            pick_words::favorite(status, odds.home_win_probability, &odds.home, &odds.away);
        meta = format!("{meta} \u{b7} {favorite}");
    }
    let watch_on = rooting
        .watch
        .as_ref()
        .filter(|_| live)
        .and_then(|plan| watch::guide_line(plan, &game.id, (prefs.in_market)()));
    let pick = pick_label(teams::name(&rooting.team), false);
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
                }
                div { class: "pick",
                    if played {
                        span { class: "ds-pill root", "Played, updating soon" }
                    } else {
                        span { class: "ds-pill root", "data-tone": "accent", "{pick}" }
                    }
                }
            }
            if let Some(odds) = &game.odds {
                details { class: "why-disclosure",
                    summary { "{pick_words::CHANCE}" }
                    p { class: "ds-num numbers", "{odds.line}" }
                }
            }
        }
    }
}
