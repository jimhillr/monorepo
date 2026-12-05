//! The CI gate: every file in `bogan/listings/` meets the rules, so a
//! listing that breaks one can't be merged or published.

#![expect(
    clippy::expect_used,
    reason = "a test fails loudly when its setup does"
)]

use std::path::Path;

#[test]
fn every_listing_in_the_catalog_passes() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../listings");
    let catalog = bogan_core::load(&root).expect("bogan/listings/ is readable");
    let findings: Vec<String> = catalog.findings.iter().map(ToString::to_string).collect();
    assert!(
        findings.is_empty(),
        "bogan/listings/ breaks the rules:\n{}",
        findings.join("\n")
    );
    assert!(
        catalog.listings.len() >= 3,
        "the three sample listings are there"
    );
}

#[test]
fn the_samples_are_marked_as_examples() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../listings");
    let catalog = bogan_core::load(&root).expect("bogan/listings/ is readable");
    for listing in &catalog.listings {
        assert!(
            listing.example,
            "{} is not a sample: real sellers come in phase 3",
            listing.id
        );
    }
    for (id, summary) in catalog.summaries() {
        println!("{id}: {summary}");
    }
}
