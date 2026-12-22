//! The guide and the schedule on the pretend device
//! ([`design_system_pretend_device`](../../../design_system/pretend_device/README.md)):
//! what they show for a guide, a clock and a live scoreboard, with no
//! browser (E2E-001, standards decision 0053). These replaced the browser
//! tests that only read what the page renders; what needs a browser
//! (layout, styles, axe, the CSP, fetching, `@smoke` and one journey per
//! flow) stays in `web/tests`. The sample guide is `public/rooting.json`,
//! 2026 week 12 for the Bears.

use design_system_pretend_device::Screen;
use dioxus::prelude::*;
use serde_json::{Value, json};

use crate::data::{Goal, Rooting};
use crate::feedback::Arm;
use crate::live::{self, Feed};
use crate::view::Place;
use crate::week_ahead::WeekAhead;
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
    let goal = use_signal(Goal::default);
    let live_feed = use_signal(|| feed.clone());
    let clock = use_signal(|| now);
    let showing = use_signal(|| None);
    rsx! {
        Guide {
            rooting: rooting.clone(),
            archived: false,
            arm,
            prefs,
            goal,
            live_feed,
            clock,
            weeks: Vec::new(),
            showing,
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

/// Each card's id and its pick's words (`.root`), sorted: what an estimate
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

/// The Super Bowl list also shows each pick's playoff swing, signed for the
/// team picked: in the sample week a Seahawks win at San Francisco helps
/// the Bears' Super Bowl odds but costs them playoff odds (BEAR-002).
#[test]
fn a_super_bowl_pick_that_costs_playoff_odds_says_so() {
    let html = guide(&sample(), Arm::A, BEFORE_THE_WEEK, None).html();
    let sea = card(&html, "2026_12_SEA_SF");
    assert_eq!(text(one(sea, "root")), "Root for the Seattle Seahawks");
    assert_eq!(text(by_class(sea, "impact")[0]), "+1.5% Super Bowl odds");
    assert_eq!(
        text(one(sea, "impact secondary")),
        "\u{2212}1.4% playoff odds"
    );
    // Every other pick helps both goals, so it keeps its plus sign.
    let costs = by_class(&html, "impact secondary")
        .into_iter()
        .filter(|i| text(i).contains('\u{2212}'))
        .count();
    assert_eq!(costs, 1);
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
    assert!(meta("2026_12_SEA_SF").starts_with("Sun, Nov 29 · 4:25 PM ET · "));
    assert!(meta("2026_12_KC_BUF").starts_with("Thu, Nov 26 · 8:20 PM ET · "));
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

/// The playoff guide (decision 0008) drops the goals already decided
/// (BEAR-011). The fixture is the 2020 wild card round.
#[test]
fn after_the_wild_card_round_only_the_super_bowl_goal_is_left() {
    let mut later: Value = serde_json::from_str(WILD_CARD).unwrap_or_else(|e| panic!("{e}"));
    later["round"] = json!("divisional");
    let screen = guide(&later, Arm::A, BEFORE_THE_WEEK, None);
    assert_eq!(
        text(one(&screen.html(), "week")),
        "Divisional round, 2020 season"
    );
    screen.assert_role("button", "Bears Super Bowl");
    assert!(!screen.has_role("button", "NFC North"));
    assert!(!screen.has_role("button", "Make the playoffs"));
}

/// An older guide without `odds_source` still shows the win chance, with
/// no source (BEAR-007).
#[test]
fn an_older_guide_without_a_source_still_shows_the_win_chance() {
    let mut old = sample();
    for game in old["games"].as_array_mut().into_iter().flatten() {
        if let Some(game) = game.as_object_mut() {
            game.remove("odds_source");
        }
    }
    let html = guide(&old, Arm::A, BEFORE_THE_WEEK, None).html();
    let first = text(by_class(&html, "meta")[0]);
    assert!(first.ends_with("% to win"), "{first}");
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

// ---- Live scores, odds and stakes (BEAR-015) ----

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
        "Live scores are paused until midnight UTC."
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

#[test]
fn the_live_estimate_never_changes_the_picks() {
    let before = live_guide(scoreboard(8, "idle", Vec::new()));
    assert!(by_class(&before, "live-odds").is_empty());
    let during = live_guide(scoreboard(8, "live", vec![blowout()]));
    assert_eq!(by_class(&during, "live-odds").len(), 1);
    assert_eq!(verdicts(&during), verdicts(&before));
}

#[test]
fn finals_and_games_not_yet_on_make_no_live_estimate() {
    let games = vec![
        live_game(
            "2026_12_SEA_SF",
            "scheduled",
            0,
            0,
            &json!({"period": 0, "clock": "", "possession": ""}),
        ),
        live_game(
            "2026_12_NO_CIN",
            "final",
            20,
            23,
            &json!({"period": 4, "clock": "", "possession": ""}),
        ),
    ];
    let html = live_guide(scoreboard(8, "live", games));
    assert_eq!(
        text(one(card(&html, "2026_12_NO_CIN"), "live-score")),
        "Saints 20, Bengals 23 · Final"
    );
    assert!(by_class(&html, "live-odds").is_empty());
}

#[test]
fn scores_over_2_minutes_old_take_the_live_estimate_down() {
    let html = live_guide(scoreboard(150, "live", vec![blowout()]));
    assert!(text(one(&html, "live-status")).contains("hidden until they catch up"));
    assert!(by_class(&html, "live-odds").is_empty());
}

/// While games are on, each moves up or down by how much it can still
/// change the team's odds, and says how much that is.
#[test]
fn a_blowout_sinks_and_a_close_game_rises() {
    let before_html = live_guide(scoreboard(8, "idle", Vec::new()));
    let before = picks(&before_html);
    assert_eq!(before[0], "2026_12_SEA_SF");
    assert!(!text(one(&before_html, "explain")).contains("game on now"));

    // The Patriots level with the Chargers in the fourth.
    let close = live_game(
        "2026_12_NE_LAC",
        "in_progress",
        20,
        20,
        &json!({"kickoff": "2026-11-29T21:05:00Z", "period": 4, "clock": "5:00", "possession": "NE"}),
    );
    let html = live_guide(scoreboard(8, "live", vec![blowout(), close]));
    let after = picks(&html);
    assert_eq!(after[0], "2026_12_NE_LAC");
    assert_eq!(after.last().map(String::as_str), Some("2026_12_SEA_SF"));
    let (mut a, mut b) = (after.clone(), before.clone());
    a.sort();
    b.sort();
    assert_eq!(a, b);
    assert!(
        text(one(&html, "explain"))
            .contains("A game on now moves up or down by how much it can still change.")
    );
    let stake = text(one(card(&html, "2026_12_NE_LAC"), "at-stake"));
    assert!(
        stake.ends_with("% Super Bowl odds still at stake") && !stake.starts_with(' '),
        "{stake}"
    );
    assert!(by_class(card(&html, "2026_12_WAS_ARI"), "at-stake").is_empty());
}

#[test]
fn games_not_on_have_no_stake_and_no_what_if() {
    let final_only = live_game(
        "2026_12_NO_CIN",
        "final",
        20,
        23,
        &json!({"period": 4, "clock": "", "possession": ""}),
    );
    let html = live_guide(scoreboard(8, "live", vec![final_only]));
    assert!(!by_class(&html, "game").is_empty());
    assert!(by_class(&html, "what-if").is_empty());
    assert!(by_class(&html, "at-stake").is_empty());
}

// ---- The week ahead, the menu's Schedule (BEAR-018) ----

#[component]
fn ScheduleAt(rooting: Rooting, now: f64) -> Element {
    rsx! {
        WeekAhead { rooting: rooting.clone(), goal: Goal::SuperBowl, line: Arm::A.line(), now }
    }
}

/// The schedule for this guide, `now` being one hour after it was built
/// unless it says otherwise.
fn schedule(json: &Value, now: &str) -> String {
    let props = ScheduleAtProps {
        rooting: rooting(json),
        now: ms(now),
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
    assert!(
        words.contains("Line: ") && words.contains(" by 3.5"),
        "{words}"
    );
    assert!(words.contains("to win"), "{words}");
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
    assert!(text(one(&html, "week-stale")).contains("Not updated since 2026-01-01 00:00 UTC"));
}

#[test]
fn an_older_guide_without_lines_or_channels_still_shows_the_week() {
    let html = schedule(&sample(), "2026-11-27T00:00:00Z");
    let rows = by_class(&html, "week-game");
    assert_eq!(rows.len(), sample()["games"].as_array().map_or(0, Vec::len));
    assert!(!text(rows[0]).contains("Line:"));
    assert_eq!(text(by_class(&html, "week-tv")[0]), "TV: not listed");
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
            for gone in ["playoffs", "nfc_north", "odds_source"] {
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
    assert!(
        words.contains("The line was ") && words.contains(" by 3.5."),
        "{words}"
    );
    assert!(
        words.contains("We had the ") && words.contains("% to win."),
        "{words}"
    );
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
