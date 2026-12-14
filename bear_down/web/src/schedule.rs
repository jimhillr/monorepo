//! The full schedule and streaming guide (BEAR-013): its own view of the
//! page (`?view=schedule`), the in-market or out-of-market choice in the
//! masthead, and the link to it from the rooting guide (Jim, 2026-12-06:
//! "make a second view for the full schedule and link to it from the
//! rooting guide").

use design_system_dioxus::{Icon, IconName};
use dioxus::prelude::*;

use crate::kickoff;
use crate::teams;
use crate::watch::{
    ChannelSource, Market, Offer, Watch, channel_source, dollars, game_line, plan, plan_deals,
    price, runner_up_line, save_in_market, schedule_in_query, step, with_schedule,
};

/// The page-wide choices the schedule needs, shared from `App`.
#[derive(Clone, Copy, PartialEq)]
pub struct Prefs {
    /// Whether the fan is in the team's home market, kept in this browser.
    pub in_market: Signal<bool>,
    /// Whether the schedule view is showing instead of the rooting guide.
    pub schedule: Signal<bool>,
}

/// Whether the page opens on the schedule view.
pub fn initial_schedule() -> bool {
    schedule_in_query(&search())
}

fn search() -> String {
    web_sys::window()
        .and_then(|window| window.location().search().ok())
        .unwrap_or_default()
}

/// Shows or leaves the schedule view, keeping it in the address so the link
/// can be shared, and goes to the top of the page.
pub fn show_schedule(mut schedule: Signal<bool>, on: bool) {
    schedule.set(on);
    let Some(window) = web_sys::window() else {
        return;
    };
    let path = window
        .location()
        .pathname()
        .unwrap_or_else(|_| "/".to_string());
    if let Ok(history) = window.history() {
        let url = format!("{path}{}", with_schedule(&search(), on));
        let _ = history.replace_state_with_url(&wasm_bindgen::JsValue::NULL, "", Some(&url));
    }
    window.scroll_to_with_x_and_y(0.0, 0.0);
}

/// "In market" or "Out of market" in the masthead, beside the team, with a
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
                    "You're in market if your local CBS and FOX stations are the {nick}' home stations, so their Sunday afternoon games are on your local channels. Anywhere else in the US, you're out of market."
                }
                if let Some(market) = market {
                    p { "{market.description}" }
                }
                p { class: "secondary",
                    "We never ask for your address or location. The answer stays in this browser."
                }
            }
        }
    }
}

/// The teaser and link above the rooting list.
#[component]
pub fn ScheduleLink(prefs: Prefs, text: String) -> Element {
    rsx! {
        a {
            class: "schedule-link",
            href: "{with_schedule(&search(), true)}",
            onclick: move |event: MouseEvent| {
                event.prevent_default();
                show_schedule(prefs.schedule, true);
            },
            "{text}"
        }
    }
}

/// The full schedule and streaming guide for the fan's answer.
#[component]
pub fn ScheduleView(
    prefs: Prefs,
    watch: Option<Watch>,
    team: String,
    /// The sponsor page, for a quiet note under the prices.
    sponsor: Option<String>,
) -> Element {
    let inside = (prefs.in_market)();
    let name = teams::name(&team).to_string();
    let nick = teams::nickname(&team).to_string();
    let back = rsx! {
        button {
            class: "back",
            onclick: move |_| show_schedule(prefs.schedule, false),
            "Back to the rooting guide"
        }
    };
    let Some(watch) = watch else {
        return rsx! {
            section { class: "watch", id: "watch",
                h2 { "{name}: full schedule and streaming guide" }
                p { class: "status", "The streaming guide isn't ready for this season yet." }
                {back}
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
    let place = if inside {
        format!("in the {} home market", watch.market.name)
    } else {
        "out of market".to_string()
    };

    rsx! {
        section { class: "watch", id: "watch", aria_labelledby: "watch-title",
            div { class: "watch-head",
                h2 { id: "watch-title", "{name}: full schedule and streaming guide" }
                {back}
            }
            p { class: "explain",
                "The cheapest way to watch the {nick}' remaining regular-season games at home with no antenna, for a fan {place}. Change in market or out of market at the top of the page."
            }
            if plan.games.is_empty() {
                p { class: "status", "No regular-season games left." }
            } else {
                p { class: "watch-total",
                    span { class: "ds-num ds-stat", "{dollars(plan.total_cents)}" }
                    " for {counted} of {plan.games.len()} games"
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
                                            span { class: "watch-source", "Channel set by the league's CBS and FOX rule" }
                                        },
                                        None => rsx! {},
                                    }
                                }
                            }
                        }
                        if unknown {
                            p { class: "status",
                                "Week 18's channels are set after week 17, so its game isn't counted yet."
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
                            h4 { class: "watch-deals-title", "Deals that may lower this" }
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
                            "Prices are before tax, with ads, without free trials. Deals aren't in the total, because who gets them depends on you. Prices change often: check before you buy. A monthly plan runs 30 days from the day you subscribe."
                        }
                        if let Some(url) = sponsor {
                            p { class: "privacy sponsor-note",
                                "Bear Down is free and earns nothing from these services. If this saved you money, you can "
                                a { href: "{url}", rel: "noopener", "sponsor Bear Down" }
                                "; the money goes only to the app."
                            }
                        }
                    }
                }
            }
        }
    }
}
