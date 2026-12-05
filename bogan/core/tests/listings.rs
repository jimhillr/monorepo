//! Every committed listing and seller file in bogan/listings/ passes every
//! rule, so `mise run ci` fails before a broken listing can be published.

use std::path::Path;

#[test]
fn the_committed_listings_pass_every_rule() {
    let listings = Path::new(env!("CARGO_MANIFEST_DIR")).join("../listings");
    let problems = bogan_core::check_listings(&listings)
        .unwrap_or_else(|e| panic!("read {}: {e}", listings.display()));
    let lines: Vec<String> = problems
        .iter()
        .map(|p| format!("{}: {}", p.rule, p.message))
        .collect();
    assert!(
        lines.is_empty(),
        "listings that can't be published:\n{}",
        lines.join("\n")
    );
}
