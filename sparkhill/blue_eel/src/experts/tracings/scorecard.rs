//! The scorecard on the Tracings page: how often each of Blue Eel's two
//! tracing checks agrees with the experts' labels, a letter at a time, and
//! which letters have enough tracings to tell. The Worker scores the
//! uploads and answers counts only. [`ScorecardView`] only renders what it
//! is given, so the SSR tests check it natively.

pub mod wire;

use dioxus::prelude::*;

use super::super::start::wire::EACH;
use super::letters_words;
use crate::experts::learners::client;
use wire::{Agreement, PATH, Row, Scorecard};

/// The letters there are, small and capital.
const LETTERS: usize = 52;

impl Row {
    fn total(&self) -> u32 {
        self.right + self.wrong
    }

    /// Whether these tracings say how the checks do on the letter: [`EACH`]
    /// of them, some right and some wrong, as only a wrong one can show a
    /// wrong pass and only a right one a wrong miss.
    fn enough(&self) -> bool {
        self.total() >= EACH && self.right > 0 && self.wrong > 0
    }

    /// Whether it is a letter rather than a word.
    fn letter(&self) -> bool {
        self.expression.chars().count() == 1
    }

    /// What the letter still needs, for the last column.
    fn needs(&self) -> String {
        match EACH.saturating_sub(self.total()) {
            _ if self.enough() => "Enough".to_owned(),
            0 if self.wrong == 0 => "Needs some drawn wrong".to_owned(),
            0 => "Needs some drawn right".to_owned(),
            more => format!("Needs {more} more"),
        }
    }
}

impl Agreement {
    fn plus(self, other: Agreement) -> Agreement {
        Agreement {
            agreed: self.agreed + other.agreed,
            wrong_passes: self.wrong_passes + other.wrong_passes,
            wrong_misses: self.wrong_misses + other.wrong_misses,
        }
    }
}

/// One lettering version's rows, as one table.
#[derive(Debug, Clone, PartialEq)]
struct Version {
    /// `v2 (ideal)`, with `aligned` when they were.
    name: String,
    rows: Vec<Row>,
}

/// The rows by lettering version, the newest version first.
fn versions(rows: Vec<Row>) -> Vec<Version> {
    let mut out: Vec<Version> = Vec::new();
    for row in rows {
        let name = letters_words(&row.version, row.aligned);
        match out.last_mut() {
            Some(version) if version.name == name => version.rows.push(row),
            _ => out.push(Version {
                name,
                rows: vec![row],
            }),
        }
    }
    out.reverse();
    out
}

/// The line on how many of a version's letters have enough.
fn enough_words(rows: &[Row]) -> String {
    let done: Vec<&str> = rows
        .iter()
        .filter(|r| r.letter() && r.enough())
        .map(|r| r.expression.as_str())
        .collect();
    let have = if done.len() == 1 { "has" } else { "have" };
    let which = if done.is_empty() {
        String::new()
    } else {
        format!(": {}", done.join(" "))
    };
    format!(
        "{} of {LETTERS} letters {have} enough tracings{which}.",
        done.len()
    )
}

/// Reads the scorecard, and again while a read leaves fewer tracings to
/// score than the one before.
async fn read(token: &str) -> Result<Scorecard, String> {
    let url = crate::experts::api_url(PATH);
    let mut scorecard = client::call::<Scorecard>(&url, token, None).await?;
    while scorecard.waiting > 0 {
        let next = client::call::<Scorecard>(&url, token, None).await?;
        if next.waiting >= scorecard.waiting {
            return Ok(next);
        }
        scorecard = next;
    }
    Ok(scorecard)
}

/// The scorecard for the expert with `token`, read again after each upload:
/// `uploads` counts them.
#[component]
pub fn ScorecardSection(token: String, uploads: ReadSignal<u32>) -> Element {
    let scorecard = use_resource(move || {
        let token = token.clone();
        uploads();
        async move { read(&token).await }
    });
    rsx! {
        ScorecardView { scorecard: scorecard.read().clone() }
    }
}

/// `scorecard`, or `None` while it loads.
#[component]
pub fn ScorecardView(scorecard: Option<Result<Scorecard, String>>) -> Element {
    rsx! {
        section { class: "tracings-scorecard", "aria-labelledby": "scorecard-title",
            h2 { id: "scorecard-title", "How often each check agrees with you" }
            p {
                "Blue Eel has two tracing checks. "
                strong { "Points" }
                " is the one learners have today. "
                strong { "Curves" }
                " is new, and also judges stroke order and direction. Here is how each one did on every uploaded tracing, yours and the other experts'."
            }
            ul {
                li {
                    "A "
                    strong { "wrong pass" }
                    " is a tracing an expert labeled wrong that the check passed."
                }
                li {
                    "A "
                    strong { "wrong miss" }
                    " is one an expert labeled right that the check didn't pass."
                }
                li { "A letter has enough at {EACH} tracings, some labeled right and some wrong." }
            }
            match scorecard {
                None => rsx! { p { class: "feedback-quiet", role: "status", "Scoring the tracings…" } },
                Some(Err(error)) => rsx! { p { class: "feedback-notice feedback-failed", role: "alert", "{error}" } },
                Some(Ok(scorecard)) if scorecard.rows.is_empty() => rsx! {
                    p { class: "feedback-quiet", "Nothing to score yet. Upload some tracings to see how the checks do." }
                },
                Some(Ok(scorecard)) => rsx! {
                    if scorecard.waiting > 0 {
                        p { class: "feedback-quiet", role: "status", "{waiting_words(scorecard.waiting)}" }
                    }
                    for version in versions(scorecard.rows) {
                        VersionTable { key: "{version.name}", version }
                    }
                },
            }
        }
    }
}

fn waiting_words(waiting: u32) -> String {
    match waiting {
        1 => "1 more tracing is waiting to be scored. Reload the page in a minute.".to_owned(),
        n => {
            format!("{n} more tracings are waiting to be scored. Reload the page in a minute.")
        }
    }
}

/// The second heading row: each check's three counts.
const SUBHEADS: [(&str, &str); 6] = [
    ("points", "Agrees"),
    ("points", "Wrong passes"),
    ("points", "Wrong misses"),
    ("curves", "Agrees"),
    ("curves", "Wrong passes"),
    ("curves", "Wrong misses"),
];

/// One lettering version: which letters have enough, and its table.
#[component]
fn VersionTable(version: Version) -> Element {
    let Version { name, rows } = version;
    let tracings: u32 = rows.iter().map(Row::total).sum();
    let points = rows
        .iter()
        .fold(Agreement::default(), |sum, r| sum.plus(r.points));
    let curves = rows
        .iter()
        .fold(Agreement::default(), |sum, r| sum.plus(r.curves));
    rsx! {
        h3 { "Traced over {name}" }
        p { "{enough_words(&rows)}" }
        // Focusable, so a keyboard can scroll it sideways on a small screen.
        div {
            class: "tracings-scroll",
            role: "region",
            "aria-label": "Scorecard for {name}",
            tabindex: "0",
            table { class: "tracings-table scorecard-table",
                thead {
                    tr {
                        th { scope: "col", rowspan: "2", "Traced" }
                        th { scope: "col", rowspan: "2", "Tracings" }
                        th { scope: "colgroup", colspan: "3", "Points" }
                        th { scope: "colgroup", colspan: "3", "Curves" }
                        th { scope: "col", rowspan: "2", "Enough?" }
                    }
                    tr {
                        for (check, words) in SUBHEADS {
                            th { key: "{check}-{words}", scope: "col", "{words}" }
                        }
                    }
                }
                tbody {
                    tr { class: "scorecard-all",
                        th { scope: "row", "All" }
                        td { "{tracings}" }
                        AgreementCells { agreement: points }
                        AgreementCells { agreement: curves }
                        td {}
                    }
                    for row in rows {
                        tr { key: "{row.expression}",
                            th { scope: "row", "{row.expression}" }
                            td { "{row.total()} ({row.right} right, {row.wrong} wrong)" }
                            AgreementCells { agreement: row.points }
                            AgreementCells { agreement: row.curves }
                            td {
                                if row.letter() { "{row.needs()}" }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn AgreementCells(agreement: Agreement) -> Element {
    rsx! {
        td { "{agreement.agreed}" }
        td { "{agreement.wrong_passes}" }
        td { "{agreement.wrong_misses}" }
    }
}

#[cfg(test)]
mod tests;
