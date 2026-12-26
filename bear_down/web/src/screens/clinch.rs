//! What is certain, above any odds (BEAR-024): the Bears on December 25,
//! 2026, 12-3 and in the playoffs, as `bear_down` writes it. The CLI's own
//! test holds the two fixtures to its words and markup
//! (`cli/src/clinch/tests.rs`), so the prerendered page and the app agree.

use super::*;

const CLINCH: &str = include_str!("../../tests/fixtures/clinch.json");
const CLINCH_HTML: &str = include_str!("../../tests/fixtures/clinch.html");

/// The sample guide with a `clinch` section.
fn with(clinch: Value) -> Value {
    let mut json = sample();
    json["clinch"] = clinch;
    json
}

fn bears() -> Value {
    serde_json::from_str(CLINCH).unwrap_or_else(|e| panic!("clinch.json: {e}"))
}

fn page(json: &Value) -> String {
    guide(json, Arm::A, BEFORE_THE_WEEK, None).html()
}

#[test]
fn what_is_certain_comes_first_and_as_the_prerendered_page_draws_it() {
    let html = page(&with(bears()));
    let section = one(&html, "clinch");
    assert_eq!(text(section), text(CLINCH_HTML));
    let classes = |html: &str| -> Vec<String> {
        html.split("class=\"")
            .skip(1)
            .filter_map(|rest| rest.split('"').next().map(ToString::to_string))
            .collect()
    };
    assert_eq!(classes(section), classes(CLINCH_HTML));
    let at = |what: &str| html.find(what).unwrap_or_else(|| panic!("no {what}"));
    assert!(at("clinch-head") < at("odds-head"));
    assert!(at("odds-head") < at("Win the Super Bowl"));
}

#[test]
fn a_clinched_playoff_spot_has_no_odds_and_no_ranking() {
    let html = page(&with(bears()));
    assert!(!text(one(&html, "odds")).contains("Make the playoffs"));
    assert!(!text(one(&html, "toggle")).contains("Make the playoffs"));
    // Without the section (an older guide, a past week) both stay.
    let older = page(&sample());
    assert!(by_class(&older, "clinch").is_empty());
    assert!(text(one(&older, "odds")).contains("Make the playoffs"));
    assert!(text(one(&older, "toggle")).contains("Make the playoffs"));
}

#[test]
fn the_rules_decide_who_is_out_before_the_odds_do() {
    let playoffs = |state: &str| {
        json!({"goals": [{
            "goal": "playoffs", "title": "Playoffs", "state": state, "value": "",
        }]})
    };
    // No simulated season got them in, but one possible finish still does.
    let mut open = with(playoffs("open"));
    open["focus"]["odds"]["playoffs"] = 0.0.into();
    assert!(!rooting(&open).eliminated());
    assert!(rooting(&with(playoffs("out"))).eliminated());
}

#[test]
fn a_card_says_how_its_game_counts() {
    let mut json = with(bears());
    let id = json["games"][0]["id"].clone();
    json["clinch"]["helps"] = json!([{
        "id": id, "root_for": "SEA", "line": "A 49ers loss counts toward the NFC No. 1 seed.",
    }]);
    let html = page(&json);
    let lines = by_class(&html, "certain");
    assert_eq!(lines.len(), 1);
    assert_eq!(
        text(lines[0]),
        "A 49ers loss counts toward the NFC No. 1 seed."
    );
}

#[test]
fn the_rules_make_the_pick_where_the_odds_make_none() {
    let mut json = with(bears());
    let games = json["games"].as_array().cloned().unwrap_or_default();
    let Some(quiet) = games.iter().find(|g| g["champion"]["root_for"].is_null()) else {
        panic!("the sample has a game with no pick");
    };
    let id = quiet["id"].as_str().unwrap_or_default();
    json["clinch"]["helps"] = json!([{
        "id": id, "root_for": quiet["away"], "line": "It counts toward the NFC North.",
    }]);
    let html = page(&json);
    let own = card(&html, id);
    assert!(text(one(own, "pick")).starts_with("Root for the "));
    assert!(by_class(own, "impact").is_empty(), "no odds to show");
    assert!(one(&html, "picks").contains(id), "not folded away");
    assert!(!one(&html, "fold-quiet").contains(id));
}
