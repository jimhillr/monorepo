//! The watch plan (BEAR-013): its own place in the menu (`/watch`,
//! decision 0021, prerendered into `watch.html` by `cli/src/places/watch.rs`,
//! which keeps its markup), with the in-market or out-of-market choice at
//! its top, and the link to it from the team's own game in the rooting
//! guide.

use design_system_dioxus::{Icon, IconName};
use dioxus::prelude::*;

use crate::kickoff;
use crate::teams;
use crate::view::{self, Place};
use crate::watch::{
    ChannelSource, Market, Offer, Watch, channel_source, dollars, flex_line, flex_warning,
    game_line, plan, plan_deals, price, robust_line, runner_up_line, save_in_market, step,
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
            span { class: "market-picker-label", "TV " }
            select {
                value: if inside { "in" } else { "out" },
                aria_label: "Are you in the {nick}' home TV market?",
                onchange: move |event| {
                    let value = event.value() == "in";
                    save_in_market(value);
                    in_market.set(value);
                },
                option { value: "in", selected: inside, "In market" }
                option { value: "out", selected: !inside, "Out of market" }
            }
        }
        details { class: "market-help",
            summary { aria_label: "Am I in market?", Icon { name: IconName::Help } }
            div { class: "market-help-body",
                p {
                    "In market: your local CBS and FOX carry the {nick}' Sunday afternoon games. Elsewhere in the US: out."
                }
                if let Some(market) = market {
                    p { "{market.description}" }
                }
                p { class: "secondary",
                    "We never ask for your address or location; the answer stays in this browser."
                }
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

/// The watch plan for the fan's answer.
#[component]
pub fn WatchView(
    prefs: Prefs,
    watch: Option<Watch>,
    team: String,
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
                h2 { "Watch the {nick}" }
                p { class: "status", "The watch plan isn't ready for this season yet." }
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
    // Flex risk (phase 5): the expected cost, each likely move with its
    // game, and the plan that covers them now.
    let flex_text = flex_line(&plan);
    let flex_games: Vec<(String, String)> = plan
        .flex
        .iter()
        .flat_map(|flex| flex.games.iter())
        .map(|moved| {
            let game = plan.games.iter().find(|game| game.id == moved.id);
            let matchup = game.map_or_else(
                || moved.id.clone(),
                |game| {
                    format!(
                        "{} at {}, {}",
                        teams::nickname(&game.away),
                        teams::nickname(&game.home),
                        kickoff::label(&game.gameday, None)
                    )
                },
            );
            (
                format!("{}-{}", moved.id, moved.window),
                format!("{matchup}: {}", flex_warning(moved)),
            )
        })
        .collect();
    let robust = plan.flex.as_ref().and_then(|flex| flex.robust.clone());
    let robust_text = robust_line(&plan);
    let place = if inside {
        format!("in the {} home market", watch.market.name)
    } else {
        "out of market".to_string()
    };

    rsx! {
        section { class: "watch", id: "watch", aria_labelledby: "watch-title",
            div { class: "watch-head",
                h2 { id: "watch-title", "Watch the {nick}" }
                {picker}
            }
            p { class: "explain",
                "The cheapest way to see every regular-season game left, no antenna, {place}."
            }
            if plan.games.is_empty() {
                p { class: "status", "No regular-season games left." }
            } else {
                p { class: "watch-total",
                    span { class: "ds-num ds-stat", "{dollars(plan.total_cents)}" }
                    " for {counted} of {plan.games.len()} games"
                }
                if let Some(text) = flex_text {
                    div { class: "watch-flex",
                        p { class: "watch-flex-total",
                            "{text}: the league can move a Sunday afternoon game to a night slot on another service."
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
                                            strong { "{kickoff::label(&subscription.start, None)}: " }
                                            "{step(subscription, &offers)}"
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                if let (Some(other), Some(text)) = (runner_up, runner_up_text) {
                    details { class: "watch-runner-up",
                        summary { "{text}" }
                        ol { class: "watch-plan runner-up-plan",
                            for subscription in other.subscriptions.iter() {
                                li { key: "{subscription.offer}-{subscription.start}",
                                    strong { "{kickoff::label(&subscription.start, None)}: " }
                                    "{step(subscription, &offers)}"
                                }
                            }
                        }
                        if !runner_up_prices.is_empty() {
                            ul { class: "watch-prices runner-up-prices",
                                for offer in runner_up_prices.iter() {
                                    li { key: "{offer.id}",
                                        "{offer.name}: {price(offer)}, checked {kickoff::label(&offer.checked, None)} ("
                                        a { href: "{offer.source}", rel: "noopener", "source" }
                                        ")"
                                    }
                                }
                            }
                        }
                    }
                }
                div { class: "watch-columns",
                    div { class: "watch-schedule",
                        h3 { "Game by game" }
                        ul { class: "watch-games",
                            for game in plan.games.iter() {
                                li { key: "{game.id}",
                                    span { class: "watch-when", "{kickoff::label(&game.gameday, game.gametime.as_deref())}" }
                                    span { class: "teams", "{teams::nickname(&game.away)} at {teams::nickname(&game.home)}" }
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
                                            span { class: "watch-source", "Set by the CBS and FOX rule" }
                                        },
                                        None => rsx! {},
                                    }
                                }
                            }
                        }
                        if unknown {
                            p { class: "status",
                                "Week 18 channels come after week 17, so it isn't counted yet."
                            }
                        }
                    }
                    if !plan.subscriptions.is_empty() {
                        div { class: "watch-steps",
                            h3 { "Subscribe and cancel" }
                            ol { class: "watch-plan",
                                for subscription in plan.subscriptions.iter() {
                                    li { key: "{subscription.offer}-{subscription.start}",
                                        strong { "{kickoff::label(&subscription.start, None)}: " }
                                        "{step(subscription, &offers)}"
                                    }
                                }
                            }
                        }
                    }
                    div { class: "watch-costs",
                        h3 { "Prices" }
                        ul { class: "watch-prices",
                            for offer in used.iter() {
                                li { key: "{offer.id}",
                                    "{offer.name}: {price(offer)}, checked {kickoff::label(&offer.checked, None)} ("
                                    a { href: "{offer.source}", rel: "noopener", "source" }
                                    ")"
                                    if !offer.note.is_empty() {
                                        " {offer.note}"
                                    }
                                }
                            }
                        }
                        if !deals.is_empty() {
                            h4 { class: "watch-deals-title", "Possible deals" }
                            ul { class: "watch-deals",
                                for deal in deals.iter() {
                                    li { key: "{deal.id}",
                                        "{deal.text} Checked {kickoff::label(&deal.checked, None)}"
                                        if let Some(ends) = &deal.ends {
                                            ", ends {kickoff::label(ends, None)}"
                                        }
                                        " ("
                                        a { href: "{deal.source}", rel: "noopener", "source" }
                                        ")."
                                    }
                                }
                            }
                        }
                        p { class: "privacy",
                            "Before tax, with ads, no free trials; a monthly plan runs 30 days. Deals aren't in the total: who gets them depends on you. Prices change: check before you buy."
                        }
                        if let Some(url) = sponsor {
                            p { class: "privacy sponsor-note",
                                "Bear Down earns nothing from these services. Saved money? You can "
                                a { href: "{url}", rel: "noopener", "sponsor Bear Down" }
                                "."
                            }
                        }
                    }
                }
            }
        }
    }
}
