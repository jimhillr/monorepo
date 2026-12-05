//! Tests for [`super`]: one group per requirement, named `bogn_<nnn>_` so
//! the cargo evals in `evals.toml` find them.

use super::*;

/// A listing that passes every rule: a documented making hop and a
/// declared shipping hop.
const GOOD: &str = r#"
id = "oak-board"
seller = "ridge"
title = "Oak board"
buy_url = "https://ridge.example/oak"

[[hop]]
stage = "making"
what = "Cut and shaped"
who = "Ridge Woodshop (Sam Ridge)"
where = "Bloomington, Indiana, US"
evidence = "documented"
proof = "Workshop photos with the board in progress"
checked = { by = "jim", on = "2026-12-02" }

[[hop]]
stage = "shipping"
what = "Shipped by the maker"
who = "USPS"
where = "Bloomington, Indiana, US"
evidence = "declared"
"#;

fn parse(text: &str) -> Listing {
    Listing::from_toml(text).unwrap_or_else(|e| panic!("{e}"))
}

/// The rules a listing breaks, by requirement.
fn broken(text: &str) -> Vec<&'static str> {
    check_listing(&parse(text)).iter().map(|p| p.rule).collect()
}

#[test]
fn good_listing_passes_every_rule() {
    assert_eq!(check_listing(&parse(GOOD)), vec![]);
}

#[test]
fn bogn_001_listing_without_a_making_hop_is_rejected() {
    let text = GOOD.replace("stage = \"making\"", "stage = \"finishing\"");
    assert_eq!(broken(&text), vec!["BOGN-001"]);
}

#[test]
fn bogn_001_making_hop_must_name_a_maker() {
    for who in ["unknown", "", "  ", "Factory in China", "a supplier", "OEM"] {
        let text = GOOD.replace("Ridge Woodshop (Sam Ridge)", who);
        assert!(broken(&text).contains(&"BOGN-001"), "who = {who:?}");
    }
}

#[test]
fn bogn_001_names_a_maker_accepts_people_and_workshops() {
    for who in [
        "Sam Ridge",
        "Ridge Woodshop",
        "Hollow Creek Sawmill",
        "Factory Lane Pottery",
    ] {
        assert!(names_a_maker(who), "{who}");
    }
}

#[test]
fn bogn_002_chain_must_end_at_the_buyer() {
    let text = GOOD.replace("stage = \"shipping\"", "stage = \"packing\"");
    assert_eq!(broken(&text), vec!["BOGN-002"]);
}

#[test]
fn bogn_002_chain_may_end_with_selling() {
    let text = GOOD.replace("stage = \"shipping\"", "stage = \"selling\"");
    assert_eq!(broken(&text), Vec::<&str>::new());
}

#[test]
fn bogn_002_a_chain_with_no_hops_is_rejected() {
    let text = GOOD.split("[[hop]]").next().unwrap_or_default();
    assert!(broken(text).contains(&"BOGN-002"));
}

#[test]
fn bogn_002_unknown_hop_is_kept_but_blank_is_rejected() {
    assert_eq!(
        broken(&GOOD.replace("\"USPS\"", "\"unknown\"")),
        Vec::<&str>::new()
    );
    assert_eq!(broken(&GOOD.replace("\"USPS\"", "\"\"")), vec!["BOGN-002"]);
}

#[test]
fn bogn_003_unknown_evidence_level_fails_to_parse() {
    let text = GOOD.replace("evidence = \"declared\"", "evidence = \"trusted\"");
    assert!(Listing::from_toml(&text).is_err());
}

#[test]
fn bogn_003_missing_evidence_level_fails_to_parse() {
    let text = GOOD.replace("evidence = \"declared\"", "");
    assert!(Listing::from_toml(&text).is_err());
}

#[test]
fn bogn_003_documented_hop_needs_proof_and_check() {
    let no_proof = GOOD.replace("proof = \"Workshop photos with the board in progress\"", "");
    assert_eq!(broken(&no_proof), vec!["BOGN-003"]);
    let no_check = GOOD.replace("checked = { by = \"jim\", on = \"2026-12-02\" }", "");
    assert_eq!(broken(&no_check), vec!["BOGN-003"]);
    let bad_date = GOOD.replace("2026-12-02", "Dec 2");
    assert_eq!(broken(&bad_date), vec!["BOGN-003"]);
}

#[test]
fn bogn_003_verified_hop_needs_who_when_and_how() {
    let verified = GOOD
        .replace("evidence = \"documented\"", "evidence = \"verified\"")
        .replace("proof = \"Workshop photos with the board in progress\"\n", "")
        .replace(
            "checked = { by = \"jim\", on = \"2026-12-02\" }",
            "verified = { by = \"jim\", on = \"2026-12-03\", note = \"Video call of the workshop\" }",
        );
    assert_eq!(broken(&verified), Vec::<&str>::new());
    let no_note = verified.replace("Video call of the workshop", "");
    assert_eq!(broken(&no_note), vec!["BOGN-003"]);
    let no_record = verified.replace(
        "verified = { by = \"jim\", on = \"2026-12-03\", note = \"Video call of the workshop\" }",
        "",
    );
    assert_eq!(broken(&no_record), vec!["BOGN-003"]);
}

#[test]
fn bogn_006_listing_without_buy_link_is_rejected() {
    let missing = GOOD.replace("buy_url = \"https://ridge.example/oak\"", "");
    assert!(Listing::from_toml(&missing).is_err());
    for url in [
        "",
        "http://ridge.example/oak",
        "https://",
        "ridge.example",
        "mailto:",
    ] {
        let text = GOOD.replace("https://ridge.example/oak", url);
        assert_eq!(broken(&text), vec!["BOGN-006"], "{url}");
    }
}

#[test]
fn bogn_006_email_buy_link_is_allowed() {
    let text = GOOD.replace("https://ridge.example/oak", "mailto:sam@ridge.example");
    assert_eq!(broken(&text), Vec::<&str>::new());
}

#[test]
fn bogn_006_no_checkout_fields() {
    let text = GOOD.replace(
        "title = \"Oak board\"",
        "title = \"Oak board\"\ncheckout = true",
    );
    assert!(Listing::from_toml(&text).is_err());
}

#[test]
fn bogn_011_seller_without_consent_is_rejected() {
    let seller = |consent: &str| {
        Seller::from_toml(&format!(
            "id = \"ridge\"\nname = \"Ridge Woodshop\"\ntown = \"Bloomington, Indiana\"\nconsent_on = \"{consent}\""
        ))
        .unwrap_or_else(|e| panic!("{e}"))
    };
    assert_eq!(check_seller(&seller("2026-12-01")), vec![]);
    assert_eq!(check_seller(&seller("yes")).len(), 1);
}
