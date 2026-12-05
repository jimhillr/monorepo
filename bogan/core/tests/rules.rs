//! One test group per requirement in bogan/docs/requirements.md; the
//! `bogn_00N_` names are what evals.toml's cargo evals match.

mod common;

use bogan_core::{Evidence, Stage, Summary, check_listing, parse_listing};
use common::{board, rules};

#[test]
fn the_sample_listing_passes_every_rule() {
    assert_eq!(check_listing(&board()), vec![]);
}

// BOGN-001: every listing names its maker

#[test]
fn bogn_001_a_listing_without_a_making_hop_is_rejected() {
    let mut listing = board();
    listing.hops.retain(|hop| hop.stage != Stage::Making);
    assert_eq!(rules(&check_listing(&listing)), ["BOGN-001"]);
}

#[test]
fn bogn_001_a_maker_must_be_named() {
    for who in [
        "unknown",
        "",
        "  ",
        "Factory in China",
        "a factory",
        "Supplier",
        "Bloomington, Indiana, US",
    ] {
        let mut listing = board();
        listing.hops[1].who = who.to_string();
        let found = rules(&check_listing(&listing));
        assert!(found.contains(&"BOGN-001"), "who = {who:?} was accepted");
    }
}

#[test]
fn bogn_001_a_named_maker_may_mention_a_factory() {
    let mut listing = board();
    listing.hops[1].who = "Hartley Factory Co-op".to_string();
    assert_eq!(check_listing(&listing), vec![]);
}

// BOGN-002: a listing has no hidden hops

#[test]
fn bogn_002_the_chain_must_end_with_the_hop_that_reaches_the_buyer() {
    let mut listing = board();
    listing.hops.pop();
    assert_eq!(rules(&check_listing(&listing)), ["BOGN-002"]);
}

#[test]
fn bogn_002_selling_also_reaches_the_buyer() {
    let mut listing = board();
    listing.hops[2].stage = Stage::Selling;
    assert_eq!(check_listing(&listing), vec![]);
}

#[test]
fn bogn_002_an_empty_chain_is_rejected() {
    let mut listing = board();
    listing.hops.clear();
    assert!(rules(&check_listing(&listing)).contains(&"BOGN-002"));
}

#[test]
fn bogn_002_an_unknown_hop_is_written_not_left_blank() {
    let mut listing = board();
    listing.hops[0].who = String::new();
    assert_eq!(rules(&check_listing(&listing)), ["BOGN-002"]);
    listing.hops[0].who = "unknown".to_string();
    assert_eq!(check_listing(&listing), vec![]);
}

// BOGN-003: every hop shows its evidence level

#[test]
fn bogn_003_an_unknown_evidence_level_does_not_parse() {
    let text = common::BOARD.replace("evidence = \"declared\"", "evidence = \"trusted\"");
    assert!(parse_listing(&text).is_err());
    let text = common::BOARD.replace("evidence = \"declared\"\n", "");
    assert!(parse_listing(&text).is_err(), "a hop with no level parsed");
}

#[test]
fn bogn_003_a_documented_hop_needs_proof_and_a_check() {
    let mut listing = board();
    listing.hops[0].proof = None;
    assert_eq!(rules(&check_listing(&listing)), ["BOGN-003"]);

    let mut listing = board();
    listing.hops[0].checked = None;
    assert_eq!(rules(&check_listing(&listing)), ["BOGN-003"]);

    let mut listing = board();
    if let Some(check) = listing.hops[0].checked.as_mut() {
        check.on = "December 2".to_string();
    }
    assert_eq!(rules(&check_listing(&listing)), ["BOGN-003"]);
}

#[test]
fn bogn_003_a_verified_hop_needs_who_when_and_how() {
    let mut listing = board();
    listing.hops[1].verified = None;
    assert_eq!(rules(&check_listing(&listing)), ["BOGN-003"]);

    let mut listing = board();
    if let Some(verified) = listing.hops[1].verified.as_mut() {
        verified.note = " ".to_string();
    }
    assert_eq!(rules(&check_listing(&listing)), ["BOGN-003"]);
}

#[test]
fn bogn_003_a_declared_hop_carries_no_record() {
    let mut listing = board();
    listing.hops[2].proof = Some("Receipt".to_string());
    assert_eq!(rules(&check_listing(&listing)), ["BOGN-003"]);
}

#[test]
fn bogn_003_dates_are_checked() {
    use bogan_core::rules::is_date;
    assert!(is_date("2026-12-02"));
    for bad in [
        "2026-13-02",
        "2026-12-00",
        "26-12-02",
        "2026-1-02",
        "2026/12/02",
        "",
    ] {
        assert!(!is_date(bad), "{bad} passed");
    }
}

// BOGN-004: the transparency summary never hides what is only claimed

#[test]
fn bogn_004_the_summary_counts_every_level() {
    let summary = Summary::of(&board());
    assert_eq!(summary.hops, 3);
    assert_eq!(summary.backed, 2);
    assert_eq!(summary.unknown, 0);
    assert_eq!(summary.making, Some(Evidence::Verified));
    assert!(summary.making_backed());
    assert_eq!(
        summary.to_string(),
        "3 hops: 2 documented or verified, 0 unknown. Making hop: verified."
    );
}

#[test]
fn bogn_004_a_declared_maker_and_unknown_hops_show() {
    let mut listing = board();
    listing.hops[1].evidence = Evidence::Declared;
    listing.hops[1].verified = None;
    listing.hops[0].who = "unknown".to_string();
    let summary = Summary::of(&listing);
    assert!(!summary.making_backed());
    assert_eq!(
        summary.to_string(),
        "3 hops: 1 documented or verified, 1 unknown. Making hop: declared by the seller only."
    );
}

#[test]
fn bogn_004_the_summary_adds_no_score_or_label() {
    let text = Summary::of(&board()).to_string().to_lowercase();
    for word in [
        "score",
        "grade",
        "rating",
        "ethical",
        "local",
        "sustainable",
        "%",
    ] {
        assert!(!text.contains(word), "the summary says {word}: {text}");
    }
}

// BOGN-006: buyers buy through the seller's own link

#[test]
fn bogn_006_a_listing_without_a_buy_link_is_rejected() {
    for url in [
        None,
        Some(""),
        Some("http://ridgewoodshop.example"),
        Some("https://"),
        Some("ridgewoodshop.example"),
    ] {
        let mut listing = board();
        listing.buy_url = url.map(str::to_string);
        assert_eq!(
            rules(&check_listing(&listing)),
            ["BOGN-006"],
            "buy_url {url:?}"
        );
    }
}

#[test]
fn bogn_006_an_email_address_is_a_buy_link() {
    let mut listing = board();
    listing.buy_url = Some("mailto:sam@ridgewoodshop.example".to_string());
    assert_eq!(check_listing(&listing), vec![]);
}

#[test]
fn bogn_006_a_listing_has_no_checkout_fields() {
    let text = format!(
        "{}\ncheckout = true\n",
        common::BOARD.split("[[hop]]").next().unwrap_or("")
    );
    assert!(parse_listing(&text).is_err(), "an unknown field parsed");
}
