//! What is certain, above any odds (BEAR-024): the Bears on December 25,
//! 2026, 12-3 and in the playoffs, as `bear_down` writes it. The CLI's own
//! test holds the two fixtures to its words and markup
//! (`cli/src/clinch/tests.rs`), so the prerendered page and the app agree.

use super::*;

pub(super) const CLINCH: &str = include_str!("../../tests/fixtures/clinch.json");
pub(super) const CLINCH_HTML: &str = include_str!("../../tests/fixtures/clinch.html");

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
    assert!(at("clinch-head") < at("Our estimates"));
    assert!(at("Our estimates") < at("Win the Super Bowl"));
}

#[test]
fn a_clinched_playoff_spot_has_no_odds() {
    let html = page(&with(bears()));
    assert!(!text(one(&html, "odds")).contains("Make the playoffs"));
    // Without the section (an older guide, a past week) they stay.
    let older = page(&sample());
    assert!(by_class(&older, "clinch").is_empty());
    assert!(text(one(&older, "odds")).contains("Make the playoffs"));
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
    json["clinch"]["moves"] = json!([{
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

/// A guide written before `moves` still makes its picks from `helps`.
#[test]
fn an_older_guide_reads_its_helps() {
    let mut json = with(bears());
    let id = json["games"][0]["id"].clone();
    let side = json!([{"id": id, "root_for": "SEA", "line": "It counts."}]);
    json["clinch"]["helps"] = side;
    if let Some(clinch) = json["clinch"].as_object_mut() {
        clinch.remove("moves");
    }
    assert_eq!(text(one(&page(&json), "certain")), "It counts.");
}

#[test]
fn a_strength_of_victory_game_comes_after_the_ones_that_count() {
    let mut json = with(bears());
    let line = "A Commanders win raises the Bears' strength of victory.";
    json["clinch"]["moves"] = json!([
        {"id": "2026_12_WAS_ARI", "root_for": "WAS", "decided_by": "strength", "line": line},
        {"id": "2026_12_SEA_SF", "root_for": "SEA", "decided_by": "rules",
         "line": "A 49ers loss counts toward the NFC No. 1 seed.", "note": "On the other side: x."},
    ]);
    let html = page(&json);
    let order: Vec<_> = by_class(&html, "game")
        .iter()
        .take(2)
        .filter_map(|game| attr(game, "data-game"))
        .collect();
    assert_eq!(order, ["2026_12_SEA_SF", "2026_12_WAS_ARI"]);
    assert_eq!(text(one(&html, "certain-note")), "On the other side: x.");
    // With nothing but strength of victory, no magic number is claimed.
    if let Some(moves) = json["clinch"]["moves"].as_array_mut() {
        moves.truncate(1);
    }
    let html = page(&json);
    assert!(!text(one(&html, "explain")).contains("magic number"));
    assert_eq!(text(one(&html, "certain")), line);
}

#[test]
fn the_rules_make_the_pick_where_the_odds_make_none() {
    let mut json = with(bears());
    let games = json["games"].as_array().cloned().unwrap_or_default();
    let Some(quiet) = games.iter().find(|g| g["champion"]["root_for"].is_null()) else {
        panic!("the sample has a game with no pick");
    };
    let id = quiet["id"].as_str().unwrap_or_default();
    json["clinch"]["moves"] = json!([{
        "id": id, "root_for": quiet["away"], "line": "It counts toward the NFC North.",
    }]);
    let html = page(&json);
    let own = card(&html, id);
    assert!(text(one(own, "pick")).starts_with("Root for the "));
    assert!(by_class(own, "impact").is_empty(), "no odds to show");
    assert!(one(&html, "picks").contains(id), "not folded away");
    assert!(!one(&html, "fold-quiet").contains(id));
}

/// What is proven of a game goes before the odds, whichever way they lean.
#[test]
fn a_proven_game_is_folded_away_or_kept_whatever_the_odds_say() {
    let mut json = with(bears());
    let games = json["games"].as_array().cloned().unwrap_or_default();
    let find = |picked: bool| {
        let game = games.iter().find(|game| {
            let own = game["away"] == "CHI" || game["home"] == "CHI";
            !own && game["champion"]["root_for"].is_null() != picked
        });
        game.and_then(|game| game["id"].as_str())
            .unwrap_or_default()
    };
    let (picked, quiet) = (find(true), find(false));
    json["clinch"]["moves"] = json!([]);
    json["clinch"]["cannot_matter"] = json!([picked]);
    json["clinch"]["can_matter"] = json!([quiet]);
    let html = page(&json);
    assert!(one(&html, "fold-quiet").contains(picked));
    let never = card(&html, picked);
    assert_eq!(text(one(never, "pick")), "Doesn't matter");
    assert!(text(never).contains("No result here can change the Bears' seed"));
    assert!(by_class(never, "impact").is_empty());
    assert!(one(&html, "picks").contains(quiet));
    let can = card(&html, quiet);
    assert_eq!(text(one(can, "pick")), "Can matter");
    assert!(text(can).contains("This game can change the Bears' seed."));
}

#[test]
fn a_pick_says_what_is_proven_and_when_it_depends() {
    let mut json = with(bears());
    let depends =
        "It depends on other games: in some finishes the NFC North needs a Rams win instead.";
    json["clinch"]["moves"] = json!([{
        "id": "2026_12_SEA_SF", "root_for": "SEA", "decided_by": "proven", "line": "It counts.",
        "depends": depends, "proven": "Proven: it never hurts.",
    }]);
    let html = page(&json);
    let own = card(&html, "2026_12_SEA_SF");
    assert_eq!(text(one(own, "certain-note")), depends);
    assert_eq!(
        text(one(one(own, "why-disclosure"), "proven")),
        "Proven: it never hurts."
    );
    // It moves no magic number, so none is claimed.
    assert!(!text(one(&html, "explain")).contains("magic number"));
}

#[test]
fn the_rules_win_where_the_odds_take_the_other_side() {
    let mut json = with(bears());
    // The odds root for the Commanders, on a small swing.
    let id = "2026_12_WAS_ARI";
    json["clinch"]["moves"] = json!([{
        "id": id, "root_for": "ARI", "line": "A Commanders loss counts toward the NFC North.",
    }]);
    let html = page(&json);
    let own = card(&html, id);
    assert_eq!(text(one(own, "pick")), "Root for the Arizona Cardinals");
    assert!(by_class(own, "reason").is_empty() && by_class(own, "trade-off").is_empty());
    let why = one(own, "why-disclosure");
    assert_eq!(
        text(one(why, "overruled")),
        "Our estimates lean to the Commanders, but what counts toward clinching comes first."
    );
    assert!(
        text(by_class(why, "impact")[0]).starts_with('\u{2212}'),
        "it costs odds"
    );
    // It is certain, so it comes before every bigger swing.
    let first = by_class(&html, "game")[0];
    assert_eq!(attr(first, "data-game").as_deref(), Some(id));
    assert!(
        text(one(&html, "explain"))
            .starts_with("Games that count toward a magic number come first")
    );
}

#[test]
fn a_proven_side_shows_whatever_the_odds_say() {
    let mut json = with(bears());
    let games = json["games"].as_array().cloned().unwrap_or_default();
    let others: Vec<&Value> = games
        .iter()
        .filter(|game| game["away"] != "CHI" && game["home"] != "CHI")
        .collect();
    let picked = |game: &&&Value| !game["champion"]["root_for"].is_null();
    let id = |game: &Value| game["id"].as_str().unwrap_or_default().to_string();
    let quiet = *others
        .iter()
        .find(|game| !picked(game))
        .unwrap_or_else(|| panic!("a game with no pick"));
    let estimates: Vec<String> = others.iter().filter(picked).map(|game| id(game)).collect();
    let (either, never, open) = (&estimates[0], &estimates[1], &estimates[2]);
    json["clinch"]["moves"] = json!([]);
    json["proven"] = json!({
        "version": "4.0",
        "sides": [{"id": id(quiet), "root_for": quiet["home"], "by": "every_finish", "swing": 0}],
        "not_proven": [either], "cannot_matter": [never], "out_of_time": [open],
    });
    let html = page(&json);
    let side = card(&html, &id(quiet));
    assert!(text(one(side, "pick")).starts_with("Root for the "));
    assert!(text(one(side, "reason")).ends_with("can only help the Bears' seed."));
    assert!(text(one(side, "proven")).starts_with("Proven: however the other games go"));
    assert!(!text(side).contains('%') && by_class(side, "impact").is_empty());
    assert_eq!(
        text(one(card(&html, either), "pick")),
        "Could go either way"
    );
    assert!(one(&html, "fold-quiet").contains(never.as_str()));
    // The one the calculator hasn't settled keeps its numbers.
    assert_eq!(by_class(card(&html, open), "impact").is_empty(), false);
    let headings: Vec<String> = by_class(&html, "part").into_iter().map(text).collect();
    assert_eq!(
        headings,
        ["Our estimates, not proven yet", "Could go either way"]
    );
    assert!(text(one(&html, "explain")).starts_with("Proven picks come first"));
}
