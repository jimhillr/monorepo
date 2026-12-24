//! The review (`psy_ents` decision 0002 point 3): the checklist an agent
//! goes through for every picture the code checks let past, the file it
//! writes its verdicts in, and what the verdicts mean for the next batch.
//! Everything here works on values; `commands/art/check.rs` reads and
//! writes the files.

use std::fmt::Write as _;

use anyhow::{Result, bail};
use serde::{Deserialize, Serialize};

use crate::batch::{described, title_name};
use crate::check::Finding;
use crate::record::{ItemRecord, RunRecord, Verdict};
use crate::scaffold::book::Book;
use crate::scaffold::page::Page;
use crate::seat::Flow;

/// The verdict file, `review.toml`: one entry per picture that isn't
/// settled. The agent sets `verdict` and `note`; `psy-ents art check` run
/// again takes them into the run record.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReviewFile {
    #[serde(default, rename = "item")]
    pub items: Vec<Entry>,
}

/// One picture's verdict.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Entry {
    pub id: String,
    pub r#try: u32,
    /// The picture the verdict is about; none for a try still waiting.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sha256: Option<String>,
    pub verdict: Verdict,
    #[serde(default)]
    pub note: String,
}

/// Where an item stands after its tries so far.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Standing {
    /// This try passed.
    Passed(u32),
    /// This try is good but wants a clean pass.
    NeedsClean(u32),
    /// A picture passed the code checks and no one has looked at it yet.
    Review,
    /// It is with Jim; no picture yet.
    Waiting,
    /// Every try failed: into the next batch.
    Again,
    /// It failed in as many batches as allowed: Jim decides.
    ForJim,
}

impl Standing {
    /// The word for it on the contact sheet and review page.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Passed(_) => "passed",
            Self::NeedsClean(_) => "needs a clean pass",
            Self::Review => "to review",
            Self::Waiting => "waiting",
            Self::Again => "again",
            Self::ForJim => "for Jim",
        }
    }
}

/// Where an item stands. `batches` is how many batches it has been in and
/// `most` how many it may be in: batches are counted, not pictures, since
/// Flow gives several pictures for one upload and an upload is what costs
/// Jim time.
#[must_use]
pub fn standing(item: &ItemRecord, batches: u32, most: u32) -> Standing {
    let last = |v: Verdict| item.tries.iter().rev().find(|t| t.verdict == v);
    if let Some(t) = last(Verdict::Pass) {
        Standing::Passed(t.number)
    } else if let Some(t) = last(Verdict::NeedsClean) {
        Standing::NeedsClean(t.number)
    } else if last(Verdict::Unchecked).is_some() {
        Standing::Review
    } else if last(Verdict::Waiting).is_some() {
        Standing::Waiting
    } else if batches < most {
        Standing::Again
    } else {
        Standing::ForJim
    }
}

/// Take the verdicts into the run record. Returns how many changed.
///
/// # Errors
///
/// When a verdict is about a try or picture the run doesn't have, a fail or
/// clean pass doesn't say what is wrong, a clean pass is asked for outside
/// the whole flow, or a refusal is noted for a picture that came back.
pub fn apply(review: &ReviewFile, flow: Flow, run: &mut RunRecord) -> Result<usize> {
    let mut changed = 0;
    for entry in &review.items {
        let Entry { id, r#try: n, .. } = entry;
        if matches!(entry.verdict, Verdict::Waiting | Verdict::Unchecked) {
            continue;
        }
        let Some(t) = run
            .item(flow, id)
            .and_then(|i| i.tries.iter().find(|t| t.number == *n))
        else {
            bail!("review.toml: the run has no try {n} of {flow}/{id}");
        };
        let note = one_line(&entry.note);
        if t.verdict == entry.verdict && t.note.clone().unwrap_or_default() == note {
            continue;
        }
        if t.result_sha256 != entry.sha256 {
            bail!("review.toml: {id} try {n} is another picture now; review it again");
        }
        match entry.verdict {
            Verdict::Fail | Verdict::NeedsClean if note.is_empty() => {
                bail!("review.toml: {id} try {n} needs a note saying what to fix")
            }
            Verdict::NeedsClean if flow != Flow::Whole => bail!(
                "review.toml: {id} try {n}: only the whole flow can ask for a clean pass; use pass or fail"
            ),
            Verdict::Refused if t.result_sha256.is_some() => {
                bail!("review.toml: {id} try {n} came back, so it was not refused")
            }
            Verdict::Pass | Verdict::Fail | Verdict::NeedsClean if t.result_sha256.is_none() => {
                bail!("review.toml: {id} try {n} has no picture yet")
            }
            _ => {}
        }
        run.judge(flow, id, *n, entry.verdict, &note)?;
        changed += 1;
    }
    Ok(changed)
}

fn one_line(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The next try's prompt: the first one's words, plus what the reviews and
/// checks found wrong with the tries since the last batch. A refusal adds
/// nothing: the same words go again, never reworded to get past a filter
/// (decision 0002, Downsides).
#[must_use]
pub fn again(first: &str, notes: &[String]) -> String {
    fixes(notes).map_or_else(
        || first.to_owned(),
        |fix| one_line(&format!("{first} {fix}")),
    )
}

/// What went wrong with the last tries, in one sentence for the next one.
#[must_use]
pub fn fixes(notes: &[String]) -> Option<String> {
    let mut wrong: Vec<&str> = Vec::new();
    for note in notes {
        for part in note.split("; ") {
            let part = part.trim().trim_end_matches('.');
            if !part.is_empty() && !wrong.contains(&part) {
                wrong.push(part);
            }
        }
    }
    (!wrong.is_empty()).then(|| {
        one_line(&format!(
            "Fix what went wrong last time: {}.",
            wrong.join("; ")
        ))
    })
}

/// What to look for in one item's picture, from the manuscript and the
/// cast notes.
#[must_use]
pub fn checklist(flow: Flow, id: &str, figures: &[String], book: Option<&Book>) -> Vec<String> {
    let cast = book.map_or_else(Vec::new, |b| {
        let mut all = described(&b.cast);
        all.extend(described(&b.humans));
        all
    });
    let noted = |slug: &str| {
        cast.iter().find(|(s, _, _)| s == slug).map_or_else(
            || title_name(slug),
            |(_, name, note)| {
                if note.is_empty() {
                    name.clone()
                } else {
                    format!("{name} ({note})")
                }
            },
        )
    };
    let mut out = Vec::new();
    if let Some(slug) = id.strip_prefix("cast-") {
        out.push(format!(
            "One character only, {}: front, side and three poses, on plain white.",
            noted(slug)
        ));
        out.push("Every view is plainly the same character.".to_owned());
    } else {
        let people = matches!(flow, Flow::Whole | Flow::Figures | Flow::Clean);
        if people && !figures.is_empty() {
            let who: Vec<String> = figures.iter().map(|f| noted(f)).collect();
            out.push(format!(
                "Exactly these are here, once each: {}.",
                who.join(", ")
            ));
            out.push("Each one matches their cast sheet: shape, colors, clothes, and glasses, helmet or harness if they wear one.".to_owned());
        } else {
            out.push("No characters or people are in it.".to_owned());
        }
        let page = id.parse::<Page>().ok();
        if let Some(page @ (Page::Front | Page::Back)) = page {
            out.push(format!(
                "It works as {}: the middle square is what is printed, and nothing that matters sits outside it or where the words go.",
                page.title()
            ));
        }
        let spread = match page {
            Some(Page::Spread(n)) => book.and_then(|b| b.spread(n).ok()),
            _ => None,
        };
        if let Some(s) = spread.filter(|s| !s.pic.is_empty()) {
            out.push(format!(
                "It shows what the manuscript asks for (stars, mirrors, hidden things and words go on later): {}",
                s.pic
            ));
        }
        out.push("Ropes, strings and tools go where the upload has them; none was made up.".into());
        if flow == Flow::Diagram {
            out.push("The science is right, and every arrow and line is where it was.".into());
        } else {
            out.push("No arrows or guide marks, but for what is inside a science inset, which is all there (the other arrows go on later).".into());
        }
    }
    if matches!(flow, Flow::Cast | Flow::Whole | Flow::Figures | Flow::Clean) {
        out.push(
            "Everyone has the right number of arms, legs, hands and fingers, and two eyes.".into(),
        );
    }
    if flow == Flow::Clean {
        out.push("The seams and harsh lines are gone, and nothing else changed.".into());
    }
    out.push("No painted letters, words or labels.".into());
    out.push("Nothing is scary.".into());
    out
}

/// One picture on the review page.
#[derive(Clone, Debug)]
pub struct Sight {
    pub id: String,
    pub number: u32,
    /// The picture's path, from the check folder.
    pub picture: String,
    pub findings: Vec<Finding>,
    pub note: Option<String>,
    pub checklist: Vec<String>,
}

/// The review page, `review.md`.
#[must_use]
pub fn page(title: &str, flow: Flow, sights: &[Sight], standings: &[(String, Standing)]) -> String {
    let mut p = format!(
        "# {title}: {flow} review\n\nLook at each picture below beside its upload, go through its list, then set its `verdict` and `note` in `review.toml` and run the same `psy-ents art check` again:\n\n- `pass`: every line holds.\n- `fail`: something is wrong; the note says what, in words the next prompt can use.\n"
    );
    if flow == Flow::Whole {
        p.push_str("- `needs-clean`: right, but with harsh lines or small mistakes a clean pass can fix; the note says which.\n");
    }
    p.push_str("- `refused`: for a try with no picture, when the app refused it; the note says what it answered.\n\nA code check that is plainly wrong can be overturned with `pass`.\n\n| Item | Stands |\n| --- | --- |\n");
    for (id, standing) in standings {
        let _ = writeln!(p, "| {id} | {} |", standing.name());
    }
    for s in sights {
        let _ = writeln!(
            p,
            "\n## {} try {}\n\n![{} try {}](<{}>)\n",
            s.id, s.number, s.id, s.number, s.picture
        );
        if let Some(note) = &s.note {
            let _ = writeln!(p, "Failed: {note}\n");
        }
        if !s.findings.is_empty() {
            let measured: Vec<&str> = s.findings.iter().map(|f| f.measured.as_str()).collect();
            let _ = writeln!(p, "Measured: {}\n", measured.join("; "));
        }
        for line in &s.checklist {
            let _ = writeln!(p, "- [ ] {line}");
        }
    }
    p
}

#[cfg(test)]
#[path = "review_tests.rs"]
mod tests;
