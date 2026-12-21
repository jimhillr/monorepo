//! Watch (BEAR-013, decision 0021) as the app first draws it, for
//! `watch.html`: the cheapest way to watch the team's remaining games, in
//! market (the app's answer until a fan picks out of market), with the
//! in-or-out choice disabled until the app runs. Keep it in step with
//! `WatchView` in `web/src/watch_view.rs` and the helpers in
//! `web/src/watch.rs`; `web/tests/prerender.spec.ts` checks that the app's
//! plan lands where this was and reads the same.

use std::fmt::Write as _;

use bear_down_core::kickoff;
use bear_down_core::names::nickname;
use design_system_icons::{IconName, svg};

use super::schedule::outlet_name;
use crate::prerender::escape;
use crate::rooting::Guide;
use crate::watch::{GameEntry, OfferEntry, PlanEntry, SubscriptionEntry, Watch};

/// The watch plan's section, for a fan in the team's home market.
pub fn body(guide: &Guide) -> String {
    let nick = escape(nickname(&guide.team));
    let Some(watch) = &guide.watch else {
        return format!(
            "<section class=\"watch\" id=\"watch\"><h2>Watch the {nick}</h2><p class=\"status\">The watch plan isn't ready for this season yet.</p></section>\n"
        );
    };
    let plan = &watch.in_market;
    let offers = &watch.offers;
    let mut html = format!(
        "<section class=\"watch\" id=\"watch\" aria-labelledby=\"watch-title\"><div class=\"watch-head\"><h2 id=\"watch-title\">Watch the {nick}</h2><div class=\"watch-market\">{}</div></div>",
        market_picker(watch, &nick)
    );
    let _ = write!(
        html,
        "<p class=\"explain\">The cheapest way to watch every remaining regular-season game at home, with no antenna, in the {} home market.</p>",
        escape(&watch.market.name)
    );
    if plan.games.is_empty() {
        html += "<p class=\"status\">No regular-season games left.</p></section>\n";
        return html;
    }
    let counted = plan
        .games
        .iter()
        .filter(|game| game.watch != "unknown" && game.watch != "unavailable")
        .count();
    let _ = write!(
        html,
        "<p class=\"watch-total\"><span class=\"ds-num ds-stat\">{}</span> for {counted} of {} games</p>",
        dollars(plan.total_cents),
        plan.games.len()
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
    html += "<div class=\"watch-columns\"><div class=\"watch-schedule\"><h3>Game by game</h3><ul class=\"watch-games\">";
    for game in &plan.games {
        let _ = write!(
            html,
            "<li><span class=\"watch-when\">{}</span><span class=\"teams\">{} at {}</span><span class=\"meta\">{}</span>{}</li>",
            escape(&kickoff::label(&game.gameday, game.gametime.as_deref())),
            escape(nickname(&game.away)),
            escape(nickname(&game.home)),
            escape(&game_line(game, offers)),
            channel_source(game)
        );
    }
    html += "</ul>";
    if plan.games.iter().any(|game| game.watch == "unknown") {
        html += "<p class=\"status\">Week 18's channels are set after week 17, so its game isn't counted yet.</p>";
    }
    html += "</div>";
    if !plan.subscriptions.is_empty() {
        let _ = write!(
            html,
            "<div class=\"watch-steps\"><h3>Subscribe and cancel</h3><ol class=\"watch-plan\">{}</ol></div>",
            steps(&plan.subscriptions, offers)
        );
    }
    html += "<div class=\"watch-costs\"><h3>Prices</h3><ul class=\"watch-prices\">";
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
        html += "<h4 class=\"watch-deals-title\">Deals that may lower this</h4><ul class=\"watch-deals\">";
        for deal in deals {
            let _ = write!(
                html,
                "<li>{} Checked {}",
                escape(&deal.text),
                escape(&kickoff::label(&deal.checked, None))
            );
            if let Some(ends) = &deal.ends {
                let _ = write!(html, ", ends {}", escape(&kickoff::label(ends, None)));
            }
            let _ = write!(
                html,
                " (<a href=\"{}\" rel=\"noopener\">source</a>).</li>",
                escape(&deal.source)
            );
        }
        html += "</ul>";
    }
    html += "<p class=\"privacy\">Prices are before tax, with ads, without free trials. Deals aren't in the total, because who gets them depends on you. Prices change often: check before you buy. A monthly plan runs 30 days from the day you subscribe.</p>";
    html += "</div></div></section>\n";
    html
}

/// "In market" or "Out of market", disabled until the app runs, and the
/// help on which one you are (`MarketPicker`).
fn market_picker(watch: &Watch, nick: &str) -> String {
    format!(
        "<label class=\"market-picker\"><span class=\"market-picker-label\">TV </span><select aria-label=\"Are you in the {nick}' home TV market?\" disabled><option value=\"in\" selected>In market</option><option value=\"out\">Out of market</option></select></label><details class=\"market-help\"><summary aria-label=\"Am I in market?\">{}</summary><div class=\"market-help-body\"><p>You're in market if your local CBS and FOX stations are the {nick}' home stations, so their Sunday afternoon games are on your local channels. Anywhere else in the US, you're out of market.</p><p>{}</p><p class=\"secondary\">We never ask for your address or location. The answer stays in this browser.</p></div></details>",
        svg(IconName::Help, None),
        escape(&watch.market.description)
    )
}

/// The subscribe-and-cancel steps, as list items.
fn steps(subscriptions: &[SubscriptionEntry], offers: &[OfferEntry]) -> String {
    subscriptions.iter().fold(String::new(), |mut html, s| {
        let _ = write!(
            html,
            "<li><strong>{}: </strong>{}</li>",
            escape(&kickoff::label(&s.start, None)),
            escape(&step(s, offers))
        );
        html
    })
}

/// One offer's price, checked date and source.
fn price_item(offer: &OfferEntry, note: bool) -> String {
    let mut html = format!(
        "<li>{}: {}, checked {} (<a href=\"{}\" rel=\"noopener\">source</a>)",
        escape(&offer.name),
        escape(&price(offer)),
        escape(&kickoff::label(&offer.checked, None)),
        escape(&offer.source)
    );
    if note && !offer.note.is_empty() {
        let _ = write!(html, " {}", escape(&offer.note));
    }
    html += "</li>";
    html
}

/// "$37.97".
fn dollars(cents: u64) -> String {
    format!("${}.{:02}", cents / 100, cents % 100)
}

/// "$8.99 a month" or "$108.00 for the season".
fn price(offer: &OfferEntry) -> String {
    let amount = dollars(u64::from(offer.price_cents));
    if offer.period == "season" {
        format!("{amount} for the season")
    } else {
        format!("{amount} a month")
    }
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
    let name = offer_name(&subscription.offer, offers);
    let price = dollars(u64::from(subscription.price_cents));
    let games = match subscription.games.len() {
        1 => "1 game".to_string(),
        n => format!("{n} games"),
    };
    match &subscription.cancel_by {
        Some(date) => format!(
            "{name}, {price}: cancel by {} ({games})",
            kickoff::label(date, None)
        ),
        None => format!("{name}, {price} for the rest of the season ({games})"),
    }
}

/// The line under a game, in market: its outlets and what the plan
/// watches it on.
fn game_line(game: &GameEntry, offers: &[OfferEntry]) -> String {
    let on = match game.watch.as_str() {
        "free" => "Free",
        "unavailable" => "No plan shows it",
        "unknown" => return "Channel not set yet".to_string(),
        id => offers
            .iter()
            .find(|offer| offer.id == id)
            .map_or("", |offer| offer.name.as_str()),
    };
    let names: Vec<&str> = game.outlets.iter().map(|code| outlet_name(code)).collect();
    let outlets = if names.is_empty() {
        "Not set yet".to_string()
    } else {
        names.join(", ")
    };
    format!("{outlets} \u{b7} {on}")
}

/// Where a game's channel comes from, in small print, or nothing when the
/// page has nothing to say.
fn channel_source(game: &GameEntry) -> String {
    if game.watch == "unknown" || game.outlets.is_empty() {
        return String::new();
    }
    let Some(source) = &game.source else {
        return "<span class=\"watch-source\">Channel set by the league's CBS and FOX rule</span>"
            .to_string();
    };
    let date = game
        .checked
        .as_deref()
        .map(|day| kickoff::label(day, None))
        .unwrap_or_default();
    let (words, url) = match source.find("https://") {
        Some(at) => (
            source[..at].trim().trim_end_matches(':').trim(),
            Some(source[at..].trim()),
        ),
        None => (source.trim(), None),
    };
    let mut text = if date.is_empty() {
        "Checked".to_string()
    } else {
        format!("Checked {date}")
    };
    if !words.is_empty() {
        text = format!("{text}: {words}");
    }
    match url {
        Some(url) => format!(
            "<span class=\"watch-source\">{} (<a href=\"{}\" rel=\"noopener\">source</a>)</span>",
            escape(&text),
            escape(url)
        ),
        None => format!("<span class=\"watch-source\">{}</span>", escape(&text)),
    }
}

/// The line that names the runner-up plan: "For $7.04 more: FOX One and
/// YouTube TV, 3 subscriptions instead of 7".
fn runner_up_line(plan: &PlanEntry, offers: &[OfferEntry]) -> Option<String> {
    let runner_up = plan.runner_up.as_deref()?;
    let extra = runner_up.total_cents.saturating_sub(plan.total_cents);
    let mut names: Vec<&str> = Vec::new();
    for subscription in &runner_up.subscriptions {
        let name = offer_name(&subscription.offer, offers);
        if !names.contains(&name) {
            names.push(name);
        }
    }
    let services = match names.as_slice() {
        [] => String::new(),
        [one] => (*one).to_string(),
        [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
    };
    let count = |n: usize| match n {
        1 => "1 subscription".to_string(),
        n => format!("{n} subscriptions"),
    };
    let (now, then) = (plan.subscriptions.len(), runner_up.subscriptions.len());
    let compare = if now == then {
        format!("{}, the same number", count(then))
    } else {
        format!("{} instead of {now}", count(then))
    };
    let price = if extra == 0 {
        "For the same price".to_string()
    } else {
        format!("For {} more", dollars(extra))
    };
    Some(format!("{price}: {services}, {compare}"))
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
