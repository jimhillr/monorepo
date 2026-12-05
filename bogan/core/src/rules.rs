//! The rules every listing must meet before it can be published, one
//! function per requirement in `bogan/docs/requirements.md`.

use crate::schema::{Evidence, Hop, Listing, Stage};

/// One broken rule: the requirement it breaks and what is wrong.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Problem {
    /// The requirement, such as `BOGN-001`.
    pub rule: &'static str,
    /// What is wrong, for the curator.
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

/// Words that describe a kind of party rather than name one, so a `making`
/// hop's `who` can't start with them ("Factory in China").
const NOT_A_NAME: [&str; 8] = [
    "unknown",
    "factory",
    "a factory",
    "manufacturer",
    "a manufacturer",
    "supplier",
    "various",
    "n/a",
];

/// Every rule a single listing must meet. Empty when it can be published.
#[must_use]
pub fn check_listing(listing: &Listing) -> Vec<Problem> {
    let mut problems = named_maker(listing);
    problems.extend(no_hidden_hops(listing));
    problems.extend(evidence_records(listing));
    problems.extend(buy_link(listing));
    problems
}

/// BOGN-001: at least one `making` hop names a person or workshop.
#[must_use]
pub fn named_maker(listing: &Listing) -> Vec<Problem> {
    let makers: Vec<&Hop> = listing
        .hops
        .iter()
        .filter(|hop| hop.stage == Stage::Making)
        .collect();
    if makers.is_empty() {
        return vec![Problem::new("BOGN-001", "the chain has no `making` hop")];
    }
    makers
        .into_iter()
        .filter(|hop| !names_a_party(&hop.who, &hop.place))
        .map(|hop| {
            Problem::new(
                "BOGN-001",
                format!(
                    "the `making` hop's who (\"{}\") must name a person or workshop",
                    hop.who
                ),
            )
        })
        .collect()
}

/// `true` when `who` names someone: not blank, not `unknown`, not only the
/// place, and not a description such as "factory in China".
fn names_a_party(who: &str, place: &str) -> bool {
    let who = who.trim().to_lowercase();
    if who.is_empty() || who == place.trim().to_lowercase() {
        return false;
    }
    !NOT_A_NAME
        .iter()
        .any(|word| who == *word || who.starts_with(&format!("{word} ")))
}

/// BOGN-002: the chain ends with the hop that reaches the buyer, and every
/// hop says what, who and where (`unknown` when the seller doesn't know).
#[must_use]
pub fn no_hidden_hops(listing: &Listing) -> Vec<Problem> {
    let Some(last) = listing.hops.last() else {
        return vec![Problem::new("BOGN-002", "the chain has no hops")];
    };
    let mut problems = Vec::new();
    if !last.stage.reaches_buyer() {
        problems.push(Problem::new(
            "BOGN-002",
            "the chain must end with the `selling` or `shipping` hop that reaches the buyer",
        ));
    }
    for (index, hop) in listing.hops.iter().enumerate() {
        for (field, value) in [
            ("what", &hop.what),
            ("who", &hop.who),
            ("where", &hop.place),
        ] {
            if value.trim().is_empty() {
                problems.push(Problem::new(
                    "BOGN-002",
                    format!(
                        "hop {} has a blank `{field}`: write `unknown` instead",
                        index + 1
                    ),
                ));
            }
        }
    }
    problems
}

/// BOGN-003: each hop carries exactly the record its evidence level needs:
/// `proof` and `checked` for `documented`, `verified` for `verified`, and
/// neither for `declared`.
#[must_use]
pub fn evidence_records(listing: &Listing) -> Vec<Problem> {
    listing
        .hops
        .iter()
        .enumerate()
        .flat_map(|(index, hop)| hop_record(index + 1, hop))
        .collect()
}

fn hop_record(number: usize, hop: &Hop) -> Vec<Problem> {
    let level = hop.evidence.as_str();
    let has_proof = hop.proof.as_ref().is_some_and(|p| !p.trim().is_empty());
    let mut problems = Vec::new();
    let mut need = |ok: bool, what: &str| {
        if !ok {
            problems.push(Problem::new(
                "BOGN-003",
                format!("hop {number} is `{level}`, so it {what}"),
            ));
        }
    };
    match hop.evidence {
        Evidence::Declared => {
            need(
                hop.proof.is_none() && hop.checked.is_none() && hop.verified.is_none(),
                "takes no `proof`, `checked` or `verified` record",
            );
        }
        Evidence::Documented => {
            need(has_proof, "needs `proof`: what the curator saw");
            need(
                hop.checked
                    .as_ref()
                    .is_some_and(|c| !c.by.trim().is_empty() && is_date(&c.on)),
                "needs `checked = { by, on }` with a YYYY-MM-DD date",
            );
            need(hop.verified.is_none(), "takes no `verified` record");
        }
        Evidence::Verified => {
            need(
                hop.verified.as_ref().is_some_and(|v| {
                    !v.by.trim().is_empty() && is_date(&v.on) && !v.note.trim().is_empty()
                }),
                "needs `verified = { by, on, note }` with a YYYY-MM-DD date",
            );
        }
    }
    problems
}

/// `true` for a `YYYY-MM-DD` date with a month from 1 to 12 and a day from
/// 1 to 31.
#[must_use]
pub fn is_date(text: &str) -> bool {
    let parts: Vec<&str> = text.split('-').collect();
    let [year, month, day] = parts.as_slice() else {
        return false;
    };
    let number = |part: &str, len: usize| {
        (part.len() == len && part.bytes().all(|b| b.is_ascii_digit()))
            .then(|| part.parse::<u32>().ok())
            .flatten()
    };
    number(year, 4).is_some()
        && number(month, 2).is_some_and(|m| (1..=12).contains(&m))
        && number(day, 2).is_some_and(|d| (1..=31).contains(&d))
}

/// BOGN-006: a "Buy from the seller" link to a page the seller controls, or
/// their email address.
#[must_use]
pub fn buy_link(listing: &Listing) -> Vec<Problem> {
    let url = listing.buy_url.as_deref().unwrap_or("").trim();
    let ok = ["https://", "mailto:"]
        .iter()
        .any(|scheme| url.len() > scheme.len() && url.starts_with(scheme));
    if ok {
        Vec::new()
    } else {
        vec![Problem::new(
            "BOGN-006",
            "`buy_url` must be an https:// link or a mailto: address the seller controls",
        )]
    }
}
