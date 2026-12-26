//! Picks for a team that is out of the playoffs (`settled.rs`): its own
//! game, live and after it, and the way to the Schedule.

use super::*;

const WATCH: &str = include_str!("../../tests/fixtures/watch-chi.json");

/// The sample guide as `team`'s, once it is out.
fn out(team: &str) -> Value {
    let mut json = sample();
    json["team"] = team.into();
    json["banner"] = Value::Null;
    json["focus"]["odds"]["playoffs"] = 0.0.into();
    json["focus"]["odds"]["champion"] = 0.0.into();
    json
}

fn page(json: &Value, now: &str, feed: Option<Feed>) -> String {
    guide(json, Arm::A, now, feed).html()
}

#[test]
fn a_team_that_is_out_still_sees_its_own_game() {
    let html = page(&out("SF"), BEFORE_THE_WEEK, None);
    assert_eq!(by_class(&html, "game").len(), 1);
    let own = card(&html, "2026_12_SEA_SF");
    assert_eq!(text(one(own, "teams")), "Seahawks at 49ers");
    assert!(one(own, "game-name").starts_with("<h3"));
    assert_eq!(
        text(one(own, "meta")),
        "Sun, Nov 29 \u{b7} 4:25 PM ET \u{b7} 49ers favored"
    );
    assert_eq!(
        text(one(own, "why-disclosure")),
        "Win chance49ers 59% to win (betting line)"
    );
    assert_eq!(text(one(own, "pick")), "Root for the San Francisco 49ers");
    assert!(text(&html).contains("so no result can change their chances."));
    assert!(text(one(&html, "settled-next")).contains("See every game this week"));
    // Nothing to rank, so no goal tabs and no ranking line.
    assert!(by_class(&html, "games-head").is_empty());
    assert!(by_class(&html, "explain").is_empty());
}

#[test]
fn its_card_follows_the_game() {
    let json = out("SF");
    let feed = |state, extra| {
        let game = live_game("2026_12_SEA_SF", state, 17, 14, &extra);
        Some(scoreboard(8, "live", vec![game]))
    };
    let html = page(&json, SUNDAY_AFTERNOON, feed("in_progress", json!({})));
    let own = card(&html, "2026_12_SEA_SF");
    assert_eq!(
        text(one(own, "live-score")),
        "Seahawks 17, 49ers 14 \u{b7} Q3 4:12"
    );
    assert!(text(one(own, "pick")).starts_with("Root for"));

    // Without live scores the clock says it is on.
    let html = page(&json, SUNDAY_AFTERNOON, None);
    let own = card(&html, "2026_12_SEA_SF");
    assert_eq!(text(one(own, "live")), "In progress");

    let done = json!({"period": 4, "clock": ""});
    let html = page(&json, SUNDAY_AFTERNOON, feed("final", done));
    let own = card(&html, "2026_12_SEA_SF");
    assert_eq!(
        text(one(own, "live-score")),
        "Seahawks 17, 49ers 14 \u{b7} Final"
    );
    assert_eq!(text(one(own, "pick")), "Played, updating soon");
}

/// The Bears' week 12 game is over and out of the guide's games, so the
/// card is their next one, from the watch plan.
#[test]
fn once_its_game_is_played_the_next_one_shows_with_its_channel() {
    let mut json = out("CHI");
    json["watch"] = serde_json::from_str(WATCH).unwrap_or_else(|e| panic!("{e}"));
    let html = page(&json, SUNDAY_EVENING, None);
    assert_eq!(by_class(&html, "game").len(), 1);
    let own = card(&html, "2026_13_JAX_CHI");
    assert_eq!(text(one(own, "teams")), "Jaguars at Bears");
    assert_eq!(text(one(own, "meta")), "Sun, Dec 6 \u{b7} 1:00 PM ET");
    let watch = text(one(own, "watch-on"));
    assert!(watch.starts_with("Watch: CBS"), "{watch}");
    // Knocked out in the playoffs, it has no game left.
    json["round"] = "divisional".into();
    let html = page(&json, SUNDAY_EVENING, None);
    assert!(by_class(&html, "game").is_empty());
    assert!(text(&html).contains("nothing left to root for this season"));
}

/// The league sets week 18 only after week 17: until then the card names
/// both days it could be, as the Watch page does.
#[test]
fn week_18_says_its_time_is_not_set() {
    let mut json = out("CHI");
    json["watch"] = serde_json::from_str(WATCH).unwrap_or_else(|e| panic!("{e}"));
    let games = json["watch"]["in_market"]["games"].as_array_mut();
    let last = games.and_then(|games| games.last_mut());
    last.unwrap_or_else(|| panic!("a game"))["gametime"] = Value::Null;
    let html = page(&json, "2027-01-04T15:00:00Z", None);
    let own = card(&html, "2026_18_CHI_MIN");
    assert_eq!(text(one(own, "meta")), "Jan 9 or 10, time not set");
}
