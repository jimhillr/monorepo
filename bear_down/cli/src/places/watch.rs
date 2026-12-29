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
use bear_down_core::listen::{self, Way};
use bear_down_core::names::nickname;
use bear_down_core::words::listen as listen_words;
use bear_down_core::words::schedule::matchup;
use bear_down_core::words::watch::{self as words, ChannelSource, dollars};
use design_system_icons::{IconName, svg};

use crate::prerender::escape;
use crate::rooting::Guide;
use crate::watch::{
    FewerEntry, FlexGameEntry, GameEntry, OfferEntry, PlanEntry, SubscriptionEntry, Watch,
};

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
    let ways: Vec<Option<Way>> = plan
        .games
        .iter()
        .map(|game| {
            listen::best(
                &game.gameday,
                game.gametime.as_deref(),
                &game.away,
                &game.home,
                &guide.team,
                true,
            )
        })
        .collect();
    html += &or_listen(&ways, &guide.team);
    let used: Vec<&OfferEntry> = offers
        .iter()
        .filter(|offer| plan.subscriptions.iter().any(|s| s.offer == offer.id))
        .collect();
    html += &flex_notes(plan, offers);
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
    for (game, way) in plan.games.iter().zip(ways) {
        let _ = write!(
            html,
            "<li><span class=\"watch-when\">{}</span><span class=\"teams\">{}</span><span class=\"meta\">{}</span>{}{}</li>",
            escape(&kickoff::game_label(
                &game.id,
                &game.gameday,
                game.gametime.as_deref()
            )),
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
            channel_source(game),
            listen_line(way)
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
    let _ = write!(
        html,
        "<p class=\"privacy\">{}</p></div>",
        escape(&listen_words::checked_line())
    );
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

/// Listening beside watching, under the total (`WatchView`'s
/// `watch-listen`, BEAR-029), from the best free way to hear each game.
fn or_listen(ways: &[Option<Way>], team: &str) -> String {
    let known: Vec<Way> = ways.iter().copied().flatten().collect();
    // In market no game is without a free way, so there is no paid line.
    let total = listen_words::total(&known, ways.len()).map_or_else(
        || escape(listen_words::NONE_FREE),
        |(price, tail)| {
            format!(
                "<span class=\"ds-num ds-stat\">{price}</span>{}",
                escape(&tail)
            )
        },
    );
    format!(
        "<div class=\"watch-listen\"><h3>{}</h3><p class=\"watch-listen-total\">{total}</p><p class=\"watch-listen-how\">{}</p></div>",
        escape(listen_words::HEADING),
        escape(&listen_words::how(&known, true, team))
    )
}

/// How to hear one game for free, or nothing when it isn't known.
fn listen_line(way: Option<Way>) -> String {
    way.and_then(listen_words::game_line)
        .map_or_else(String::new, |line| {
            format!(
                "<span class=\"meta watch-listen-game\">{}<a href=\"{}\" rel=\"noopener\">{}</a>{}</span>",
                escape(line.before),
                escape(line.url),
                escape(line.link),
                escape(line.after)
            )
        })
}

/// What flexes could do to the plan, under its total (`WatchView`'s
/// `watch-flex` and `watch-flex-cross`): the games that could move to a
/// service it lacks, the plan that covers them now, and the switches
/// between CBS and FOX that would hurt it. Nothing without an estimate.
fn flex_notes(plan: &PlanEntry, offers: &[OfferEntry]) -> String {
    let Some(flex) = &plan.flex else {
        return String::new();
    };
    let mut html = String::new();
    let (games, worst_cents) = words::flex_worst(
        flex.games
            .iter()
            .map(|game| (game.id.as_str(), game.added_cents)),
    );
    if let Some(text) = words::flex_line(games, worst_cents) {
        let _ = write!(
            html,
            "<div class=\"watch-flex\"><p class=\"watch-flex-total\">{}{}</p>{}",
            escape(&text),
            escape(words::FLEX_TAIL),
            flex_games("watch-flex-games", &flex.games, plan)
        );
        if let Some(robust) = &flex.robust {
            let _ = write!(
                html,
                "<details class=\"watch-flex-robust\"><summary>{}</summary><ol class=\"watch-plan robust-plan\">{}</ol></details>",
                escape(&words::robust_line(robust.total_cents, plan.total_cents)),
                steps(&robust.subscriptions, offers)
            );
        }
        html += "</div>";
    }
    if let Some(cross) = &flex.cross {
        let _ = write!(
            html,
            "<p class=\"watch-flex-cross\">{}</p>",
            escape(&words::cross_line(
                cross.games,
                cross.chance,
                cross.worst_cents,
                cross.lost
            ))
        );
    }
    html
}

/// The list of `moves`, each with its odds, or nothing when there are none.
fn flex_games(class: &str, moves: &[FlexGameEntry], plan: &PlanEntry) -> String {
    if moves.is_empty() {
        return String::new();
    }
    let mut html = format!("<ul class=\"{class}\">");
    for moved in moves {
        let warning = words::flex_warning(
            moved.chance,
            &moved.window,
            &moved.outlet,
            moved.added_cents,
            moved.lost,
        );
        let line = plan
            .games
            .iter()
            .find(|game| game.id == moved.id)
            .map_or_else(
                || format!("{}: {warning}", moved.id),
                |game| words::flex_game(&matchup(&game.away, &game.home), &game.gameday, &warning),
            );
        let _ = write!(html, "<li>{}</li>", escape(&line));
    }
    html += "</ul>";
    html
}

/// The plans for fewer games (`WatchView`'s `watch-fewer`), closed, for a
/// fan in market.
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
        "{}<ol class=\"fewer-plan\">{}</ol></li>",
        flex_games("watch-fewer-flex", &other.flex, plan),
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
        // Listening sits beside it, free for every game in market.
        let games = watch.in_market.games.len();
        assert!(html.contains(&format!(
            "<h3>Or just listen</h3><p class=\"watch-listen-total\"><span class=\"ds-num ds-stat\">$0.00</span> for {games} of {games} games</p>"
        )));
        assert_eq!(
            html.matches("Listen free: <a href=\"https://www.chicagobears.com/")
                .count(),
            games
        );
    }

    #[test]
    fn the_flex_notes_are_under_the_total() -> Result<(), serde_json::Error> {
        let mut guide = sample();
        let mut watch: Watch =
            serde_json::from_str(include_str!("../../../web/tests/fixtures/watch-chi.json"))?;
        // One game that could go two ways counts once, at the dearer.
        if let Some(flex) = &mut watch.in_market.flex {
            flex.games.push(FlexGameEntry {
                id: "2026_17_DET_CHI".into(),
                window: "MNF".into(),
                outlet: "ESPN".into(),
                gameday: "2027-01-04".into(),
                chance: 0.06,
                added_cents: 899,
                lost: false,
            });
        }
        guide.watch = Some(watch);
        let html = body(&guide);
        let at = |needle: &str| {
            html.find(needle)
                .unwrap_or_else(|| panic!("no {needle} in {html}"))
        };
        let total = at("<p class=\"watch-total\">");
        let flex = at(
            "<div class=\"watch-flex\"><p class=\"watch-flex-total\">1 of your games could move to a service this plan doesn't cover. If it did, up to $12.99 more. The league can move",
        );
        let game = at(
            "<ul class=\"watch-flex-games\"><li>Lions at Bears, Sun, Jan 3: a 1 in 10 chance it moves to Sunday night on NBC, which your plan doesn't show (+$12.99 to keep it)</li>",
        );
        let robust = at("<summary>Or cover them now for $12.99 more ($50.96 in all)</summary>");
        let cross =
            at("<p class=\"watch-flex-cross\">2 of your Sunday afternoon games could be switched");
        let fewer = at("<details class=\"watch-fewer\">");
        assert!(total < flex && flex < game && game < robust && robust < cross && cross < fewer);
        // A cheaper plan says which of its games a flex could take.
        assert_eq!(html.matches("<ul class=\"watch-fewer-flex\">").count(), 1);

        // Without an estimate, no notes.
        if let Some(watch) = &mut guide.watch {
            watch.in_market.flex = None;
        }
        assert!(!body(&guide).contains("watch-flex"));
        Ok(())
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
