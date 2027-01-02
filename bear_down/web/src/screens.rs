//! The guide, the schedule, the menu, the footer, How it works and, in
//! `screens/`, past weeks, picking a team, the threats list and the watch
//! plan on the
//! pretend device
//! ([`design_system_pretend_device`](../../../design_system/pretend_device/README.md)):
//! what they show for a guide, a clock, a live scoreboard and a record, with no
//! browser (E2E-001, standards decision 0053). These replaced the browser
//! tests that only read what the page renders; what needs a browser
//! (layout, styles, axe, the CSP, fetching, `@smoke` and one journey per
//! flow) stays in `web/tests`. The sample guide is `public/rooting.json`,
//! 2026 week 12 for the Bears.

mod clinch;
mod game_links;
mod past_weeks;
mod settled;
mod teams;
mod threats;
mod watch;

use design_system_pretend_device::Screen;
use dioxus::prelude::*;
use serde_json::{Value, json};

use crate::accuracy::{HowItWorks, HowItWorksProps, Report};
use crate::data::Rooting;
use crate::feedback::Arm;
use crate::live::{self, Feed};
use crate::view::Place;
use crate::week_ahead::{WeekAhead, matters_label};
use crate::{Guide, watch_view};

const SAMPLE: &str = include_str!("../public/rooting.json");
const WILD_CARD: &str = include_str!("../tests/fixtures/rooting-wild-card.json");

/// Before the week's first kickoff: every game still shows its pick.
const BEFORE_THE_WEEK: &str = "2026-11-24T17:00:00Z";
/// Sunday 5:00 PM ET: the 1:00 games are over, the 4:05 and 4:25 games on.
const SUNDAY_AFTERNOON: &str = "2026-11-29T22:00:00Z";
/// Sunday 6:00 PM ET.
const SUNDAY_EVENING: &str = "2026-11-29T23:00:00Z";

fn ms(at: &str) -> f64 {
    live::rfc3339_ms(at).unwrap_or_else(|| panic!("{at} is not an RFC 3339 UTC time"))
}

fn sample() -> Value {
    serde_json::from_str(SAMPLE).unwrap_or_else(|e| panic!("public/rooting.json: {e}"))
}

fn rooting(json: &Value) -> Rooting {
    Rooting::parse(&json.to_string()).unwrap_or_else(|e| panic!("{e}"))
}

/// The guide as `App` shows it this week, for `arm`, at `now`, with the
/// live Worker's scoreboard `feed` when there is one.
#[component]
fn GuideAt(rooting: Rooting, arm: Arm, now: f64, feed: Option<Feed>) -> Element {
    let prefs = watch_view::Prefs {
        in_market: use_signal(|| false),
        view: use_signal(|| Place::Picks),
    };
    let live_feed = use_signal(|| feed.clone());
    let clock = use_signal(|| now);
    rsx! {
        Guide {
            rooting: rooting.clone(),
            span: crate::Span::Now,
            arm,
            prefs,
            live_feed,
            clock,
        }
    }
}

fn guide(json: &Value, arm: Arm, now: &str, feed: Option<Feed>) -> Screen {
    let props = GuideAtProps {
        rooting: rooting(json),
        arm,
        now: ms(now),
        feed,
    };
    Screen::new(GuideAt, props, &[])
}

// ---- Reading the markup ----

/// The value of attribute `name` in an opening tag's text.
fn attr<'a>(open: &'a str, name: &str) -> Option<&'a str> {
    let key = format!(" {name}=\"");
    let start = open.find(&key)? + key.len();
    Some(&open[start..start + open[start..].find('"')?])
}

/// The element that opens at `start` (a `<tag` there), as its outer HTML.
fn element<'a>(html: &'a str, start: usize, tag: &str) -> &'a str {
    let open_end = start + html[start..].find('>').unwrap_or(html.len() - start - 1) + 1;
    if html[..open_end].ends_with("/>") {
        return &html[start..open_end];
    }
    let opening = format!("<{tag}");
    let closing = format!("</{tag}>");
    let mut depth = 1;
    let mut at = open_end;
    while depth > 0 {
        let next_open = html[at..]
            .find(&opening)
            .map(|i| at + i)
            .filter(|&i| matches!(html.as_bytes().get(i + opening.len()), Some(b' ' | b'>')));
        let Some(next_close) = html[at..].find(&closing).map(|i| at + i) else {
            return &html[start..];
        };
        match next_open {
            Some(o) if o < next_close => {
                depth += 1;
                at = o + opening.len();
            }
            _ => {
                depth -= 1;
                at = next_close + closing.len();
            }
        }
    }
    &html[start..at]
}

/// Every element whose class has each of `classes` (space-separated), as
/// its outer HTML, in document order: `.locator('.a.b')`.
fn by_class<'a>(html: &'a str, classes: &str) -> Vec<&'a str> {
    let want: Vec<&str> = classes.split_whitespace().collect();
    let mut found = Vec::new();
    let mut at = 0;
    while let Some(i) = html[at..].find('<') {
        let start = at + i;
        at = start + 1;
        let rest = &html[at..];
        if rest.starts_with(['/', '!']) {
            continue;
        }
        let tag_len = rest.find([' ', '>', '/']).unwrap_or(rest.len());
        let open = &rest[..rest.find('>').unwrap_or(rest.len())];
        let class = attr(open, "class").unwrap_or_default();
        if want
            .iter()
            .all(|w| class.split_whitespace().any(|c| c == *w))
        {
            found.push(element(html, start, &rest[..tag_len]));
        }
    }
    found
}

/// The one element with `classes`; fails if there are none or several.
fn one<'a>(html: &'a str, classes: &str) -> &'a str {
    match by_class(html, classes).as_slice() {
        [only] => only,
        all => panic!("expected one .{classes}, found {}", all.len()),
    }
}

/// The words in some HTML, as a reader sees them: tags out, entities
/// decoded, runs of spaces as one.
fn text(html: &str) -> String {
    let mut words = String::new();
    let mut in_tag = false;
    for c in html.chars() {
        match c {
            '<' => in_tag = true,
            '>' => in_tag = false,
            _ if !in_tag => words.push(c),
            _ => {}
        }
    }
    let words = words
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&amp;", "&");
    words.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The game card for `id` (`li.game[data-game=id]`).
fn card<'a>(html: &'a str, id: &str) -> &'a str {
    by_class(html, "game")
        .into_iter()
        .find(|c| c.contains(&format!("data-game=\"{id}\"")))
        .unwrap_or_else(|| panic!("no card for {id}"))
}

/// The game ids in the picks list, in order (`ol.picks li.game`).
fn picks(html: &str) -> Vec<String> {
    by_class(html, "picks")
        .first()
        .map(|list| {
            by_class(list, "game")
                .iter()
                .filter_map(|c| attr(c, "data-game").map(str::to_string))
                .collect()
        })
        .unwrap_or_default()
}

/// Each card's id and its pick's words (`.root`), sorted: what a live score
/// must never change.
fn verdicts(html: &str) -> Vec<String> {
    let mut all: Vec<String> = by_class(html, "game")
        .into_iter()
        .filter(|c| c.starts_with("<li"))
        .map(|c| {
            let id = attr(c, "data-game").unwrap_or_default();
            let root = by_class(c, "root")
                .first()
                .map(|r| text(r))
                .unwrap_or_default();
            format!("{id}: {root}")
        })
        .collect();
    all.sort();
    all
}

// ---- The guide (BEAR-002, BEAR-007, BEAR-011, BEAR-017, the A/B arms) ----

/// A screen reader moves from game to game by heading: each card's is the
/// matchup alone, under one for the list.
#[test]
fn every_card_is_a_heading_under_the_weeks_games() {
    let html = guide(&sample(), Arm::A, BEFORE_THE_WEEK, None).html();
    let list = html.find("<h2 class=\"sr-only\"");
    assert!(list.is_some() && list < html.find("<h3"));
    let cards = by_class(&html, "game");
    assert!(!cards.is_empty());
    for card in cards {
        assert!(one(card, "game-name").starts_with("<h3"), "{card}");
    }
    let sea = card(&html, "2026_12_SEA_SF");
    assert_eq!(text(one(sea, "game-name")), "Seahawks at 49ers");
}

/// The list also shows each pick's playoff swing, signed for the
/// team picked: in the sample week a Seahawks win at San Francisco helps
/// the Bears' Super Bowl odds but costs them playoff odds (BEAR-002).
#[test]
fn a_super_bowl_pick_that_costs_playoff_odds_says_so() {
    let html = guide(&sample(), Arm::A, BEFORE_THE_WEEK, None).html();
    let sea = card(&html, "2026_12_SEA_SF");
    assert_eq!(text(one(sea, "root")), "Root for the Seattle Seahawks");
    let why = one(sea, "why-disclosure");
    assert_eq!(text(by_class(why, "impact")[0]), "+1.5% Super Bowl odds");
    assert_eq!(
        text(one(why, "impact secondary")),
        "\u{2212}1.4% playoff odds"
    );
    // Every other pick helps both goals, so it keeps its plus sign.
    let costs = by_class(&html, "impact secondary")
        .into_iter()
        .filter(|i| text(i).contains('\u{2212}'))
        .count();
    assert_eq!(costs, 1);
    // That card says so in words, and why the pick stands under them.
    assert_eq!(by_class(&html, "trade-off").len(), 1);
    assert_eq!(
        text(one(sea, "trade-off")),
        "A trade-off: it helps the Bears' Super Bowl chances but hurts their playoff chances."
    );
    let line = text(one(why, "trade-off-odds"));
    assert!(
        line.starts_with("A trade-off: a Seahawks win lowers the Bears' playoff odds to 96.5%, from 97.9% with a 49ers win."),
        "{line}"
    );
    assert!(line.contains("a better shot at the Super Bowl"), "{line}");
}

/// A card gives no number until it is opened (decision 0024, point 5), and
/// the top of the page none that isn't certain.
#[test]
fn picks_says_no_percentage_until_a_tap() {
    let json = sample();
    for arm in [Arm::A, Arm::B] {
        let html = guide(&json, arm, BEFORE_THE_WEEK, None).html();
        let mut shown = String::new();
        let mut rest = html.as_str();
        while let Some((before, details)) = rest.split_once("<details") {
            shown += before;
            // What is closed isn't shown. The cards in a fold are read
            // too, from the end of the first one's own row.
            rest = details.split_once("</details>").map_or("", |(_, r)| r);
        }
        shown += rest;
        assert!(!text(&shown).contains('%'), "{}", text(&shown));
        assert!(!text(&shown).contains(" points"), "{}", text(&shown));
    }
    let html = guide(&sample(), Arm::A, BEFORE_THE_WEEK, None).html();
    assert!(text(one(&html, "estimates")).starts_with("Our estimates"));
    let sea = card(&html, "2026_12_SEA_SF");
    assert_eq!(text(one(sea, "meta")), "Sun, Nov 29 \u{b7} 4:25 PM ET");
    // The reason is on the card, so it isn't said again under it.
    let reason = "The 49ers (9-1) compete with the Bears (9-2) for NFC playoff spots and seeding.";
    assert_eq!(text(one(sea, "reason")), reason);
    assert!(!text(one(sea, "why-disclosure")).contains(reason));
}

/// No betting line, favorite or win chance, this week, on a past week or
/// once a game is over (decision 0028).
#[test]
fn no_page_shows_a_betting_line_a_favorite_or_a_win_chance() {
    let pages = [
        guide(&sample(), Arm::A, BEFORE_THE_WEEK, None).html(),
        guide(&sample(), Arm::A, SUNDAY_EVENING, None).html(),
        schedule(&week_ahead(), BEFORE_THE_WEEK),
        schedule(&partly_played(), BEFORE_THE_WEEK),
    ];
    for page in &pages {
        let words = text(page);
        for gone in [
            "favored",
            "avorite",
            "% to win",
            "betting line",
            "The line was",
        ] {
            assert!(!words.contains(gone), "{gone}: {words}");
        }
    }
}

/// A game that is over has no pick, so it has no trade-off either.
#[test]
fn a_finished_game_has_no_trade_off() {
    let html = guide(&sample(), Arm::A, "2026-11-30T03:00:00Z", None).html();
    assert!(by_class(&html, "trade-off").is_empty());
}

/// A pick whose direction didn't hold under every second opinion is a
/// lean: in the sample week the Steelers pick turns around if teams are
/// further from their ratings than the model assumes (BEAR-017).
#[test]
fn a_lean_says_it_is_a_lean_and_why() {
    let html = guide(&sample(), Arm::A, BEFORE_THE_WEEK, None).html();
    let lean = card(&html, "2026_12_DEN_PIT");
    assert_eq!(text(one(lean, "root")), "Probably the Pittsburgh Steelers");
    assert_eq!(by_class(lean, "root lean").len(), 1);
    let why = one(lean, "why");
    assert!(
        text(why).starts_with(
            "A lean, not a firm pick: the answer changes if teams are further from their ratings than we assume."
        ),
        "{}",
        text(why)
    );
    let firm = card(&html, "2026_12_SEA_SF");
    assert_eq!(text(one(firm, "root")), "Root for the Seattle Seahawks");
    assert!(by_class(firm, "root lean").is_empty());
}

#[test]
fn games_show_their_kickoff_in_eastern_time() {
    let html = guide(&sample(), Arm::A, BEFORE_THE_WEEK, None).html();
    let meta = |id| text(one(card(&html, id), "meta"));
    assert!(meta("2026_12_SEA_SF").starts_with("Sun, Nov 29 · 4:25 PM ET"));
    assert!(meta("2026_12_KC_BUF").starts_with("Thu, Nov 26 · 8:20 PM ET"));
    assert!(by_class(&html, "live").is_empty());
    assert!(by_class(&html, "game played").is_empty());
}

/// "In progress" for four hours, then "Played" without a pick, so a fan
/// isn't told whom to root for in a finished game.
#[test]
fn a_game_under_way_says_so_and_a_finished_one_drops_its_pick() {
    let html = guide(&sample(), Arm::A, SUNDAY_EVENING, None).html();
    let sea = card(&html, "2026_12_SEA_SF");
    assert_eq!(text(one(sea, "live")), "In progress");
    assert!(!attr(sea, "class").unwrap_or_default().contains("played"));
    let over = card(&html, "2026_12_NO_CIN");
    assert!(attr(over, "class").unwrap_or_default().contains("played"));
    assert_eq!(text(one(over, "root")), "Played, updating soon");
    assert!(by_class(over, "impact").is_empty());
    // Sunday night's game hasn't started.
    let night = card(&html, "2026_12_LV_CLE");
    assert!(by_class(night, "live").is_empty());
    assert!(!attr(night, "class").unwrap_or_default().contains("played"));
}

/// One list of games (decision 0025, point 3): no buttons to rank them by
/// another goal, and nothing about all four NFC North teams, in the regular
/// season or the playoffs (the fixture is the 2020 wild card round).
#[test]
fn there_is_one_list_and_nothing_to_rank_it_by() {
    let wild_card: Value = serde_json::from_str(WILD_CARD).unwrap_or_else(|e| panic!("{e}"));
    for json in [sample(), wild_card] {
        let screen = guide(&json, Arm::A, BEFORE_THE_WEEK, None);
        let html = screen.html();
        assert!(by_class(&html, "toggle").is_empty());
        assert!(!html.contains("Rank games by"));
        assert!(!text(&html).contains("All four NFC North"));
        for gone in ["Bears Super Bowl", "Make the playoffs", "NFC North"] {
            assert!(!screen.has_role("button", gone), "{gone}");
        }
        assert_eq!(
            text(one(&html, "explain")),
            "The games that matter most to the Bears' Super Bowl chances come first."
        );
    }
}

/// Arm B's lower line makes more small games picks, never fewer.
#[test]
fn arm_b_never_has_fewer_picks_than_arm_a() {
    let count = |arm| {
        let html = guide(&sample(), arm, BEFORE_THE_WEEK, None).html();
        by_class(&html, "game")
            .iter()
            .filter(|c| {
                c.starts_with("<li") && !attr(c, "class").unwrap_or_default().contains("neutral")
            })
            .count()
    };
    let (a, b) = (count(Arm::A), count(Arm::B));
    assert!(a > 0);
    assert!(b >= a, "arm B {b} picks, arm A {a}");
}

/// No card contradicts itself: a game an arm calls too close never gives
/// "Doesn't matter", written for the published line, as its reason.
#[test]
fn a_game_too_close_to_call_never_says_it_doesnt_matter() {
    for arm in [Arm::A, Arm::B] {
        let html = guide(&sample(), arm, BEFORE_THE_WEEK, None).html();
        let close: Vec<String> = by_class(&html, "game")
            .iter()
            .map(|card| text(card))
            .filter(|card| card.contains("Too close to call"))
            .collect();
        assert!(
            arm == Arm::A || !close.is_empty(),
            "arm B calls no game close"
        );
        for card in close {
            assert!(!card.contains("Doesn't matter"), "{card}");
            assert!(
                arm == Arm::A || card.contains("near this page's 0.02-point line"),
                "{card}"
            );
        }
    }
}

// ---- Live scores and what they would settle (BEAR-015) ----

/// A scoreboard game, in the live Worker's format.
fn live_game(id: &str, state: &str, away: u8, home: u8, extra: &Value) -> Value {
    let teams: Vec<&str> = id.split('_').collect();
    let mut game = json!({
        "id": id, "state": state, "kickoff": "2026-11-29T21:25:00Z",
        "away": teams[2], "home": teams[3], "away_score": away, "home_score": home,
        "period": 3, "clock": "4:12", "possession": "",
        "changed_at": "2026-11-29T21:59:00Z", "final_check": "unchecked",
    });
    if let (Some(game), Some(extra)) = (game.as_object_mut(), extra.as_object()) {
        game.extend(extra.clone());
    }
    game
}

/// The live Worker's scoreboard, fetched `age` seconds before
/// [`SUNDAY_AFTERNOON`].
fn scoreboard(age: u32, state: &str, games: Vec<Value>) -> Feed {
    let at = 22 * 3600 - age;
    let fetched = format!(
        "2026-11-29T{:02}:{:02}:{:02}Z",
        at / 3600,
        at / 60 % 60,
        at % 60
    );
    let body = json!({
        "format": "bear-down-live/1", "state": state, "source": "balldontlie",
        "fetched_at": fetched, "next_poll_seconds": 15, "games": games,
    });
    Feed::parse(&body.to_string()).unwrap_or_else(|e| panic!("{e}"))
}

/// The guide on Sunday afternoon with this scoreboard.
fn live_guide(feed: Feed) -> String {
    guide(&sample(), Arm::A, SUNDAY_AFTERNOON, Some(feed)).html()
}

/// The three games the live-scores tests start from.
fn three_games() -> Vec<Value> {
    vec![
        live_game("2026_12_SEA_SF", "in_progress", 17, 14, &json!({})),
        live_game(
            "2026_12_NE_LAC",
            "halftime",
            7,
            10,
            &json!({"period": 2, "clock": ""}),
        ),
        live_game(
            "2026_12_NO_CIN",
            "final",
            20,
            23,
            &json!({"period": 4, "clock": ""}),
        ),
    ]
}

#[test]
fn scores_over_30_seconds_old_say_delayed() {
    let html = live_guide(scoreboard(45, "live", three_games()));
    let sea = card(&html, "2026_12_SEA_SF");
    assert_eq!(text(one(one(sea, "live-score"), "delayed")), "Delayed");
    assert_eq!(text(one(one(&html, "live-status"), "delayed")), "Delayed");
}

#[test]
fn scores_over_2_minutes_old_come_down_finals_stay() {
    let html = live_guide(scoreboard(150, "live", three_games()));
    assert_eq!(
        text(one(card(&html, "2026_12_NO_CIN"), "live-score")),
        "Saints 20, Bengals 23 · Final"
    );
    let sea = card(&html, "2026_12_SEA_SF");
    assert!(by_class(sea, "live-score").is_empty());
    assert_eq!(text(one(sea, "live")), "In progress");
    assert!(text(one(&html, "live-status")).contains("hidden until they catch up"));
}

#[test]
fn a_disputed_final_says_it_is_being_checked() {
    let games = vec![
        live_game("2026_12_SEA_SF", "in_progress", 3, 0, &json!({})),
        live_game(
            "2026_12_NO_CIN",
            "final",
            20,
            23,
            &json!({"period": 4, "clock": "", "final_check": "disputed"}),
        ),
    ];
    let html = live_guide(scoreboard(5, "live", games));
    assert_eq!(
        text(one(card(&html, "2026_12_NO_CIN"), "live-score")),
        "Saints 20, Bengals 23 · Final, being checked"
    );
}

#[test]
fn a_paused_worker_shows_no_scores_and_says_so() {
    let html = live_guide(scoreboard(5, "paused", Vec::new()));
    assert_eq!(
        text(one(&html, "live-status")),
        "Live scores are paused until Sun, Nov 29 · 7:00 PM ET."
    );
    assert!(by_class(&html, "live-score").is_empty());
    assert_eq!(
        text(one(card(&html, "2026_12_SEA_SF"), "live")),
        "In progress"
    );
}

#[test]
fn no_live_source_means_the_kickoff_clock_alone() {
    let html = live_guide(scoreboard(5, "no_source", Vec::new()));
    assert_eq!(
        text(one(card(&html, "2026_12_SEA_SF"), "live")),
        "In progress"
    );
    assert!(by_class(&html, "live-status").is_empty());
    assert!(by_class(&html, "live-score").is_empty());
}

/// The Seahawks up 28 with two minutes left.
fn blowout() -> Value {
    live_game(
        "2026_12_SEA_SF",
        "in_progress",
        31,
        3,
        &json!({"period": 4, "clock": "2:00", "possession": "SEA"}),
    )
}

/// The sample guide with what each result of Seahawks at 49ers does to two
/// of the Bears' goals (`clinch.moves`).
fn with_numbers() -> Value {
    let after = |value: &str| json!({ "value": value, "rivals": [] });
    let mut json = sample();
    json["clinch"] = json!({
        "goals": [],
        "moves": [{
            "id": "2026_12_SEA_SF", "root_for": "SEA", "decided_by": "rules",
            "line": "A 49ers loss counts toward the NFC No. 1 seed.",
            "scenarios": [
                {
                    "goal": "playoffs", "root_for": "SF", "by": "numbers",
                    "if_home_wins": after("Clinched"), "if_away_wins": after("Magic number 1"),
                    "if_tied": after("Magic number 1"),
                },
                {
                    "goal": "seed_1", "root_for": "SEA", "by": "numbers",
                    "if_home_wins": after("Magic number 3"), "if_away_wins": after("Magic number 2"),
                    "if_tied": after("Magic number 3"),
                },
            ],
        }],
    });
    json
}

/// A live score changes no pick and no order, and brings no odds: only what
/// follows from the rules shows (decision 0028).
#[test]
fn live_scores_never_change_the_picks_or_bring_odds() {
    for json in [sample(), with_numbers()] {
        let at = |feed| guide(&json, Arm::A, SUNDAY_AFTERNOON, Some(feed)).html();
        let before = at(scoreboard(8, "idle", Vec::new()));
        let during = at(scoreboard(8, "live", vec![blowout()]));
        assert_eq!(verdicts(&during), verdicts(&before));
        assert_eq!(picks(&during), picks(&before));
        let percents = |html: &str| text(html).matches('%').count();
        assert_eq!(percents(&during), percents(&before));
        let words = text(&during);
        for gone in ["Live estimate", "at stake", "can still change by"] {
            assert!(!words.contains(gone), "{gone}");
        }
    }
}

/// What the score as it stands does to the magic numbers, and behind a tap
/// what the other result would.
#[test]
fn a_game_on_says_what_it_does_to_the_magic_numbers() {
    let json = with_numbers();
    let feed = scoreboard(8, "live", vec![blowout()]);
    let html = guide(&json, Arm::A, SUNDAY_AFTERNOON, Some(feed)).html();
    let section = one(&html, "live-picture");
    assert_eq!(
        text(one(section, "live-numbers")),
        "Seahawks 31, 49ers 3: a Seahawks win leaves a magic number of 1 for the playoffs and 2 for the NFC No. 1 seed."
    );
    // It is above the games.
    assert!(html.find("live-picture") < html.find("class=\"games\""));
    let what_if = one(card(&html, "2026_12_SEA_SF"), "what-if");
    assert_eq!(
        text(one(what_if, "what-if-line")),
        "A 49ers win clinches the playoffs, and leaves a magic number of 3 for the NFC No. 1 seed."
    );
}

/// Level, either team can still win it, so each has its own tap.
#[test]
fn a_level_game_has_a_what_if_for_each_team() {
    let level = live_game("2026_12_SEA_SF", "in_progress", 10, 10, &json!({}));
    let feed = scoreboard(8, "live", vec![level]);
    let html = guide(&with_numbers(), Arm::A, SUNDAY_AFTERNOON, Some(feed)).html();
    let asked: Vec<String> = by_class(&html, "what-if")
        .iter()
        .map(|tap| text(element(tap, tap.find("<summary").unwrap_or(0), "summary")))
        .collect();
    assert_eq!(
        asked,
        ["What if the Seahawks win?", "What if the 49ers win?"]
    );
}

#[test]
fn nothing_is_said_of_a_game_that_is_not_on_or_has_an_old_score() {
    let sea = |state: &str, away, home, period: u8| {
        let extra = json!({"period": period, "clock": "", "possession": ""});
        live_game("2026_12_SEA_SF", state, away, home, &extra)
    };
    for feed in [
        scoreboard(8, "live", vec![sea("scheduled", 0, 0, 0)]),
        scoreboard(8, "live", vec![sea("final", 20, 23, 4)]),
        scoreboard(150, "live", vec![blowout()]),
    ] {
        let html = guide(&with_numbers(), Arm::A, SUNDAY_AFTERNOON, Some(feed)).html();
        assert!(!by_class(&html, "game").is_empty());
        assert!(by_class(&html, "live-picture").is_empty());
        assert!(by_class(&html, "what-if").is_empty());
    }
}

// ---- The week ahead, the menu's Schedule (BEAR-018) ----

#[component]
fn ScheduleAt(rooting: Rooting, now: f64, feed: Option<Feed>) -> Element {
    let live_feed = use_signal(|| feed.clone());
    let clock = use_signal(|| now);
    rsx! {
        WeekAhead { rooting: rooting.clone(), line: Arm::A.line(), now, live_feed, clock }
    }
}

/// The schedule for this guide, `now` being one hour after it was built
/// unless it says otherwise.
fn schedule(json: &Value, now: &str) -> String {
    live_schedule(json, now, None)
}

/// [`schedule`] with the live Worker's scoreboard `feed`.
fn live_schedule(json: &Value, now: &str, feed: Option<Feed>) -> String {
    let props = ScheduleAtProps {
        rooting: rooting(json),
        now: ms(now),
        feed,
    };
    Screen::new(ScheduleAt, props, &[]).html()
}

/// The sample with the fields the CLI adds (`spread_line`, `tv`), its
/// second game moved to the Bears, and the games shuffled so the page has
/// to put them in kickoff order itself.
fn week_ahead() -> Value {
    let mut guide = sample();
    let team = guide["team"].clone();
    let games = guide["games"]
        .as_array_mut()
        .unwrap_or_else(|| panic!("games"));
    for (index, game) in games.iter_mut().enumerate() {
        if index == 0 {
            game["spread_line"] = json!(-3.5);
            game["tv"] = json!({"outlets": ["PRIME"], "regional": false,
                "source": "Thursday night window: https://example.com/tnf", "checked": "2026-12-05"});
        } else {
            game["tv"] =
                json!({"outlets": ["FOX"], "regional": true, "source": null, "checked": null});
        }
        if index == 1 {
            game["home"] = team.clone();
        }
    }
    games.reverse();
    guide["generated_at"] = json!(BEFORE_THE_WEEK);
    guide
}

/// A key that sorts games by kickoff, a missing time last on its day.
fn kickoff_key(game: &Value) -> String {
    format!(
        "{} {}",
        game["gameday"].as_str().unwrap_or_default(),
        game["gametime"].as_str().unwrap_or("99:99")
    )
}

#[test]
fn the_week_ahead_lists_every_game_in_kickoff_order() {
    let served = week_ahead();
    let original = sample();
    let first_id = original["games"][0]["id"]
        .as_str()
        .unwrap_or_default()
        .to_string();
    let own_id = original["games"][1]["id"]
        .as_str()
        .unwrap_or_default()
        .to_string();
    let html = schedule(&served, BEFORE_THE_WEEK);
    let section = one(&html, "week-ahead");
    assert!(text(by_class(section, "week-day")[0]).len() > 1);
    assert!(text(section).contains("Schedule: "));

    let rows = by_class(section, "week-game");
    let ids: Vec<&str> = rows.iter().filter_map(|r| attr(r, "data-game")).collect();
    // Ties keep the order the file lists them in (a stable sort).
    let mut expected: Vec<&Value> = served["games"].as_array().into_iter().flatten().collect();
    expected.sort_by_key(|g| kickoff_key(g));
    let expected: Vec<&str> = expected.iter().filter_map(|g| g["id"].as_str()).collect();
    assert_eq!(ids, expected);

    // The first sample game carries the line and a dated, linked channel.
    let first = rows
        .iter()
        .find(|r| attr(r, "data-game") == Some(first_id.as_str()))
        .unwrap_or_else(|| panic!("no row for {first_id}"));
    let words = text(first);
    assert!(!words.contains('%'), "{words}");
    let tv = one(first, "week-tv");
    assert!(
        text(tv).contains("TV: Prime Video (checked Sat, Dec 5, source)"),
        "{}",
        text(tv)
    );
    assert!(tv.contains("href=\"https://example.com/tnf\""));
    // The others are Sunday afternoon FOX games, by the league's rule.
    let other = rows
        .iter()
        .find(|r| attr(r, "data-game") != Some(first_id.as_str()))
        .unwrap_or_else(|| panic!("only one row"));
    assert!(text(one(other, "week-tv")).contains("FOX, in some markets (Sunday afternoon rule)"));
    // The team's own game is marked.
    assert_eq!(
        attr(one(section, "week-game own"), "data-game"),
        Some(own_id.as_str())
    );
    // Every game says what it means for the team.
    assert_eq!(by_class(section, "week-matters").len(), rows.len());
    // Sources and build time, and no stale warning for a fresh build.
    assert!(text(one(section, "week-source")).contains("nflverse (CC-BY-4.0)"));
    assert!(by_class(section, "week-stale").is_empty());
}

#[test]
fn the_week_ahead_says_when_the_guide_is_old() {
    let mut old = week_ahead();
    old["generated_at"] = json!("2026-01-01T00:00:00Z");
    let html = schedule(&old, BEFORE_THE_WEEK);
    assert!(text(one(&html, "week-stale")).contains("Not updated since Wed, Dec 31 · 7:00 PM ET"));
}

#[test]
fn an_older_guide_without_lines_or_channels_still_shows_the_week() {
    let html = schedule(&sample(), "2026-11-27T00:00:00Z");
    let rows = by_class(&html, "week-game");
    assert_eq!(rows.len(), sample()["games"].as_array().map_or(0, Vec::len));
    // No favorite ("Bears by 3"); the play-by-play link's words are not one.
    let words = text(rows[0]).replace("Play by play", "");
    assert!(!words.contains(" by "), "{words}");
    assert_eq!(text(by_class(&html, "week-tv")[0]), "TV: not listed");
}

/// Schedule gives no percentage until a finished game is opened
/// (decision 0024, point 5), and the rules make its pick before the odds do.
#[test]
fn schedule_says_no_percentage_until_a_tap() {
    let mut json = partly_played();
    let id = "2026_12_WAS_ARI";
    json["clinch"] = json!({"goals": [], "moves": [{
        "id": id, "root_for": "ARI", "line": "A Commanders loss counts toward the NFC North.",
    }]});
    let html = schedule(&json, BEFORE_THE_WEEK);
    for row in by_class(&html, "week-game") {
        let shown = row.split("week-before").next().unwrap_or(row);
        assert!(!text(shown).contains('%'), "{}", text(shown));
    }
    assert_eq!(
        text(one(&html, "explain")),
        "Each pick is about the Bears' Super Bowl chances; the reasons are on the Picks page. Tap a finished game for what we said before it."
    );
    // The odds root for the Commanders here.
    assert_eq!(week_row(&html, id)[2], "Root for the Cardinals");
    for game in &rooting(&json).games {
        let (label, _) = matters_label(game, bear_down_core::NEGLIGIBLE_SWING, None, None);
        assert!(!label.contains('%') && !label.contains(" odds"), "{label}");
    }
}

/// The sample week with its first two games finished: one we rooted for
/// that won, one that lost.
fn partly_played() -> Value {
    let mut guide = sample();
    let games = guide["games"].as_array().cloned().unwrap_or_default();
    let finished = |game: &Value, away: u8, home: u8, tier: &str, swing: f64| {
        let mut game = game.clone();
        let away_team = game["away"].clone();
        if let Some(fields) = game.as_object_mut() {
            for gone in ["playoffs", "odds_source"] {
                fields.remove(gone);
            }
            fields.insert("away_score".into(), json!(away));
            fields.insert("home_score".into(), json!(home));
            fields.insert(
                "champion".into(),
                json!({"root_for": away_team, "tier": tier, "swing": swing}),
            );
        }
        game
    };
    let mut won = finished(&games[0], 27, 20, "matters", -0.0019);
    won["spread_line"] = json!(-3.5);
    let lost = finished(&games[1], 10, 24, "small", -0.0004);
    guide["games"] = json!(games[2..]);
    guide["played"] = json!([won, lost]);
    guide["generated_at"] = json!(BEFORE_THE_WEEK);
    guide
}

/// A finished game shows its score and whether it was good or bad for the
/// team, collapsed, opening onto what we said before it.
#[test]
fn finished_games_show_the_final_score_and_whether_it_was_good_or_bad() {
    let original = sample();
    let id = |i: usize| {
        original["games"][i]["id"]
            .as_str()
            .unwrap_or_default()
            .to_string()
    };
    let html = schedule(&partly_played(), BEFORE_THE_WEEK);
    let section = one(&html, "week-ahead");
    assert_eq!(
        by_class(section, "week-game").len(),
        original["games"].as_array().map_or(0, Vec::len)
    );
    let finals = by_class(section, "final");
    let row = |id: &str| {
        finals
            .iter()
            .find(|r| attr(r, "data-game") == Some(id))
            .copied()
            .unwrap_or_else(|| panic!("no final row for {id}"))
    };
    let good = row(&id(0));
    let summary = |row: &str| {
        let at = row.find("<summary").unwrap_or_else(|| panic!("no summary"));
        text(element(row, at, "summary"))
    };
    assert!(summary(good).contains("Final"));
    assert!(summary(good).contains("27, "));
    assert!(summary(good).contains(" 20"));
    assert!(summary(good).contains("Good for the Bears"));
    // Collapsed: what we said is inside a closed details, in the past tense.
    assert!(good.contains("<details") && !good.contains("open=\"true\""));
    let words = text(good);
    assert!(words.contains("We rooted for the"), "{words}");
    let bad = row(&id(1));
    assert!(summary(bad).contains("Bad for the Bears"));
    assert!(summary(bad).contains("24, "));
    // Games still to come keep their predictions.
    let upcoming = by_class(section, "week-game")
        .into_iter()
        .filter(|r| !attr(r, "class").unwrap_or_default().contains("final"))
        .filter(|r| !by_class(r, "week-matters").is_empty())
        .count();
    assert_eq!(
        upcoming,
        original["games"].as_array().map_or(0, Vec::len) - 2
    );
}

/// The schedule's row for `id`: its time column, teams, pill and all of
/// its words.
fn week_row(html: &str, id: &str) -> [String; 4] {
    let row = by_class(html, "week-game")
        .into_iter()
        .find(|r| attr(r, "data-game") == Some(id))
        .unwrap_or_else(|| panic!("no row for {id}"));
    let part = |class| text(one(row, class));
    [
        part("week-time"),
        part("teams"),
        part("week-matters"),
        text(row),
    ]
}

/// Without live scores the clock alone says a game is on or over, as in
/// the guide.
#[test]
fn the_schedule_knows_a_game_is_on_or_over_by_the_clock() {
    let html = schedule(&sample(), SUNDAY_EVENING);
    let [time, teams, pill, _] = week_row(&html, "2026_12_SEA_SF");
    assert_eq!(time, "In progress");
    assert_eq!(teams, "Seahawks at 49ers");
    assert!(pill.starts_with("Root for the Seahawks"), "{pill}");
    let [time, teams, pill, all] = week_row(&html, "2026_12_NO_CIN");
    assert_eq!(time, "Played");
    assert_eq!(teams, "Saints at Bengals");
    assert_eq!(pill, "Played, updating soon");
    assert!(
        all.contains("Was on ") && !all.contains("Root for"),
        "{all}"
    );
    // Sunday night's game hasn't started.
    let [time, ..] = week_row(&html, "2026_12_LV_CLE");
    assert!(time.ends_with(" PM ET"), "{time}");
}

/// With them, the score and the game clock, then the final.
#[test]
fn the_schedule_shows_live_scores_and_finals() {
    let feed = |age| Some(scoreboard(age, "live", three_games()));
    let html = live_schedule(&sample(), SUNDAY_AFTERNOON, feed(8));
    let [time, teams, pill, _] = week_row(&html, "2026_12_SEA_SF");
    assert_eq!(time, "Q3 4:12");
    assert_eq!(teams, "Seahawks 17, 49ers 14");
    assert!(pill.starts_with("Root for the Seahawks"), "{pill}");
    let [time, teams, pill, _] = week_row(&html, "2026_12_NO_CIN");
    assert_eq!(time, "Final");
    assert_eq!(teams, "Saints 20, Bengals 23");
    assert_eq!(pill, "Played, updating soon");
    assert!(text(one(&html, "live-status")).starts_with("Live scores updated 8 seconds ago"));
    // Old scores come down, as in the guide; finals stay.
    let html = live_schedule(&sample(), SUNDAY_AFTERNOON, feed(150));
    let [time, teams, ..] = week_row(&html, "2026_12_SEA_SF");
    assert_eq!(time, "In progress");
    assert_eq!(teams, "Seahawks at 49ers");
    assert_eq!(week_row(&html, "2026_12_NO_CIN")[0], "Final");
}

// ---- Why it matters (decision 0021, part 3) ----

/// Each card's one row starts closed, counts its reasons the way a fan
/// would say them and holds the disagree button. The chevron is computed
/// style, so it stays a browser test (`why.spec.ts`).
#[test]
fn why_it_matters_is_one_closed_row_with_a_count_and_the_disagree_button() {
    let html = guide(&sample(), Arm::A, BEFORE_THE_WEEK, None).html();
    let list = one(&html, "picks");
    let cards: Vec<&str> = by_class(list, "game")
        .into_iter()
        .filter(|c| c.starts_with("<li"))
        .collect();
    assert!(cards.len() > 2, "{} cards", cards.len());
    for card in cards {
        let details = one(card, "why-disclosure");
        assert!(details.starts_with("<details"), "{details}");
        assert!(!details.contains(" open"), "opened: {details}");
        let at = details
            .find("<summary")
            .unwrap_or_else(|| panic!("no summary"));
        let summary = text(element(details, at, "summary"));
        let reasons = by_class(details, "why")
            .first()
            .map_or(0, |list| list.matches("<li").count());
        assert_eq!(summary, format!("Why it matters ({reasons})"));
        assert!(reasons > 0);
        assert!(
            text(one(details, "disagree-button")).contains("Disagree? Tell us why"),
            "{}",
            text(details)
        );
    }
}

// ---- The menu (BEAR-022, decision 0021) and the places it links ----

/// Every `<a>` in some HTML: its words, `href` and `aria-current`.
fn links(html: &str) -> Vec<(String, String, Option<String>)> {
    let mut found = Vec::new();
    let mut at = 0;
    while let Some(i) = html[at..].find("<a ") {
        let start = at + i;
        let link = element(html, start, "a");
        let open = &link[..link.find('>').unwrap_or(link.len())];
        found.push((
            text(link),
            attr(open, "href").unwrap_or_default().to_string(),
            attr(open, "aria-current").map(str::to_string),
        ));
        at = start + link.len();
    }
    found
}

#[component]
fn MenuAt(place: Place, team: String) -> Element {
    let view = use_signal(|| place);
    rsx! {
        crate::view::SiteNav { view, team: team.clone(), week: None }
    }
}

fn menu(place: Place, team: &str) -> Screen {
    let props = MenuAtProps {
        place,
        team: team.to_string(),
    };
    Screen::new(MenuAt, props, &[])
}

/// The nine places in order, the one being read marked, and the static
/// pages linked for the fan's team: the standings (BEAR-019), the team's
/// game in the injury reports (BEAR-020) and its stats (BEAR-021).
#[test]
fn the_menu_links_every_place_and_the_static_pages_for_the_team() {
    let screen = menu(Place::Schedule, "CHI");
    screen.assert_role("navigation", "Site menu");
    let all = links(&screen.html());
    let words: Vec<&str> = all.iter().map(|(w, _, _)| w.as_str()).collect();
    assert_eq!(
        words,
        [
            "Picks",
            "Threats",
            "Schedule",
            "Watch",
            "Standings",
            "Matchups",
            "Injuries",
            "Stats",
            "How it works"
        ]
    );
    let current: Vec<&str> = all
        .iter()
        .filter(|(_, _, c)| c.as_deref() == Some("page"))
        .map(|(w, _, _)| w.as_str())
        .collect();
    assert_eq!(current, ["Schedule"]);
    let href = |place: &str| {
        all.iter()
            .find(|(w, _, _)| w == place)
            .map(|(_, h, _)| h.as_str())
            .unwrap_or_else(|| panic!("no {place}"))
    };
    assert_eq!(href("Standings"), "/standings");
    assert_eq!(href("Threats"), "/threats");
    assert_eq!(href("Injuries"), "/injuries#chi");
    assert_eq!(href("Stats"), "/stats/CHI");
    assert_eq!(href("Matchups"), "/matchups/CHI");
    assert_eq!(href("How it works"), "/how-it-works");

    let kc = links(&menu(Place::How, "KC").html());
    assert!(kc.contains(&("Injuries".into(), "/injuries?team=KC#kc".into(), None)));
    assert!(kc.contains(&("Stats".into(), "/stats/KC".into(), None)));
    assert!(kc.contains(&("Matchups".into(), "/matchups/KC".into(), None)));
    assert!(kc.contains(&("Standings".into(), "/standings?team=KC".into(), None)));
    assert!(kc.contains(&(
        "How it works".into(),
        "/how-it-works".into(),
        Some("page".into())
    )));
}

/// The standings, injury reports and stats are their own static pages, so
/// none of them rides along with the guide's first paint (decision 0018).
#[test]
fn the_guide_carries_none_of_the_static_pages() {
    let html = guide(&sample(), Arm::A, BEFORE_THE_WEEK, None).html();
    for gone in ["playoff seeding", "Game status", "League leaders"] {
        assert!(!html.contains(gone), "{gone}");
    }
}

// ---- The footer and the Support note (revenue phase 2) ----

#[component]
fn PageEnd(team: String) -> Element {
    rsx! {
        crate::Footer { team }
    }
}

fn page_end(team: &str) -> Screen {
    let props = PageEndProps {
        team: team.to_string(),
    };
    Screen::new(PageEnd, props, &[])
}

/// Help, Privacy and the money page keep another team in their address,
/// so their menu leads back to it (decision 0021).
#[test]
fn the_footers_own_pages_keep_the_team() {
    let html = page_end("DET").html();
    for address in [
        "/help?team=DET#privacy",
        "/help?team=DET#getting-help",
        "/money?team=DET",
    ] {
        assert!(html.contains(&format!("href=\"{address}\"")), "{address}");
    }
}

/// About goes to the jimhillr site; Privacy and Help to the guide Bear
/// Down serves itself; nothing links the forge (Jim, 2026-12-05, PRV-002).
#[test]
fn the_footer_links_about_privacy_and_help_and_no_source() {
    let screen = page_end("CHI");
    screen.assert_role("navigation", "Bear Down");
    let html = screen.html();
    let footer = one(&html, "ds-site-footer");
    let nav = &footer[footer.find("<nav").unwrap_or_else(|| panic!("no nav"))..];
    let nav = element(nav, 0, "nav");
    assert_eq!(
        links(nav),
        [
            ("About".into(), "https://www.jimhillr.com".into(), None),
            ("Privacy".into(), "/help#privacy".into(), None),
            ("Help".into(), "/help#getting-help".into(), None),
        ]
    );
    assert!(!footer.contains("github.com"));
    assert!(text(footer).contains("Bear Down by jimhillr"));
    assert!(by_class(&html, "ds-theme-picker").is_empty());
}

/// Bear Down stays free, doesn't take money yet, and links only its own
/// money page; no sponsor link.
#[test]
fn the_support_note_says_free_and_links_only_the_money_page() {
    let html = page_end("CHI").html();
    let note = one(&html, "ds-support");
    assert!(note.starts_with("<details id=\"support\"") || note.contains("id=\"support\""));
    assert!(!note[..note.find('>').unwrap_or(0)].contains(" open"));
    let words = text(note);
    assert!(
        words.contains("Bear Down is free and stays free"),
        "{words}"
    );
    assert!(words.contains("We don't take money yet"), "{words}");
    assert!(!words.contains("GitHub"), "{words}");
    assert_eq!(
        links(note),
        [("See where the money goes".into(), "/money".into(), None)]
    );
    assert!(by_class(&html, "sponsor-link").is_empty());
    assert!(!html.contains("github.com/sponsors"));
    assert!(crate::SPONSOR_URL.is_none());
}

// ---- How it works: the record (BEAR-016) ----

const RECORD: &str = include_str!("../public/record.json");

fn record() -> Value {
    serde_json::from_str(RECORD).unwrap_or_else(|e| panic!("public/record.json: {e}"))
}

fn how(report: Option<Result<Report, String>>) -> Screen {
    Screen::new(HowItWorks, HowItWorksProps { report }, &[])
}

fn how_with(record: &Value) -> Screen {
    how(Some(Report::parse(&record.to_string())))
}

/// A table's caption.
fn captions(html: &str) -> Vec<String> {
    let mut found = Vec::new();
    let mut at = 0;
    while let Some(i) = html[at..].find("<caption") {
        let caption = element(html, at + i, "caption");
        found.push(text(caption));
        at += i + caption.len();
    }
    found
}

/// The table with this caption, each row's words.
fn table_rows(html: &str, caption: &str) -> Vec<String> {
    let table = by_class(html, "calibration")
        .into_iter()
        .find(|t| captions(t).first().map(String::as_str) == Some(caption))
        .unwrap_or_else(|| panic!("no table {caption:?} in {:?}", captions(html)));
    let body = &table[table.find("<tbody").unwrap_or_else(|| panic!("no tbody"))..];
    let mut rows = Vec::new();
    let mut at = 0;
    while let Some(i) = body[at..].find("<tr") {
        let row = element(body, at + i, "tr");
        // Cells read apart, as a screen reader names the row.
        rows.push(text(&row.replace("</t", " </t")));
        at += i + row.len();
    }
    rows
}

#[test]
fn the_record_is_scored_and_says_when_it_is_too_small_to_judge() {
    let screen = how_with(&record());
    let html = screen.html();
    let section = text(&html);
    assert!(
        section.contains("Since December 13, 2026, every build is saved as published"),
        "{section}"
    );
    assert!(
        table_rows(&html, "Our game picks: 12 played, 4 still to play.")
            .contains(&"70 to 80% 3 74% 100%".to_string())
    );
    assert!(section.contains("Too few games to judge yet"));
    assert!(section.contains("playoffs when the field is set (64 waiting)"));
    assert!(text(one(&html, "model-version")).starts_with("Model version "));
}

#[test]
fn the_game_picks_split_into_the_line_and_elo_once_elo_has_30_scored() {
    let mut split = record();
    let games = |scored: u32, pending: u32| {
        let mut games = split["games"].clone();
        games["scored"] = json!(scored);
        games["pending"] = json!(pending);
        games
    };
    let by_source = json!([
        {"source": "line", "games": games(10, 3)},
        {"source": "elo", "games": games(30, 1)},
        {"source": "unknown", "games": games(2, 0)},
    ]);
    split["games"] = games(42, 4);
    split["by_source"] = by_source;
    let html = how_with(&split).html();
    let all = captions(&html);
    assert!(
        !all.iter().any(|c| c.starts_with("Our game picks: ")),
        "{all:?}"
    );
    assert!(all.contains(
        &"Our game picks from the betting line: 10 played, 3 still to play.".to_string()
    ));
    assert!(all.contains(
        &"Our game picks from Elo ratings, before a line was posted: 30 played, 1 still to play."
            .to_string()
    ));
    assert!(text(&html).contains("2 played games are in neither table"));
}

#[test]
fn with_no_record_yet_it_says_the_record_is_starting() {
    let mut empty = record();
    let none =
        json!({"scored": 0, "pending": 0, "brier": null, "base_rate_brier": null, "bins": []});
    empty["started"] = Value::Null;
    empty["builds"] = json!(0);
    empty["models"] = json!([]);
    for goal in ["games", "playoffs", "champion"] {
        empty[goal] = none.clone();
    }
    let html = how_with(&empty).html();
    assert!(text(&html).contains("starting now"));
    assert!(
        !captions(&html)
            .iter()
            .any(|c| c.starts_with("Our game picks"))
    );
    assert!(
        by_class(&html, "accuracy-more")
            .iter()
            .any(|d| { text(d).starts_with("Tested on 2005") })
    );
}

#[test]
fn a_record_that_cant_be_loaded_says_so_and_still_explains_the_model() {
    let screen = how(Some(Err("The server answered 404.".to_string())));
    let html = screen.html();
    assert!(
        text(&html).contains(
            "The record of past predictions couldn't be loaded. The server answered 404."
        ),
        "{}",
        text(&html)
    );
    screen.assert_role("heading", "What the model uses");
    screen.assert_role("heading", "What it can't see");
    assert!(by_class(&html, "model-version").is_empty());
}
