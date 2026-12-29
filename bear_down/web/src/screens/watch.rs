//! The watch plan (BEAR-013): its words for a plan, in and out of market.
//! The link to it, the remembered market choice, opening what starts
//! closed and axe stay browser tests (`web/tests/watch.spec.ts`). The
//! fixture is the Bears' `watch` section as the CLI wrote it on 2026-12-06,
//! with the sample week's first game added as the team's own.

use super::*;
use crate::watch::Watch;
use crate::watch_view::WatchView;

const WATCH: &str = include_str!("../../tests/fixtures/watch-chi.json");
const MARKET: &str = "home TV market";

fn watch() -> Value {
    let mut watch: Value = serde_json::from_str(WATCH).unwrap_or_else(|e| panic!("{e}"));
    let first = &sample()["games"][0];
    for (plan, on) in [
        ("in_market", "fox-one"),
        ("out_of_market", "sunday-ticket-new"),
    ] {
        let own = json!({
            "id": first["id"], "gameday": first["gameday"], "gametime": first["gametime"],
            "away": first["away"], "home": first["home"],
            "outlets": ["FOX"], "watch": on, "source": null, "checked": null,
        });
        watch[plan]["games"]
            .as_array_mut()
            .unwrap_or_else(|| panic!("{plan} has no games"))
            .insert(0, own);
    }
    watch
}

#[component]
fn WatchAt(watch: Watch, sponsor: Option<String>) -> Element {
    let prefs = watch_view::Prefs {
        in_market: use_signal(|| true),
        view: use_signal(|| Place::Watch),
    };
    rsx! {
        WatchView { prefs, watch, team: "CHI", sponsor }
    }
}

/// The watch plan, opening in market.
fn plan(watch: &Value, sponsor: Option<&str>) -> Screen {
    let props = WatchAtProps {
        watch: serde_json::from_value(watch.clone()).unwrap_or_else(|e| panic!("{e}")),
        sponsor: sponsor.map(str::to_string),
    };
    Screen::new(WatchAt, props, &[])
}

/// Each `<li>` under the one `list`, as HTML.
fn items<'a>(html: &'a str, list: &str) -> Vec<&'a str> {
    let list = one(html, list);
    let mut found = Vec::new();
    let mut at = 0;
    while let Some(i) = list[at..].find("<li") {
        let item = element(list, at + i, "li");
        found.push(item);
        at += i + item.len();
    }
    found
}

/// The words of the `<summary>` in the one `details` with this class.
fn summary(html: &str, details: &str) -> String {
    let details = one(html, details);
    let open = &details[..details.find('>').unwrap_or(0)];
    assert!(!open.contains(" open"), "starts closed: {open}");
    let at = details
        .find("<summary")
        .unwrap_or_else(|| panic!("no summary"));
    text(element(details, at, "summary"))
}

fn total(html: &str) -> String {
    text(one(html, "watch-total"))
}

#[test]
fn each_game_names_where_its_channel_comes_from() {
    let html = plan(&watch(), None).html();
    let games = items(&html, "watch-games");
    let source = |matchup: &str| {
        let game = games
            .iter()
            .find(|g| text(g).contains(matchup))
            .unwrap_or_else(|| panic!("no {matchup}"));
        by_class(game, "watch-source").first().copied()
    };
    // Listed in the season file: a dated source.
    let christmas = source("Packers at Bears").unwrap_or_else(|| panic!("no source"));
    assert_eq!(text(christmas), "Checked Sat, Dec 5 (source)");
    let [(_, href, _)] = &links(christmas)[..] else {
        panic!("one link: {christmas}");
    };
    assert!(href.starts_with("https://www.foxsports.com/"), "{href}");
    // Sunday afternoon: the league's rule.
    assert_eq!(
        source("Jaguars at Bears").map(text).as_deref(),
        Some("Set by the CBS and FOX rule")
    );
    // Week 18 before its slots are set: nothing to cite yet.
    assert_eq!(source("Bears at Vikings"), None);
    for (_, href, _) in links(&html) {
        assert!(
            href.starts_with("https://") && !href.contains("github.com"),
            "{href}"
        );
    }
}

#[test]
fn a_cheaper_plan_names_the_next_one_within_10_dollars_with_its_steps() {
    // A made-up live TV service, so no real price is guessed.
    let mut watch = watch();
    let games = watch["in_market"]["games"].clone();
    watch["in_market"]["runner_up"] = json!({
        "total_cents": 4501,
        "subscriptions": [{"offer": "live-tv", "start": "2026-12-06", "cancel_by": "2027-01-04",
            "price_cents": 4501, "games": []}],
        "games": games,
    });
    watch["offers"]
        .as_array_mut()
        .unwrap_or_else(|| panic!("no offers"))
        .push(json!({
            "id": "live-tv", "name": "A live TV service", "price_cents": 4501, "period": "month",
            "source": "https://example.com/live-tv", "vendor_page": true, "checked": "2026-12-05",
            "note": "",
        }));
    let mut screen = plan(&watch, None);
    let html = screen.html();
    assert_eq!(
        summary(&html, "watch-runner-up"),
        "For $7.04 more: A live TV service, 1 subscription instead of 3"
    );
    let steps = text(one(&html, "runner-up-plan"));
    assert!(
        steps.contains("A live TV service, $45.01: cancel by"),
        "{steps}"
    );
    assert_eq!(
        links(one(&html, "runner-up-prices")),
        [("source".into(), "https://example.com/live-tv".into(), None)]
    );
    // Out of market has none in this fixture, so no line.
    screen.pick(MARKET, "out");
    assert!(by_class(&screen.html(), "watch-runner-up").is_empty());
}

#[test]
fn plans_for_fewer_games_say_what_they_miss_and_what_a_flex_could_take() {
    let mut screen = plan(&watch(), None);
    let html = screen.html();
    assert_eq!(
        summary(&html, "watch-fewer"),
        "Pay less, miss some games: 3 cheaper plans"
    );
    let plans = by_class(&html, "watch-fewer-plan");
    assert_eq!(plans.len(), 3);
    // The test adds the team's own game to the fixture's six.
    assert_eq!(
        text(one(plans[0], "watch-fewer-line")),
        "$28.98 for 4 of 7 games: Paramount+ Essential and FOX One"
    );
    assert_eq!(
        text(one(plans[0], "watch-fewer-misses")),
        "Misses Packers at Bears, Fri, Dec 25, on Netflix, local station"
    );
    let flex = text(one(plans[1], "watch-fewer-flex"));
    assert!(
        flex.contains(
            "Bears at Bills, Sat, Dec 19: a 1 in 5 chance it moves to Sunday night on NBC, \
             which your plan doesn't show (+$12.99 to keep it)"
        ),
        "{flex}"
    );
    let steps = text(one(plans[2], "fewer-plan"));
    assert!(
        steps.contains("Paramount+ Essential, $8.99: cancel by"),
        "{steps}"
    );
    assert!(
        text(one(&html, "watch-fewer"))
            .contains("Each is the most games you can see for its price.")
    );
    // The full plan's total is unchanged.
    assert!(total(&html).contains("$37.97"));

    // Out of market, one plan skips Sunday Ticket.
    screen.pick(MARKET, "out");
    let html = screen.html();
    assert_eq!(
        summary(&html, "watch-fewer"),
        "Pay less, miss some games: 4 cheaper plans"
    );
    assert_eq!(
        text(by_class(&html, "watch-fewer-line")[2]),
        "$17.98 for 2 of 7 games: Paramount+ Essential and Netflix Standard with ads"
    );
}

#[test]
fn deals_sit_beside_the_plan_out_of_its_total_only_for_services_it_buys() {
    let deal = |id: &str, offers: &[&str], words: &str, ends: Option<&str>| {
        json!({"id": id, "offers": offers, "text": words, "ends": ends, "vendor_page": true,
            "source": format!("https://example.com/{id}"), "checked": "2026-12-14"})
    };
    let mut watch = watch();
    watch["deals"] = json!([
        deal(
            "walmart-plus-paramount",
            &["paramount-plus-essential"],
            "Walmart+ members get Paramount+ Essential.",
            None
        ),
        deal(
            "espn-fox-one-bundle",
            &["espn-unlimited", "fox-one"],
            "Both together are $39.99 a month.",
            None
        ),
        deal(
            "fox-holiday",
            &["fox-one"],
            "FOX One is $9.99 for a month.",
            Some("2026-12-31")
        ),
    ]);
    let mut screen = plan(&watch, None);
    let html = screen.html();
    // The plan buys FOX One and Paramount+, not ESPN: no bundle.
    let deals = items(&html, "watch-deals");
    assert_eq!(deals.len(), 2);
    assert!(text(deals[0]).contains("Walmart+ members get Paramount+ Essential."));
    assert!(text(deals[1]).contains("ends"));
    assert!(!text(&html).contains("$39.99"));
    // Never folded into the total, and no tracking on the links.
    assert!(total(&html).contains("$37.97"));
    assert!(text(&html).contains("Deals aren't in the total"));
    let hrefs: Vec<String> = links(one(&html, "watch-deals"))
        .into_iter()
        .map(|(_, href, _)| href)
        .collect();
    assert_eq!(
        hrefs,
        [
            "https://example.com/walmart-plus-paramount",
            "https://example.com/fox-holiday"
        ]
    );
    // Out of market the plan has no FOX One, so only the Paramount+ deal.
    screen.pick(MARKET, "out");
    assert_eq!(items(&screen.html(), "watch-deals").len(), 1);
}

/// Apps never link to GitHub: no sponsor note until Bear Down's own
/// sponsor page exists (`SPONSOR_URL`, sponsorship portal phase 3).
#[test]
fn the_watch_plan_has_a_sponsor_note_only_with_a_sponsor_page() {
    let html = plan(&watch(), crate::SPONSOR_URL).html();
    assert!(by_class(&html, "sponsor-note").is_empty());
    let html = plan(&watch(), Some("https://example.com/sponsor")).html();
    assert_eq!(by_class(&html, "sponsor-note").len(), 1);
}

#[test]
fn an_older_guide_without_a_watch_section_shows_no_links_to_it() {
    let html = guide(&sample(), Arm::A, BEFORE_THE_WEEK, None).html();
    assert!(!by_class(&html, "game").is_empty());
    assert!(by_class(&html, "watch-link").is_empty());
    assert!(by_class(&html, "watch-on").is_empty());

    let mut newer = sample();
    newer["watch"] = watch();
    let html = guide(&newer, Arm::A, BEFORE_THE_WEEK, None).html();
    assert_eq!(by_class(&html, "watch-link").len(), 1);
    assert_eq!(by_class(&html, "watch-on").len(), 1);
}

/// Listening is beside watching (BEAR-029): free for every game in market,
/// and out of market only where a free stream is open to all.
#[test]
fn listening_for_free_sits_beside_the_plan_and_under_each_game() {
    let mut watch = watch();
    // Guides have no time for week 18 until the league sets it.
    for plan in ["in_market", "out_of_market"] {
        let last = watch[plan]["games"]
            .as_array_mut()
            .and_then(|games| games.last_mut())
            .unwrap_or_else(|| panic!("{plan} has no games"));
        last["gametime"] = Value::Null;
    }
    let mut screen = plan(&watch, None);
    let html = screen.html();
    let games = items(&html, "watch-games").len();
    assert_eq!(
        text(one(&html, "watch-listen-total")),
        format!("$0.00 for {games} of {games} games")
    );
    assert!(
        text(one(&html, "watch-listen-how"))
            .contains("your local station carries every Bears game, free on any radio")
    );
    let line = |html: &str, matchup: &str| {
        let games = items(html, "watch-games");
        let game = games
            .iter()
            .find(|game| text(game).contains(matchup))
            .unwrap_or_else(|| panic!("no {matchup}"));
        by_class(game, "watch-listen-game").first().map(|line| {
            let [(_, href, _)] = &links(line)[..] else {
                panic!("one link: {line}");
            };
            (text(line), href.clone())
        })
    };
    let radio = (
        "Listen free: ESPN Chicago 1000 AM, on any radio".to_string(),
        "https://www.chicagobears.com/watch-live-games/ways-to-watch".to_string(),
    );
    assert_eq!(line(&html, "Jaguars at Bears"), Some(radio.clone()));
    // Its time isn't set, but the local station has it anyway.
    assert_eq!(line(&html, "Bears at Vikings"), Some(radio));

    screen.pick(MARKET, "out");
    let html = screen.html();
    // Christmas is a national game.
    assert_eq!(
        line(&html, "Packers at Bears"),
        Some((
            "Listen free: Westwood One, on a phone or computer".to_string(),
            "https://www.westwoodonesports.com/".to_string()
        ))
    );
    // Neither team opens its stream on a Sunday afternoon.
    assert_eq!(
        line(&html, "Jaguars at Bears").map(|(words, _)| words),
        Some("Listen: no free stream out of market. NFL+ has it, paid".to_string())
    );
    assert_eq!(line(&html, "Bears at Vikings"), None);
    let block = text(one(&html, "watch-listen"));
    assert!(
        block.contains("1 game counts once its time is set."),
        "{block}"
    );
    // What the rest would cost, to weigh against the plan's total.
    assert!(
        block.contains("NFL+ has the radio call of every game: $6.99 a month"),
        "{block}"
    );
}
