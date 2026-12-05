//! A valid listing, like the product brief's example, for tests to change.

#![allow(dead_code)]

use bogan_core::{Listing, parse_listing};

pub const BOARD: &str = r#"
id = "oak-cutting-board"
seller = "ridge-woodshop"
title = "White oak cutting board"
price = { amount = 8500, currency = "USD" }
buy_url = "https://ridgewoodshop.example/boards/oak"
photos = ["oak-board-1.jpg"]

[[hop]]
stage = "material"
what = "Kiln-dried white oak boards"
who = "Hollow Creek Sawmill"
where = "Brown County, Indiana, US"
evidence = "documented"
proof = "Mill invoice, October 2026"
checked = { by = "jim", on = "2026-12-02" }

[[hop]]
stage = "making"
what = "Cut, glued, planed and shaped"
who = "Ridge Woodshop (Sam Ridge)"
where = "Bloomington, Indiana, US"
evidence = "verified"
verified = { by = "jim", on = "2026-12-03", note = "Video call of the workshop and a board in progress" }

[[hop]]
stage = "shipping"
what = "Shipped by the maker"
who = "USPS"
where = "Bloomington, Indiana, US"
evidence = "declared"
"#;

pub fn board() -> Listing {
    parse_listing(BOARD).unwrap_or_else(|e| panic!("the sample listing parses: {e}"))
}

/// The rules (such as `BOGN-001`) that `problems` names, in order.
pub fn rules(problems: &[bogan_core::Problem]) -> Vec<&'static str> {
    problems.iter().map(|p| p.rule).collect()
}
