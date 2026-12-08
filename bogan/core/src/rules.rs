//! The rules every listing must pass before it is published, each named by
//! the requirement it enforces (`docs/requirements.md`).

use std::fmt;

use crate::listing::{Evidence, Hop, Listing, Seller, Stage};

/// One broken rule.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Problem {
    /// The requirement it breaks, such as `BOGN-001`.
    pub rule: &'static str,
    pub message: String,
}

impl Problem {
    pub(crate) fn new(rule: &'static str, message: impl Into<String>) -> Self {
        Self {
            rule,
            message: message.into(),
        }
    }
}

impl fmt::Display for Problem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.rule, self.message)
    }
}

/// Words that name a kind of business, not a maker: "factory in China" or
/// "a supplier" says nothing about who made the thing.
const GENERIC_MAKERS: [&str; 7] = [
    "factory",
    "manufacturer",
    "supplier",
    "vendor",
    "oem",
    "workshop",
    "maker",
];

/// Whether `who` names a person or workshop, as a `making` hop needs
/// (BOGN-001): not blank, not `unknown`, and not a bare kind of business
/// with or without a place ("Factory in China", "a supplier").
#[must_use]
pub fn names_a_maker(who: &str) -> bool {
    let lower = who.trim().to_ascii_lowercase();
    let without_place = lower.split(" in ").next().unwrap_or_default().trim();
    let bare = without_place
        .strip_prefix("a ")
        .or_else(|| without_place.strip_prefix("an "))
        .or_else(|| without_place.strip_prefix("the "))
        .unwrap_or(without_place);
    !(bare.is_empty() || bare == "unknown" || GENERIC_MAKERS.contains(&bare))
}

/// Whether `date` looks like `YYYY-MM-DD`.
fn is_date(date: &str) -> bool {
    let parts: Vec<&str> = date.split('-').collect();
    matches!(parts.as_slice(), [y, m, d]
        if y.len() == 4 && m.len() == 2 && d.len() == 2
        && parts.iter().all(|p| p.bytes().all(|b| b.is_ascii_digit())))
}

fn blank(text: &str) -> bool {
    text.trim().is_empty()
}

/// BOGN-001: at least one `making` hop, and every `making` hop names its
/// maker.
fn named_maker(listing: &Listing, problems: &mut Vec<Problem>) {
    let making: Vec<&Hop> = listing
        .hops
        .iter()
        .filter(|hop| hop.stage == Stage::Making)
        .collect();
    if making.is_empty() {
        problems.push(Problem::new(
            "BOGN-001",
            "the chain has no `making` hop; name the person or workshop that made it",
        ));
    }
    for hop in making {
        if !names_a_maker(&hop.who) {
            problems.push(Problem::new(
                "BOGN-001",
                format!(
                    "the `making` hop's who is \"{}\"; name the person or workshop",
                    hop.who
                ),
            ));
        }
    }
}

/// BOGN-002: the chain ends at the hop that reaches the buyer, and no hop
/// leaves its who blank (an unknown party is written `unknown`).
fn no_hidden_hops(listing: &Listing, problems: &mut Vec<Problem>) {
    match listing.hops.last() {
        None => problems.push(Problem::new("BOGN-002", "the chain has no hops")),
        Some(last) if !last.stage.reaches_buyer() => problems.push(Problem::new(
            "BOGN-002",
            "the chain must end with the hop that reaches the buyer (`selling` or `shipping`)",
        )),
        Some(_) => {}
    }
    for (index, hop) in listing.hops.iter().enumerate() {
        if blank(&hop.who) {
            problems.push(Problem::new(
                "BOGN-002",
                format!(
                    "hop {} has a blank who; write `unknown` when the seller doesn't know",
                    index + 1
                ),
            ));
        }
    }
}

/// BOGN-003: a `documented` hop says what proof was seen, who checked it
/// and when; a `verified` hop says which curator checked it, when and how.
fn evidence_is_backed(listing: &Listing, problems: &mut Vec<Problem>) {
    for (index, hop) in listing.hops.iter().enumerate() {
        let n = index + 1;
        let mut need = |what: &str| {
            problems.push(Problem::new("BOGN-003", format!("hop {n} {what}")));
        };
        match hop.evidence {
            Evidence::Declared => {}
            Evidence::Documented => {
                if hop.proof.as_deref().is_none_or(blank) {
                    need("is `documented` but has no `proof` (what was seen)");
                }
                match &hop.checked {
                    None => need("is `documented` but has no `checked = { by, on }`"),
                    Some(check) if blank(&check.by) || !is_date(&check.on) => {
                        need("has a `checked` without a name or a YYYY-MM-DD date");
                    }
                    Some(_) => {}
                }
            }
            Evidence::Verified => match &hop.verified {
                None => need("is `verified` but has no `verified = { by, on, note }`"),
                Some(v) if blank(&v.by) || blank(&v.note) || !is_date(&v.on) => {
                    need("has a `verified` without a name, a YYYY-MM-DD date or a note");
                }
                Some(_) => {}
            },
        }
    }
}

/// BOGN-006: the buyer buys through a page the seller controls, linked
/// over https or as an email address.
fn buy_link(listing: &Listing, problems: &mut Vec<Problem>) {
    let url = listing.buy_url.trim();
    let target = url
        .strip_prefix("https://")
        .or_else(|| url.strip_prefix("mailto:"));
    if target.is_none_or(blank) {
        problems.push(Problem::new(
            "BOGN-006",
            format!(
                "buy_url \"{}\" must be an https:// link or a mailto: address the seller controls",
                listing.buy_url
            ),
        ));
    }
}

/// Every rule one listing must pass on its own. Rules about the files
/// around it (BOGN-007) are in [`crate::catalog`].
#[must_use]
pub fn check_listing(listing: &Listing) -> Vec<Problem> {
    let mut problems = Vec::new();
    for (field, value) in [
        ("id", &listing.id),
        ("seller", &listing.seller),
        ("title", &listing.title),
    ] {
        if blank(value) {
            problems.push(Problem::new("BOGN-001", format!("`{field}` is blank")));
        }
    }
    named_maker(listing, &mut problems);
    no_hidden_hops(listing, &mut problems);
    evidence_is_backed(listing, &mut problems);
    buy_link(listing, &mut problems);
    problems
}

/// BOGN-011: a seller file names the seller and records their consent to
/// publish the names and places shown.
#[must_use]
pub fn check_seller(seller: &Seller) -> Vec<Problem> {
    let mut problems = Vec::new();
    if blank(&seller.id) || blank(&seller.name) || blank(&seller.town) {
        problems.push(Problem::new(
            "BOGN-011",
            "a seller needs an id, a name and a town",
        ));
    }
    if !is_date(&seller.consent_on) {
        problems.push(Problem::new(
            "BOGN-011",
            "consent_on must be the YYYY-MM-DD date the seller agreed to publish their names and places",
        ));
    }
    problems
}

#[cfg(test)]
#[path = "rules_tests.rs"]
mod tests;
