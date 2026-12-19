//! What this page keeps in the fan's browser, said once for the in-app
//! privacy note. The user guide's Privacy section lists the same keys, and
//! `tests/stored_choices.rs` fails when the page writes a key either one
//! leaves out (user trust: a privacy list that misses an item costs trust).

/// The sentence the footer's privacy note ends with: every `localStorage`
/// and `sessionStorage` key the page writes, and what each is for.
pub const NOTE: &str = "Your browser keeps, on this device only and never sent: the team you starred (bear_down.star), Dark or Light if you picked one (ds-theme), In market or Out of market if you picked one (bear_down.watch_market), a random id for the page version (bear_down.ab_id), and for this visit only, a mark that you opened a ranking (bear_down.seen.\u{2026} in sessionStorage, not made under Do Not Track or Global Privacy Control).";
