//! The watch plan (BEAR-013): its own place in the menu (`/watch`,
//! decision 0021, prerendered into `watch.html` by `cli/src/places/watch.rs`,
//! which keeps its markup; both take their words from
//! `bear_down_core::words::watch`), with the in-market or out-of-market choice at
//! its top, and the link to it from the team's own game in the rooting
//! guide.

use bear_down_core::listen::{self, Way};
use bear_down_core::words::listen as listen_words;
use bear_down_core::words::schedule::{matchup, score_line};
use bear_down_core::words::watch as words;
use bear_down_core::words::week as week_words;
use design_system_dioxus::{Icon, IconName};
use dioxus::prelude::*;

use crate::data::Rooting;
use crate::kickoff;
use crate::teams;
use crate::view::{self, Place};
use crate::watch::{
    ChannelSource, Fewer, Market, Offer, Plan, Watch, channel_source, cross_line, dollars,
    fewer_line, flex_game_line, flex_line, game_line, guide_line, misses_line, plan, plan_deals,
    price, robust_line, runner_up_line, save_in_market, step,
};

/// The page-wide choices the views share, from `App`.
#[derive(Clone, Copy, PartialEq)]
pub struct Prefs {
    /// Whether the fan is in the team's home market, kept in this browser.
    pub in_market: Signal<bool>,
    /// Which of the app's places is showing.
    pub view: Signal<Place>,
}

/// "In market" or "Out of market" at the top of the watch plan, with a
/// short help on which one you are. Remembered like the star.
#[component]
pub fn MarketPicker(prefs: Prefs, market: Option<Market>, team: String) -> Element {
    let mut in_market = prefs.in_market;
    let inside = in_market();
    let nick = teams::nickname(&team).to_string();
    rsx! {
        label { class: "market-picker",
            span { class: "market-picker-label", "{words::MARKET_LABEL}" }
            select {
                value: if inside { "in" } else { "out" },
                aria_label: "{words::market_question(&nick)}",
                onchange: move |event| {
                    let value = event.value() == "in";
                    save_in_market(value);
                    in_market.set(value);
                },
                option { value: "in", selected: inside, "{words::IN_MARKET}" }
                option { value: "out", selected: !inside, "{words::OUT_OF_MARKET}" }
            }
        }
        details { class: "market-help",
            summary { aria_label: "{words::MARKET_HELP_LABEL}", Icon { name: IconName::Help } }
            div { class: "market-help-body",
                p { "{words::market_help(&nick)}" }
                if let Some(market) = market {
                    p { "{market.description}" }
                }
                p { class: "secondary", "{words::NEVER_ASK}" }
            }
        }
    }
}

/// The link to the watch plan from the team's own game.
#[component]
pub fn WatchLink(prefs: Prefs, text: String) -> Element {
    rsx! {
        a {
            class: "watch-link",
            href: "{view::href(Place::Watch)}",
            onclick: move |event: MouseEvent| {
                event.prevent_default();
                view::show(prefs.view, Place::Watch);
            },
            "{text}"
        }
    }
}

/// The team's own game in another picked `week`, whose guide is `guide`:
/// when it is and who shows it, its final score, or that there is none.
/// `watch` is the live plan, which knows the channel of every game left.
pub fn week_line(
    guide: &Rooting,
    week: u8,
    watch: Option<&Watch>,
    in_market: bool,
) -> Option<String> {
    let Some(game) = guide.games.iter().find(|game| guide.own(game)) else {
        return Some(week_words::bye(week, teams::nickname(&guide.team)));
    };
    Some(match game.final_score {
        Some(score) => week_words::own_final(
            week,
            &score_line(&game.away, score.away, &game.home, score.home),
        ),
        None => week_words::own_game(
            week,
            &matchup(&game.away, &game.home),
            &kickoff::game_label(&game.id, &game.gameday, game.gametime.as_deref()),
            watch
                .and_then(|watch| guide_line(watch, &game.id, in_market))
                .as_deref(),
        ),
    })
}

/// The watch plan for the fan's answer.
#[component]
pub fn WatchView(
    prefs: Prefs,
    watch: Option<Watch>,
    team: String,
    /// The team's game in another picked week ([`week_line`]).
    #[props(default)]
    game: Option<String>,
    /// The sponsor page, for a quiet note under the prices.
    sponsor: Option<String>,
) -> Element {
    let inside = (prefs.in_market)();
    let nick = teams::nickname(&team).to_string();
    let market = watch.as_ref().map(|watch| watch.market.clone());
    let picker = rsx! {
        div { class: "watch-market",
            MarketPicker { prefs, market, team: team.clone() }
        }
    };
    let Some(watch) = watch else {
        return rsx! {
            section { class: "watch", id: "watch",
                h2 { "{words::heading(&nick)}" }
                if let Some(line) = game {
                    p { class: "watch-week", role: "status", "{line}" }
                }
                p { class: "status", "{words::NOT_READY}" }
            }
        };
    };
    let plan = plan(&watch, inside).clone();
    let counted = plan
        .games
        .iter()
        .filter(|game| game.watch != "unknown" && game.watch != "unavailable")
        .count();
    let unknown = plan.games.iter().any(|game| game.watch == "unknown");
    let offers = watch.offers.clone();
    let used: Vec<Offer> = watch
        .offers
        .iter()
        .filter(|offer| plan.subscriptions.iter().any(|s| s.offer == offer.id))
        .cloned()
        .collect();
    let deals = plan_deals(&watch, &plan);
    let runner_up = plan.runner_up.as_deref().cloned();
    let runner_up_text = runner_up_line(&plan, &offers);
    // Prices the runner-up buys that the plan above doesn't list.
    let runner_up_prices: Vec<Offer> = runner_up
        .as_ref()
        .map(|other| {
            offers
                .iter()
                .filter(|offer| {
                    other.subscriptions.iter().any(|s| s.offer == offer.id)
                        && !used.iter().any(|u| u.id == offer.id)
                })
                .cloned()
                .collect()
        })
        .unwrap_or_default();
    // Flex risk (phase 5): how many games could move and the most that
    // would cost, each move with its odds,
    // and the plan that covers them now.
    let flex_text = flex_line(&plan);
    let cross_text = cross_line(&plan);
    let flex_games: Vec<(String, String)> = plan
        .flex
        .iter()
        .flat_map(|flex| flex.games.iter())
        .map(|moved| {
            (
                format!("{}-{}", moved.id, moved.window),
                flex_game_line(moved, &plan),
            )
        })
        .collect();
    // Plans that show fewer games for less (Jim, 2026-12-22: "most games
    // for [minimum] cost").
    let fewer: Vec<Fewer> = plan.fewer.clone();
    let robust = plan.flex.as_ref().and_then(|flex| flex.robust.clone());
    let robust_text = robust_line(&plan);
    let explain = words::explain(inside.then_some(watch.market.name.as_str()));
    // Listening instead (BEAR-029): the best free way to hear each game.
    let ways: Vec<Option<Way>> = plan
        .games
        .iter()
        .map(|game| {
            listen::best(
                &game.gameday,
                game.gametime.as_deref(),
                &game.away,
                &game.home,
                &team,
                inside,
            )
        })
        .collect();
    let known: Vec<Way> = ways.iter().copied().flatten().collect();
    let listen_total = listen_words::total(&known, plan.games.len());
    let listen_paid = listen_words::paid(&known);

    rsx! {
        section { class: "watch", id: "watch", aria_labelledby: "watch-title",
            div { class: "watch-head",
                h2 { id: "watch-title", "{words::heading(&nick)}" }
                {picker}
            }
            if let Some(line) = game {
                p { class: "watch-week", role: "status", "{line}" }
            }
            p { class: "explain", "{explain}" }
            if plan.games.is_empty() {
                p { class: "status", "{words::NO_GAMES_LEFT}" }
            } else {
                p { class: "watch-total",
                    span { class: "ds-num ds-stat", "{dollars(plan.total_cents)}" }
                    "{words::total_tail(counted, plan.games.len())}"
                }
                div { class: "watch-listen",
                    h3 { "{listen_words::HEADING}" }
                    if let Some((price, tail)) = listen_total {
                        p { class: "watch-listen-total",
                            span { class: "ds-num ds-stat", "{price}" }
                            "{tail}"
                        }
                    } else {
                        p { class: "watch-listen-total", "{listen_words::NONE_FREE}" }
                    }
                    p { class: "watch-listen-how", "{listen_words::how(&known, inside, &team)}" }
                    if let Some(text) = listen_paid {
                        p { class: "watch-listen-how",
                            "{text} ("
                            a { href: "{listen::NFL_PLUS_SOURCE}", rel: "noopener", "source" }
                            ")"
                        }
                    }
                }
                if let Some(text) = flex_text {
                    div { class: "watch-flex",
                        p { class: "watch-flex-total",
                            "{text}{words::FLEX_TAIL}"
                        }
                        if !flex_games.is_empty() {
                            ul { class: "watch-flex-games",
                                for (key, line) in flex_games.iter() {
                                    li { key: "{key}", "{line}" }
                                }
                            }
                        }
                        if let (Some(other), Some(text)) = (robust, robust_text) {
                            details { class: "watch-flex-robust",
                                summary { "{text}" }
                                ol { class: "watch-plan robust-plan",
                                    for subscription in other.subscriptions.iter() {
                                        li { key: "{subscription.offer}-{subscription.start}",
                                            strong { "{words::step_date(&subscription.start)}" }
                                            "{step(subscription, &offers)}"
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                if let Some(text) = cross_text {
                    p { class: "watch-flex-cross", "{text}" }
                }
                if let (Some(other), Some(text)) = (runner_up, runner_up_text) {
                    details { class: "watch-runner-up",
                        summary { "{text}" }
                        ol { class: "watch-plan runner-up-plan",
                            for subscription in other.subscriptions.iter() {
                                li { key: "{subscription.offer}-{subscription.start}",
                                    strong { "{words::step_date(&subscription.start)}" }
                                    "{step(subscription, &offers)}"
                                }
                            }
                        }
                        if !runner_up_prices.is_empty() {
                            ul { class: "watch-prices runner-up-prices",
                                for offer in runner_up_prices.iter() {
                                    li { key: "{offer.id}",
                                        "{words::price_line(&offer.name, &price(offer), &offer.checked)} ("
                                        a { href: "{offer.source}", rel: "noopener", "source" }
                                        ")"
                                    }
                                }
                            }
                        }
                    }
                }
                if !fewer.is_empty() {
                    details { class: "watch-fewer",
                        summary { "{words::fewer_summary(fewer.len())}" }
                        ul { class: "watch-fewer-plans",
                            for (index, other) in fewer.iter().enumerate() {
                                FewerPlan { key: "{index}", fewer: other.clone(), plan: plan.clone(), offers: offers.clone(), inside }
                            }
                        }
                        p { class: "secondary", "{words::FEWER_NOTE}" }
                    }
                }
                div { class: "watch-columns",
                    div { class: "watch-schedule",
                        h3 { "{words::GAMES_HEADING}" }
                        ul { class: "watch-games",
                            for (game, way) in plan.games.iter().zip(ways) {
                                li { key: "{game.id}",
                                    span { class: "watch-when", "{kickoff::game_label(&game.id, &game.gameday, game.gametime.as_deref())}" }
                                    span { class: "teams", "{matchup(&game.away, &game.home)}" }
                                    span { class: "meta", "{game_line(game, inside, &offers)}" }
                                    match channel_source(game) {
                                        Some(ChannelSource::Checked { text, url: Some(url) }) => rsx! {
                                            span { class: "watch-source",
                                                "{text} ("
                                                a { href: "{url}", rel: "noopener", "source" }
                                                ")"
                                            }
                                        },
                                        Some(ChannelSource::Checked { text, url: None }) => rsx! {
                                            span { class: "watch-source", "{text}" }
                                        },
                                        Some(ChannelSource::Rule) => rsx! {
                                            span { class: "watch-source", "{words::RULE_SOURCE}" }
                                        },
                                        None => rsx! {},
                                    }
                                    if let Some(line) = way.and_then(listen_words::game_line) {
                                        span { class: "meta watch-listen-game",
                                            "{line.before}"
                                            a { href: "{line.url}", rel: "noopener", "{line.link}" }
                                            "{line.after}"
                                        }
                                    }
                                }
                            }
                        }
                        if unknown {
                            p { class: "status", "{words::WEEK_18_UNKNOWN}" }
                        }
                        p { class: "privacy", "{listen_words::checked_line()}" }
                    }
                    if !plan.subscriptions.is_empty() {
                        div { class: "watch-steps",
                            h3 { "{words::STEPS_HEADING}" }
                            ol { class: "watch-plan",
                                for subscription in plan.subscriptions.iter() {
                                    li { key: "{subscription.offer}-{subscription.start}",
                                        strong { "{words::step_date(&subscription.start)}" }
                                        "{step(subscription, &offers)}"
                                    }
                                }
                            }
                        }
                    }
                    div { class: "watch-costs",
                        h3 { "{words::PRICES_HEADING}" }
                        ul { class: "watch-prices",
                            for offer in used.iter() {
                                li { key: "{offer.id}",
                                    "{words::price_line(&offer.name, &price(offer), &offer.checked)} ("
                                    a { href: "{offer.source}", rel: "noopener", "source" }
                                    ")"
                                    if !offer.note.is_empty() {
                                        " {offer.note}"
                                    }
                                }
                            }
                        }
                        if !deals.is_empty() {
                            h4 { class: "watch-deals-title", "{words::DEALS_HEADING}" }
                            ul { class: "watch-deals",
                                for deal in deals.iter() {
                                    li { key: "{deal.id}",
                                        "{words::deal_line(&deal.text, &deal.checked, deal.ends.as_deref())} ("
                                        a { href: "{deal.source}", rel: "noopener", "source" }
                                        ")."
                                    }
                                }
                            }
                        }
                        p { class: "privacy", "{words::PRICES_NOTE}" }
                        if let Some(url) = sponsor {
                            p { class: "privacy sponsor-note",
                                "{words::SPONSOR_BEFORE}"
                                a { href: "{url}", rel: "noopener", "{words::SPONSOR_LINK}" }
                                "{words::SPONSOR_AFTER}"
                            }
                        }
                    }
                }
            }
        }
    }
}

/// One plan for fewer games: its price, games and services, what it
/// misses, the flexes that would take one of its games, and its steps.
#[component]
fn FewerPlan(fewer: Fewer, plan: Plan, offers: Vec<Offer>, inside: bool) -> Element {
    let flexes: Vec<(String, String)> = fewer
        .flex
        .iter()
        .map(|moved| {
            (
                format!("{}-{}-{}", moved.id, moved.window, moved.outlet),
                flex_game_line(moved, &plan),
            )
        })
        .collect();
    rsx! {
        li { class: "watch-fewer-plan",
            p { class: "watch-fewer-line", strong { "{fewer_line(&fewer, &plan, &offers)}" } }
            p { class: "watch-fewer-misses", "{misses_line(&fewer, &plan, inside)}" }
            if !flexes.is_empty() {
                ul { class: "watch-fewer-flex",
                    for (key, line) in flexes.iter() {
                        li { key: "{key}", "{line}" }
                    }
                }
            }
            ol { class: "fewer-plan",
                for subscription in fewer.subscriptions.iter() {
                    li { key: "{subscription.offer}-{subscription.start}",
                        strong { "{words::step_date(&subscription.start)}" }
                        "{step(subscription, &offers)}"
                    }
                }
            }
        }
    }
}
