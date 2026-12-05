//! The rules every listing and seller file must meet before it is
//! published. Each problem names the requirement it breaks.

use std::fmt;

use crate::schema::{Evidence, Hop, Listing, Seller, Stage, is_unknown};

/// One way a listing or seller breaks a rule.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Problem {
    /// BOGN-001: no `making` hop at all.
    NoMakingHop,
    /// BOGN-001: a `making` hop that names no person or workshop.
    UnnamedMaker { hop: usize, who: String },
    /// BOGN-002: an empty chain.
    EmptyChain,
    /// BOGN-002: the last hop doesn't reach the buyer.
    ChainStopsEarly { last: Stage },
    /// BOGN-002: a blank `what`, `who` or `where`; an unknown one is written
    /// as `unknown`, never left out.
    BlankField { hop: usize, field: &'static str },
    /// BOGN-003: a hop's records don't match its evidence level.
    Evidence {
        hop: usize,
        level: Evidence,
        needs: &'static str,
    },
    /// BOGN-003, BOGN-011: a date that isn't `YYYY-MM-DD`.
    BadDate { field: String, value: String },
    /// BOGN-006: no link to a page the seller controls.
    NoBuyLink { buy_url: String },
    /// An id that isn't kebab-case, or a sample without the `example-`
    /// prefix (or the other way round).
    BadId { id: String, example: bool },
    /// A blank title, name or place.
    Blank { field: &'static str },
    /// A currency that isn't a three-letter ISO 4217 code.
    BadCurrency { currency: String },
    /// BOGN-011: a real seller with no recorded consent.
    NoConsent,
}

impl fmt::Display for Problem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoMakingHop => f.write_str("BOGN-001: the chain has no `making` hop"),
            Self::UnnamedMaker { hop, who } => write!(
                f,
                "BOGN-001: hop {hop} is the making hop but `who = {who:?}` names no person or workshop"
            ),
            Self::EmptyChain => f.write_str("BOGN-002: the listing has no hops"),
            Self::ChainStopsEarly { last } => write!(
                f,
                "BOGN-002: the chain ends at a `{last}` hop; it must end with the hop that reaches the buyer (`selling` or `shipping`)"
            ),
            Self::BlankField { hop, field } => write!(
                f,
                "BOGN-002: hop {hop} has a blank `{field}`; write `unknown` instead of leaving it out"
            ),
            Self::Evidence { hop, level, needs } => {
                write!(f, "BOGN-003: hop {hop} is `{level}`, so it {needs}")
            }
            Self::BadDate { field, value } => {
                write!(f, "`{field} = {value:?}` is not a YYYY-MM-DD date")
            }
            Self::NoBuyLink { buy_url } => write!(
                f,
                "BOGN-006: `buy_url = {buy_url:?}` must be an https:// page or a mailto: address the seller controls"
            ),
            Self::BadId { id, example } if *example => write!(
                f,
                "id {id:?}: a sample's id is kebab-case and starts with `example-`"
            ),
            Self::BadId { id, .. } => write!(
                f,
                "id {id:?}: an id is kebab-case, and only samples start with `example-` (set `example = true`)"
            ),
            Self::Blank { field } => write!(f, "`{field}` is blank"),
            Self::BadCurrency { currency } => {
                write!(f, "currency {currency:?} is not a three-letter ISO 4217 code")
            }
            Self::NoConsent => f.write_str(
                "BOGN-011: a real seller needs `consent = { on = \"YYYY-MM-DD\" }` before their names and places are published",
            ),
        }
    }
}

/// Words that describe a kind of business or a place rather than name a
/// maker, such as "factory in China" (BOGN-001).
const GENERIC_MAKERS: [&str; 8] = [
    "factory",
    "manufacturer",
    "supplier",
    "vendor",
    "wholesaler",
    "workshop",
    "maker",
    "oem",
];

/// Checks one listing against the chain rules. An empty list means it may
/// be published.
pub fn check_listing(listing: &Listing) -> Vec<Problem> {
    let mut problems = Vec::new();
    check_id(&listing.id, listing.example, &mut problems);
    if listing.title.trim().is_empty() {
        problems.push(Problem::Blank { field: "title" });
    }
    let currency = &listing.price.currency;
    if currency.len() != 3 || !currency.bytes().all(|b| b.is_ascii_uppercase()) {
        problems.push(Problem::BadCurrency {
            currency: currency.clone(),
        });
    }
    if !is_buy_link(&listing.buy_url) {
        problems.push(Problem::NoBuyLink {
            buy_url: listing.buy_url.clone(),
        });
    }
    check_chain(&listing.hops, &mut problems);
    for (index, hop) in listing.hops.iter().enumerate() {
        check_hop(index + 1, hop, &mut problems);
    }
    problems
}

/// Checks one seller file.
pub fn check_seller(seller: &Seller) -> Vec<Problem> {
    let mut problems = Vec::new();
    check_id(&seller.id, seller.example, &mut problems);
    for (field, value) in [("name", &seller.name), ("where", &seller.place)] {
        if value.trim().is_empty() {
            problems.push(Problem::Blank { field });
        }
    }
    match &seller.consent {
        Some(consent) => check_date("consent.on", &consent.on, &mut problems),
        None if !seller.example => problems.push(Problem::NoConsent),
        None => {}
    }
    problems
}

/// BOGN-001 and BOGN-002: a named maker, and no hidden hops at the end.
fn check_chain(hops: &[Hop], problems: &mut Vec<Problem>) {
    let Some(last) = hops.last() else {
        problems.push(Problem::EmptyChain);
        problems.push(Problem::NoMakingHop);
        return;
    };
    if !last.stage.reaches_buyer() {
        problems.push(Problem::ChainStopsEarly { last: last.stage });
    }
    let mut makers = hops
        .iter()
        .enumerate()
        .filter(|(_, hop)| hop.stage == Stage::Making)
        .peekable();
    if makers.peek().is_none() {
        problems.push(Problem::NoMakingHop);
    }
    for (index, hop) in makers {
        if !names_a_maker(&hop.who) || hop.who.trim().eq_ignore_ascii_case(hop.place.trim()) {
            problems.push(Problem::UnnamedMaker {
                hop: index + 1,
                who: hop.who.clone(),
            });
        }
    }
}

/// Whether `who` names a person or workshop, not a blank, `unknown` or a
/// generic business with at most a place after it ("factory in China",
/// "a supplier"). "Factory Lane Pottery" names one.
fn names_a_maker(who: &str) -> bool {
    let who = who.trim().to_ascii_lowercase();
    if who.is_empty() || is_unknown(&who) {
        return false;
    }
    let mut words = who
        .split_whitespace()
        .skip_while(|word| matches!(*word, "a" | "an" | "the" | "some"));
    let first = words.next().unwrap_or_default();
    let generic = GENERIC_MAKERS.iter().any(|word| {
        first.trim_end_matches('s') == *word
            || first.trim_end_matches("ies") == word.trim_end_matches('y')
    });
    let then_a_place = matches!(
        words.next(),
        None | Some("in" | "from" | "at" | "near" | "overseas")
    );
    !(generic && then_a_place)
}

/// BOGN-002 and BOGN-003 for one hop.
fn check_hop(index: usize, hop: &Hop, problems: &mut Vec<Problem>) {
    for (field, value) in [
        ("what", &hop.what),
        ("who", &hop.who),
        ("where", &hop.place),
    ] {
        if value.trim().is_empty() {
            problems.push(Problem::BlankField { hop: index, field });
        }
    }
    let has_proof = hop
        .proof
        .as_deref()
        .is_some_and(|proof| !proof.trim().is_empty());
    let needs = match hop.evidence {
        Evidence::Declared if has_proof || hop.checked.is_some() || hop.verified.is_some() => {
            Some("has no `proof`, `checked` or `verified`: only a curator raises its level")
        }
        Evidence::Documented if !has_proof || hop.checked.is_none() || hop.verified.is_some() => {
            Some("needs `proof` (what was seen) and `checked = { by, on }`, and no `verified`")
        }
        Evidence::Verified if hop.verified.is_none() => Some("needs `verified = { by, on, note }`"),
        _ => None,
    };
    if let Some(needs) = needs {
        problems.push(Problem::Evidence {
            hop: index,
            level: hop.evidence,
            needs,
        });
    }
    if let Some(check) = &hop.checked {
        check_curator(index, "checked", &check.by, &check.on, problems);
    }
    if let Some(verification) = &hop.verified {
        check_curator(
            index,
            "verified",
            &verification.by,
            &verification.on,
            problems,
        );
        if verification.note.trim().is_empty() {
            problems.push(Problem::Evidence {
                hop: index,
                level: Evidence::Verified,
                needs: "needs a `note` saying how it was checked",
            });
        }
    }
}

fn check_curator(index: usize, record: &str, by: &str, on: &str, problems: &mut Vec<Problem>) {
    if by.trim().is_empty() {
        problems.push(Problem::BlankField {
            hop: index,
            field: "by",
        });
    }
    check_date(&format!("hop {index} {record}.on"), on, problems);
}

fn check_date(field: &str, value: &str, problems: &mut Vec<Problem>) {
    if !is_date(value) {
        problems.push(Problem::BadDate {
            field: field.to_owned(),
            value: value.to_owned(),
        });
    }
}

/// Whether `value` is a plausible `YYYY-MM-DD` date.
fn is_date(value: &str) -> bool {
    let parts: Vec<&str> = value.split('-').collect();
    let [year, month, day] = parts.as_slice() else {
        return false;
    };
    let number = |text: &str, len: usize| {
        (text.len() == len && text.bytes().all(|b| b.is_ascii_digit()))
            .then(|| text.parse::<u32>().ok())
            .flatten()
    };
    matches!(
        (number(year, 4), number(month, 2), number(day, 2)),
        (Some(2000..), Some(1..=12), Some(1..=31))
    )
}

/// BOGN-006: a page or address the seller controls, never a cart of ours.
fn is_buy_link(url: &str) -> bool {
    let rest = url
        .strip_prefix("https://")
        .or_else(|| url.strip_prefix("mailto:"));
    rest.is_some_and(|rest| !rest.is_empty() && !rest.contains(char::is_whitespace))
}

fn check_id(id: &str, example: bool, problems: &mut Vec<Problem>) {
    let kebab = !id.is_empty()
        && !id.starts_with('-')
        && !id.ends_with('-')
        && !id.contains("--")
        && id
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-');
    if !kebab || id.starts_with("example-") != example {
        problems.push(Problem::BadId {
            id: id.to_owned(),
            example,
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::schema::{Check, Consent, Verification};
    use crate::testing::{hop, listing, seller};

    #[test]
    fn the_sample_listing_passes() {
        assert_eq!(check_listing(&listing()), vec![]);
    }

    #[test]
    fn bogn_001_listing_without_maker_is_rejected() {
        let mut no_maker = listing();
        no_maker.hops.retain(|hop| hop.stage != Stage::Making);
        assert_eq!(check_listing(&no_maker), vec![Problem::NoMakingHop]);
    }

    #[test]
    fn bogn_001_unknown_blank_or_generic_maker_is_rejected() {
        for who in [
            "unknown",
            "Unknown",
            "",
            "factory in China",
            "A supplier",
            "Factories",
            "OEM",
        ] {
            let mut generic = listing();
            generic.hops[1].who = who.to_owned();
            assert!(
                check_listing(&generic).contains(&Problem::UnnamedMaker {
                    hop: 2,
                    who: who.to_owned()
                }),
                "{who:?} was accepted as a maker"
            );
        }
    }

    #[test]
    fn bogn_001_a_place_is_not_a_maker() {
        let mut place = listing();
        place.hops[1].who = place.hops[1].place.clone();
        assert_eq!(
            check_listing(&place),
            vec![Problem::UnnamedMaker {
                hop: 2,
                who: place.hops[1].place.clone()
            }]
        );
    }

    #[test]
    fn bogn_001_named_workshops_are_makers() {
        for who in [
            "Hartley Factory Co-op",
            "Ridge Woodshop (Sam Ridge)",
            "Sam Ridge",
            "Factory Lane Pottery",
            "Hollow Creek Sawmill",
        ] {
            assert!(names_a_maker(who), "{who:?}");
        }
    }

    #[test]
    fn bogn_002_chain_must_reach_buyer() {
        let mut early = listing();
        early.hops.pop();
        assert_eq!(
            check_listing(&early),
            vec![Problem::ChainStopsEarly {
                last: Stage::Making
            }]
        );
    }

    #[test]
    fn bogn_002_empty_chain_is_rejected() {
        let mut empty = listing();
        empty.hops.clear();
        assert_eq!(
            check_listing(&empty),
            vec![Problem::EmptyChain, Problem::NoMakingHop]
        );
    }

    #[test]
    fn bogn_002_unknown_is_written_not_left_blank() {
        let mut blank = listing();
        blank.hops[0].place = " ".to_owned();
        assert_eq!(
            check_listing(&blank),
            vec![Problem::BlankField {
                hop: 1,
                field: "where"
            }]
        );
        blank.hops[0].place = "unknown".to_owned();
        assert_eq!(check_listing(&blank), vec![]);
    }

    #[test]
    fn bogn_003_hop_evidence_is_validated() {
        let mut chain = listing();
        // A seller can't raise a level by writing it.
        chain.hops[0] = hop(
            Stage::Material,
            Evidence::Documented,
            "Hollow Creek Sawmill",
        );
        chain.hops[1] = hop(Stage::Making, Evidence::Verified, "Ridge Woodshop");
        chain.hops[2].proof = Some("A receipt".to_owned());
        let problems = check_listing(&chain);
        assert_eq!(problems.len(), 3, "{problems:?}");
        assert!(
            problems
                .iter()
                .all(|problem| matches!(problem, Problem::Evidence { .. }))
        );
    }

    #[test]
    fn bogn_003_records_need_a_curator_and_a_date() {
        let mut chain = listing();
        chain.hops[0].checked = Some(Check {
            by: String::new(),
            on: "2026-13-02".to_owned(),
        });
        chain.hops[1].verified = Some(Verification {
            by: "jim".to_owned(),
            on: "2026-12-03".to_owned(),
            note: String::new(),
        });
        let problems = check_listing(&chain);
        assert_eq!(problems.len(), 3, "{problems:?}");
        assert!(problems.contains(&Problem::BlankField {
            hop: 1,
            field: "by"
        }));
        assert!(problems.contains(&Problem::BadDate {
            field: "hop 1 checked.on".to_owned(),
            value: "2026-13-02".to_owned()
        }));
    }

    #[test]
    fn bogn_006_listing_without_buy_link_is_rejected() {
        for url in [
            "",
            "http://ridgewoodshop.example",
            "https://",
            "/cart",
            "mailto:sam @x",
        ] {
            let mut no_link = listing();
            no_link.buy_url = url.to_owned();
            assert_eq!(
                check_listing(&no_link),
                vec![Problem::NoBuyLink {
                    buy_url: url.to_owned()
                }],
                "{url:?}"
            );
        }
        let mut email = listing();
        email.buy_url = "mailto:sam@ridgewoodshop.example".to_owned();
        assert_eq!(check_listing(&email), vec![]);
    }

    #[test]
    fn ids_are_kebab_case_and_samples_say_so() {
        for (id, example) in [
            ("Oak_Board", false),
            ("example-oak", false),
            ("oak", true),
            ("oak--board", false),
        ] {
            let mut bad = listing();
            bad.id = id.to_owned();
            bad.example = example;
            assert_eq!(
                check_listing(&bad),
                vec![Problem::BadId {
                    id: id.to_owned(),
                    example
                }]
            );
        }
    }

    #[test]
    fn currency_is_an_iso_code() {
        let mut odd = listing();
        odd.price.currency = "usd".to_owned();
        assert_eq!(
            check_listing(&odd),
            vec![Problem::BadCurrency {
                currency: "usd".to_owned()
            }]
        );
    }

    #[test]
    fn bogn_011_real_sellers_need_consent() {
        let mut real = seller();
        real.id = "ridge-woodshop".to_owned();
        real.example = false;
        assert_eq!(check_seller(&real), vec![Problem::NoConsent]);
        real.consent = Some(Consent {
            on: "2026-12-01".to_owned(),
        });
        assert_eq!(check_seller(&real), vec![]);
        assert_eq!(check_seller(&seller()), vec![]);
    }

    #[test]
    fn dates_are_checked() {
        assert!(is_date("2026-02-28"));
        for bad in [
            "2026-2-28",
            "26-02-28",
            "2026-00-10",
            "2026-01-32",
            "yesterday",
            "2026-01-01-01",
        ] {
            assert!(!is_date(bad), "{bad:?}");
        }
    }

    #[test]
    fn every_problem_names_what_to_fix() {
        let problems = [
            Problem::NoMakingHop,
            Problem::ChainStopsEarly {
                last: Stage::Packing,
            },
            Problem::NoConsent,
        ];
        for problem in problems {
            assert!(problem.to_string().contains("BOGN-0"), "{problem}");
        }
    }
}
