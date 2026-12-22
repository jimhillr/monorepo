//! Watch (BEAR-013, decision 0021) as the app first draws it, for
//! `watch.html`: the cheapest way to watch the team's remaining games, in
//! market (the app's answer until a fan picks out of market), with the
//! in-or-out choice disabled until the app runs. The words are
//! `bear_down_core::words::watch`, shared with `WatchView` in
//! `web/src/watch_view.rs` and the helpers in `web/src/watch.rs`; only the
//! markup is here, and it mirrors the app's. `web/tests/prerender.spec.ts`
//! checks that the app's plan lands where this was and reads the same.

use std::fmt::Write as _;

use bear_down_core::kickoff;
use bear_down_core::names::nickname;
use bear_down_core::words::schedule::matchup;
use bear_down_core::words::watch::{self as words, ChannelSource, dollars};
use design_system_icons::{IconName, svg};

use crate::prerender::escape;
use crate::rooting::Guide;
use crate::watch::{FewerEntry, GameEntry, OfferEntry, PlanEntry, SubscriptionEntry, Watch};

/// The watch plan's section, for a fan in the team's home market.
pub fn body(guide: &Guide) -> String {
    let nick = nickname(&guide.team);
    let heading = escape(&words::heading(nick));
    let Some(watch) = &guide.watch else {
        return format!(
            "<section class=\"watch\" id=\"watch\"><h2>{heading}</h2><p class=\"status\">{}</p></section>\n",
            escape(words::NOT_READY)
        );
    };
    let plan = &watch.in_market;
    let offers = &watch.offers;
    let mut html = format!(
        "<section class=\"watch\" id=\"watch\" aria-labelledby=\"watch-title\"><div class=\"watch-head\"><h2 id=\"watch-title\">{heading}</h2><div class=\"watch-market\">{}</div></div>",
        market_picker(watch, nick)
    );
    let _ = write!(
        html,
        "<p class=\"explain\">{}</p>",
        escape(&words::explain(Some(&watch.market.name)))
    );
    if plan.games.is_empty() {
        let _ = writeln!(
            html,
            "<p class=\"status\">{}</p></section>",
            escape(words::NO_GAMES_LEFT)
        );
        return html;
    }
    let counted = plan
        .games
        .iter()
        .filter(|game| game.watch != "unknown" && game.watch != "unavailable")
        .count();
    let _ = write!(
        html,
        "<p class=\"watch-total\"><span class=\"ds-num ds-stat\">{}</span>{}</p>",
        dollars(plan.total_cents),
        escape(&words::total_tail(counted, plan.games.len()))
    );
    let used: Vec<&OfferEntry> = offers
        .iter()
        .filter(|offer| plan.subscriptions.iter().any(|s| s.offer == offer.id))
        .collect();
    if let (Some(other), Some(text)) = (plan.runner_up.as_deref(), runner_up_line(plan, offers)) {
        let _ = write!(
            html,
            "<details class=\"watch-runner-up\"><summary>{}</summary><ol class=\"watch-plan runner-up-plan\">{}</ol>",
            escape(&text),
            steps(&other.subscriptions, offers)
        );
        let extra: Vec<&OfferEntry> = offers
            .iter()
            .filter(|offer| {
                other.subscriptions.iter().any(|s| s.offer == offer.id)
                    && !used.iter().any(|u| u.id == offer.id)
            })
            .collect();
        if !extra.is_empty() {
            html += "<ul class=\"watch-prices runner-up-prices\">";
            for offer in extra {
                html += &price_item(offer, false);
            }
            html += "</ul>";
        }
        html += "</details>";
    }
    html += &fewer(plan, offers);
    let _ = write!(
        html,
        "<div class=\"watch-columns\"><div class=\"watch-schedule\"><h3>{}</h3><ul class=\"watch-games\">",
        escape(words::GAMES_HEADING)
    );
    for game in &plan.games {
        let _ = write!(
            html,
            "<li><span class=\"watch-when\">{}</span><span class=\"teams\">{}</span><span class=\"meta\">{}</span>{}</li>",
            escape(&kickoff::label(&game.gameday, game.gametime.as_deref())),
            escape(&matchup(&game.away, &game.home)),
            escape(&words::game_line(
                &game.watch,
                offers
                    .iter()
                    .find(|offer| offer.id == game.watch)
                    .map(|offer| offer.name.as_str()),
                &game.outlets,
                true
            )),
            channel_source(game)
        );
    }
    html += "</ul>";
    if plan.games.iter().any(|game| game.watch == "unknown") {
        let _ = write!(
            html,
            "<p class=\"status\">{}</p>",
            escape(words::WEEK_18_UNKNOWN)
        );
    }
    html += "</div>";
    if !plan.subscriptions.is_empty() {
        let _ = write!(
            html,
            "<div class=\"watch-steps\"><h3>{}</h3><ol class=\"watch-plan\">{}</ol></div>",
            escape(words::STEPS_HEADING),
            steps(&plan.subscriptions, offers)
        );
    }
    let _ = write!(
        html,
        "<div class=\"watch-costs\"><h3>{}</h3><ul class=\"watch-prices\">",
        escape(words::PRICES_HEADING)
    );
    for offer in &used {
        html += &price_item(offer, true);
    }
    html += "</ul>";
    let deals: Vec<_> = watch
        .deals
        .iter()
        .filter(|deal| {
            deal.offers
                .iter()
                .all(|id| plan.subscriptions.iter().any(|s| &s.offer == id))
        })
        .collect();
    if !deals.is_empty() {
        let _ = write!(
            html,
            "<h4 class=\"watch-deals-title\">{}</h4><ul class=\"watch-deals\">",
            escape(words::DEALS_HEADING)
        );
        for deal in deals {
            let _ = write!(
                html,
                "<li>{}",
                escape(&words::deal_line(
                    &deal.text,
                    &deal.checked,
                    deal.ends.as_deref()
                ))
            );
            let _ = write!(
                html,
                " (<a href=\"{}\" rel=\"noopener\">source</a>).</li>",
                escape(&deal.source)
            );
        }
        html += "</ul>";
    }
    let _ = write!(
        html,
        "<p class=\"privacy\">{}</p>",
        escape(words::PRICES_NOTE)
    );
    html += "</div></div></section>\n";
    html
}

/// The plans for fewer games (`WatchView`'s `watch-fewer`), closed, for a
/// fan in market. Flexes are the app's alone, as on the plan above.
fn fewer(plan: &PlanEntry, offers: &[OfferEntry]) -> String {
    if plan.fewer.is_empty() {
        return String::new();
    }
    let mut html = format!(
        "<details class=\"watch-fewer\"><summary>{}</summary><ul class=\"watch-fewer-plans\">",
        escape(&words::fewer_summary(plan.fewer.len()))
    );
    for other in &plan.fewer {
        html += &fewer_item(other, plan, offers);
    }
    let _ = write!(
        html,
        "</ul><p class=\"secondary\">{}</p></details>",
        escape(words::FEWER_NOTE)
    );
    html
}

/// One plan for fewer games (`FewerPlan`).
fn fewer_item(other: &FewerEntry, plan: &PlanEntry, offers: &[OfferEntry]) -> String {
    let services: Vec<&str> = other
        .subscriptions
        .iter()
        .map(|subscription| offer_name(&subscription.offer, offers))
        .collect();
    let missed: Vec<String> = other
        .missed
        .iter()
        .map(|id| {
            plan.games.iter().find(|game| &game.id == id).map_or_else(
                || id.clone(),
                |game| {
                    words::missed_game(
                        &matchup(&game.away, &game.home),
                        &game.gameday,
                        &game.outlets,
                        true,
                    )
                },
            )
        })
        .collect();
    let mut html = format!(
        "<li class=\"watch-fewer-plan\"><p class=\"watch-fewer-line\"><strong>{}</strong></p><p class=\"watch-fewer-misses\">{}</p>",
        escape(&words::fewer_line(
            other.total_cents,
            other.shows,
            plan.games.len(),
            &services
        )),
        escape(&words::misses(&missed))
    );
    let _ = write!(
        html,
        "<ol class=\"fewer-plan\">{}</ol></li>",
        steps(&other.subscriptions, offers)
    );
    html
}

/// "In market" or "Out of market", disabled until the app runs, and the
/// help on which one you are (`MarketPicker`).
fn market_picker(watch: &Watch, nick: &str) -> String {
    format!(
        "<label class=\"market-picker\"><span class=\"market-picker-label\">{}</span><select aria-label=\"{}\" disabled><option value=\"in\" selected>{}</option><option value=\"out\">{}</option></select></label><details class=\"market-help\"><summary aria-label=\"{}\">{}</summary><div class=\"market-help-body\"><p>{}</p><p>{}</p><p class=\"secondary\">{}</p></div></details>",
        escape(words::MARKET_LABEL),
        escape(&words::market_question(nick)),
        escape(words::IN_MARKET),
        escape(words::OUT_OF_MARKET),
        escape(words::MARKET_HELP_LABEL),
        svg(IconName::Help, None),
        escape(&words::market_help(nick)),
        escape(&watch.market.description),
        escape(words::NEVER_ASK),
    )
}

/// The subscribe-and-cancel steps, as list items.
fn steps(subscriptions: &[SubscriptionEntry], offers: &[OfferEntry]) -> String {
    subscriptions.iter().fold(String::new(), |mut html, s| {
        let _ = write!(
            html,
            "<li><strong>{}</strong>{}</li>",
            escape(&words::step_date(&s.start)),
            escape(&step(s, offers))
        );
        html
    })
}

/// One offer's price, checked date and source.
fn price_item(offer: &OfferEntry, note: bool) -> String {
    let mut html = format!(
        "<li>{} (<a href=\"{}\" rel=\"noopener\">source</a>)",
        escape(&words::price_line(
            &offer.name,
            &words::price(offer.price_cents, &offer.period),
            &offer.checked
        )),
        escape(&offer.source)
    );
    if note && !offer.note.is_empty() {
        let _ = write!(html, " {}", escape(&offer.note));
    }
    html += "</li>";
    html
}

/// An offer's name, or its id when the file doesn't list it.
fn offer_name<'a>(id: &'a str, offers: &'a [OfferEntry]) -> &'a str {
    offers
        .iter()
        .find(|offer| offer.id == id)
        .map_or(id, |offer| offer.name.as_str())
}

/// One line of the subscribe-and-cancel plan.
fn step(subscription: &SubscriptionEntry, offers: &[OfferEntry]) -> String {
    words::step(
        offer_name(&subscription.offer, offers),
        subscription.price_cents,
        subscription.games.len(),
        subscription.cancel_by.as_deref(),
    )
}

/// Where a game's channel comes from, in small print, or nothing when the
/// page has nothing to say.
fn channel_source(game: &GameEntry) -> String {
    match words::channel_source(
        &game.watch,
        &game.outlets,
        game.source.as_deref(),
        game.checked.as_deref(),
    ) {
        None => String::new(),
        Some(ChannelSource::Rule) => format!(
            "<span class=\"watch-source\">{}</span>",
            escape(words::RULE_SOURCE)
        ),
        Some(ChannelSource::Checked {
            text,
            url: Some(url),
        }) => format!(
            "<span class=\"watch-source\">{} (<a href=\"{}\" rel=\"noopener\">source</a>)</span>",
            escape(&text),
            escape(&url)
        ),
        Some(ChannelSource::Checked { text, url: None }) => {
            format!("<span class=\"watch-source\">{}</span>", escape(&text))
        }
    }
}

/// The line that names the runner-up plan (`words::runner_up_line`).
fn runner_up_line(plan: &PlanEntry, offers: &[OfferEntry]) -> Option<String> {
    let runner_up = plan.runner_up.as_deref()?;
    let services: Vec<&str> = runner_up
        .subscriptions
        .iter()
        .map(|subscription| offer_name(&subscription.offer, offers))
        .collect();
    Some(words::runner_up_line(
        runner_up.total_cents.saturating_sub(plan.total_cents),
        &services,
        plan.subscriptions.len(),
        runner_up.subscriptions.len(),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Guide {
        serde_json::from_str(include_str!("../../../web/public/rooting.json"))
            .unwrap_or_else(|error| panic!("the sample guide should parse: {error}"))
    }

    #[test]
    fn draws_the_in_market_plan_with_the_choice_waiting_for_the_app() {
        let guide = sample();
        let html = body(&guide);
        let Some(watch) = &guide.watch else {
            assert!(html.contains("isn't ready for this season yet"));
            return;
        };
        assert!(html.contains("<h2 id=\"watch-title\">Watch the Bears</h2>"));
        assert!(
            html.contains("<select aria-label=\"Are you in the Bears' home TV market?\" disabled>")
        );
        assert!(html.contains(&format!(
            "<span class=\"ds-num ds-stat\">{}</span>",
            dollars(watch.in_market.total_cents)
        )));
        assert_eq!(
            html.matches("<span class=\"watch-when\">").count(),
            watch.in_market.games.len()
        );
    }

    #[test]
    fn no_plan_says_so() {
        let mut guide = sample();
        guide.watch = None;
        assert!(
            body(&guide).contains(
                "<p class=\"status\">The watch plan isn't ready for this season yet.</p>"
            )
        );
    }
}
