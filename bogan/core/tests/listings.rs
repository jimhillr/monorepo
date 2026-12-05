//! Every listing committed in `bogan/listings/` passes the rules, so a
//! listing that breaks one fails `mise run ci` and can't be published.

use std::path::Path;

use bogan_core::{Summary, load};

#[test]
fn every_committed_listing_passes_the_rules() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../listings");
    let sellers = load(&root).unwrap_or_else(|problems| {
        let lines: Vec<String> = problems.iter().map(ToString::to_string).collect();
        panic!(
            "{} problem(s) in bogan/listings/:\n{}",
            lines.len(),
            lines.join("\n")
        )
    });
    assert!(!sellers.is_empty(), "bogan/listings/ holds no sellers");
    for seller in &sellers {
        for listing in &seller.listings {
            assert!(Summary::of(listing).hops > 0);
        }
    }
}
