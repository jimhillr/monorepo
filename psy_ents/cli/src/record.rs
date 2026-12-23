//! The run record (`psy_ents` decision 0002 point 7): one small TOML file per
//! run, `runs/<date>-<book>/run.toml`, with every item's flow, prompt, input
//! and result hashes, tries and verdicts, so any picture can be traced back
//! to how it was made. It is committed; the pictures are not (approved ones
//! go to Git LFS).

use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::seat::{Flow, Item, Reply};

/// The record's file name inside its run folder.
pub const FILE: &str = "run.toml";

/// What became of one try.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Verdict {
    /// Handed to a person; no picture yet.
    Waiting,
    /// A picture came back and no check has looked at it yet.
    Unchecked,
    /// The checks and the review passed it.
    Pass,
    /// The review liked it but wants the clean flow to fix what the note
    /// says (the Whole recipe; Pieces are always cleaned).
    NeedsClean,
    /// A check or the review failed it; the note says why.
    Fail,
    /// The model refused the prompt; counts as a failed try.
    Refused,
}

/// A file the seat was given, by its path and its SHA-256.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Input {
    pub path: String,
    pub sha256: String,
}

/// One go at an item.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Try {
    /// Counts from 1.
    pub number: u32,
    pub seat: String,
    pub verdict: Verdict,
    /// SHA-256 of the picture that came back, once one has.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub result_sha256: Option<String>,
    /// What was wrong or is left to clean, for a failed, refused or
    /// needs-clean try.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    /// For a clean try: the share of pixels it changed away from the
    /// seams, which it was asked to leave alone (decision 0002 point 3).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub changed_outside_seams: Option<f64>,
}

/// One item in one flow and every try at it. Items are keyed by flow and
/// id together (`scene/spread-02`): the Pieces recipe sends the same spread
/// through several flows, and each keeps its own prompt, inputs and tries.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ItemRecord {
    pub id: String,
    pub flow: Flow,
    pub prompt: String,
    #[serde(default)]
    pub inputs: Vec<Input>,
    #[serde(default, rename = "try")]
    pub tries: Vec<Try>,
}

/// A whole run: one book, one day.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RunRecord {
    pub book: String,
    pub date: String,
    #[serde(default, rename = "item")]
    pub items: Vec<ItemRecord>,
}

/// The SHA-256 of some bytes, as lowercase hex.
#[must_use]
pub fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .fold(String::with_capacity(64), |mut hex, b| {
            // Writing to a String can't fail.
            let _ = write!(hex, "{b:02x}");
            hex
        })
}

/// A book is named by its slug: lowercase letters, digits and dashes, so it
/// is safe as part of a folder name.
fn check_book(book: &str) -> Result<()> {
    let ok = !book.is_empty()
        && !book.starts_with('-')
        && book
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-');
    if !ok {
        bail!("book {book:?} must be a slug: lowercase letters, digits and dashes");
    }
    Ok(())
}

/// A date is `YYYY-MM-DD`.
fn check_date(date: &str) -> Result<()> {
    let b = date.as_bytes();
    let ok = b.len() == 10
        && b[4] == b'-'
        && b[7] == b'-'
        && b.iter()
            .enumerate()
            .all(|(i, c)| i == 4 || i == 7 || c.is_ascii_digit());
    if !ok {
        bail!("date {date:?} must be YYYY-MM-DD");
    }
    Ok(())
}

impl ItemRecord {
    /// The item's key in messages: `<flow>/<id>`.
    #[must_use]
    pub fn key(&self) -> String {
        key(self.flow, &self.id)
    }

    fn is(&self, flow: Flow, id: &str) -> bool {
        self.flow == flow && self.id == id
    }
}

/// An item's key in messages: `<flow>/<id>`.
fn key(flow: Flow, id: &str) -> String {
    format!("{flow}/{id}")
}

impl RunRecord {
    /// A new, empty run.
    ///
    /// # Errors
    ///
    /// When the book is not a slug or the date is not `YYYY-MM-DD`.
    pub fn new(book: &str, date: &str) -> Result<Self> {
        check_book(book)?;
        check_date(date)?;
        Ok(Self {
            book: book.to_owned(),
            date: date.to_owned(),
            items: Vec::new(),
        })
    }

    /// The run's folder under `runs`: `<runs>/<date>-<book>`.
    #[must_use]
    pub fn dir(&self, runs: &Path) -> PathBuf {
        runs.join(format!("{}-{}", self.date, self.book))
    }

    /// Read the run's record from `runs`, or start a new one if there is
    /// none yet.
    ///
    /// # Errors
    ///
    /// When the book or date is malformed, or the file exists but can't be
    /// read or parsed, or names another book or date.
    #[expect(clippy::disallowed_methods, reason = "reads the run record")]
    pub fn open(runs: &Path, book: &str, date: &str) -> Result<Self> {
        let fresh = Self::new(book, date)?;
        let path = fresh.dir(runs).join(FILE);
        if !path.exists() {
            return Ok(fresh);
        }
        let text =
            fs::read_to_string(&path).with_context(|| format!("reading {}", path.display()))?;
        let record: Self =
            toml::from_str(&text).with_context(|| format!("parsing {}", path.display()))?;
        if record.book != book || record.date != date {
            bail!(
                "{} is for {} on {}, not {book} on {date}",
                path.display(),
                record.book,
                record.date
            );
        }
        Ok(record)
    }

    /// Write the record to `<runs>/<date>-<book>/run.toml`, making the
    /// folder if needed. Returns the file's path.
    ///
    /// # Errors
    ///
    /// When the folder or file can't be written.
    #[expect(clippy::disallowed_methods, reason = "writes the run record")]
    pub fn save(&self, runs: &Path) -> Result<PathBuf> {
        let dir = self.dir(runs);
        fs::create_dir_all(&dir).with_context(|| format!("making {}", dir.display()))?;
        let path = dir.join(FILE);
        let text = toml::to_string_pretty(self).context("writing the run record as TOML")?;
        fs::write(&path, text).with_context(|| format!("writing {}", path.display()))?;
        Ok(path)
    }

    /// The record for an item, by flow and id.
    #[must_use]
    pub fn item(&self, flow: Flow, id: &str) -> Option<&ItemRecord> {
        self.items.iter().find(|i| i.is(flow, id))
    }

    fn item_mut(&mut self, flow: Flow, id: &str) -> Option<&mut ItemRecord> {
        self.items.iter_mut().find(|i| i.is(flow, id))
    }

    /// Note one try at `item` in its flow and what the seat answered. The
    /// item's prompt and input hashes are (re)written from `item`, so the
    /// record always shows what the flow's latest try was sent; other flows
    /// of the same id are left alone. Returns the try's number, counted
    /// within the flow.
    ///
    /// # Errors
    ///
    /// When an input file can't be read to hash it.
    #[expect(
        clippy::disallowed_methods,
        reason = "reads each input file to hash it"
    )]
    pub fn record_try(&mut self, item: &Item, seat: &str, reply: &Reply) -> Result<u32> {
        let inputs = item
            .inputs()
            .iter()
            .map(|p| {
                let bytes = fs::read(p).with_context(|| format!("hashing {}", p.display()))?;
                Ok(Input {
                    path: p.display().to_string(),
                    sha256: sha256_hex(&bytes),
                })
            })
            .collect::<Result<Vec<_>>>()?;
        let (verdict, result_sha256, note) = match reply {
            Reply::Picture(bytes) => (Verdict::Unchecked, Some(sha256_hex(bytes)), None),
            Reply::HandedOff => (Verdict::Waiting, None, None),
            Reply::Refused(why) => (Verdict::Refused, None, Some(why.clone())),
        };
        let idx = if let Some(idx) = self.items.iter().position(|i| i.is(item.flow, &item.id)) {
            idx
        } else {
            self.items.push(ItemRecord {
                id: item.id.clone(),
                flow: item.flow,
                prompt: String::new(),
                inputs: Vec::new(),
                tries: Vec::new(),
            });
            self.items.len() - 1
        };
        let record = &mut self.items[idx];
        record.prompt.clone_from(&item.prompt);
        record.inputs = inputs;
        let number = u32::try_from(record.tries.len())
            .unwrap_or(u32::MAX)
            .saturating_add(1);
        record.tries.push(Try {
            number,
            seat: seat.to_owned(),
            verdict,
            result_sha256,
            note,
            changed_outside_seams: None,
        });
        Ok(number)
    }

    /// Note a picture that came back for `id` in `flow` later, through
    /// ingest. It fills the item's first waiting try; once none is waiting, it is one
    /// more try kept beside the others (Flow often gives several pictures
    /// for one prompt). A picture already recorded for the item is not
    /// counted twice, so ingest can run again over the same folder.
    ///
    /// # Errors
    ///
    /// When the run has no item `id` in `flow`.
    pub fn record_result(
        &mut self,
        flow: Flow,
        id: &str,
        seat: &str,
        picture: &[u8],
    ) -> Result<Recorded> {
        let Some(record) = self.item_mut(flow, id) else {
            bail!("the run has no item {}", key(flow, id));
        };
        let sha = sha256_hex(picture);
        if let Some(t) = record
            .tries
            .iter()
            .find(|t| t.result_sha256.as_deref() == Some(sha.as_str()))
        {
            return Ok(Recorded::Again(t.number));
        }
        if let Some(t) = record
            .tries
            .iter_mut()
            .find(|t| t.verdict == Verdict::Waiting)
        {
            t.verdict = Verdict::Unchecked;
            seat.clone_into(&mut t.seat);
            t.result_sha256 = Some(sha);
            return Ok(Recorded::New(t.number));
        }
        let number = u32::try_from(record.tries.len())
            .unwrap_or(u32::MAX)
            .saturating_add(1);
        record.tries.push(Try {
            number,
            seat: seat.to_owned(),
            verdict: Verdict::Unchecked,
            result_sha256: Some(sha),
            note: None,
            changed_outside_seams: None,
        });
        Ok(Recorded::New(number))
    }

    /// Settle a try: its verdict, and what was wrong if anything was.
    ///
    /// # Errors
    ///
    /// When the run has no such item or try.
    pub fn judge(
        &mut self,
        flow: Flow,
        id: &str,
        number: u32,
        verdict: Verdict,
        note: &str,
    ) -> Result<()> {
        let t = self.try_mut(flow, id, number)?;
        t.verdict = verdict;
        t.note = (!note.is_empty()).then(|| note.to_owned());
        Ok(())
    }

    fn try_mut(&mut self, flow: Flow, id: &str, number: u32) -> Result<&mut Try> {
        self.item_mut(flow, id)
            .and_then(|i| i.tries.iter_mut().find(|t| t.number == number))
            .with_context(|| format!("the run has no try {number} of {}", key(flow, id)))
    }

    /// Keep how much a clean try changed away from the seams.
    ///
    /// # Errors
    ///
    /// When the run has no such item or try.
    pub fn note_change(&mut self, flow: Flow, id: &str, number: u32, outside: f64) -> Result<()> {
        let t = self.try_mut(flow, id, number)?;
        t.changed_outside_seams = Some((outside * 10_000.0).round() / 10_000.0);
        Ok(())
    }
}

/// What [`RunRecord::record_result`] did with a picture.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Recorded {
    /// A new try, by number.
    New(u32),
    /// The same picture was already this try.
    Again(u32),
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::seat::Shape;

    fn item(id: &str, picture: Option<PathBuf>) -> Item {
        item_in(Flow::Whole, id, picture)
    }

    fn item_in(flow: Flow, id: &str, picture: Option<PathBuf>) -> Item {
        Item {
            id: id.into(),
            flow,
            prompt: format!("Repaint the {flow} as a watercolor picture book spread."),
            picture,
            references: vec![],
            shape: Shape::FLOW_PILOT,
        }
    }

    #[test]
    fn sha256_is_lowercase_hex() {
        assert_eq!(
            sha256_hex(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    #[test]
    fn rejects_unsafe_book_and_date() {
        assert!(RunRecord::new("../etc", "2026-12-22").is_err());
        assert!(RunRecord::new("Go Climbing", "2026-12-22").is_err());
        assert!(RunRecord::new("-x", "2026-12-22").is_err());
        assert!(RunRecord::new("go-climbing", "22/12/2026").is_err());
        assert!(RunRecord::new("go-climbing", "2026-12-2x").is_err());
        assert!(RunRecord::new("go-climbing", "2026-12-22").is_ok());
    }

    #[test]
    fn lives_in_date_dash_book() -> Result<()> {
        let run = RunRecord::new("go-climbing", "2026-12-22")?;
        assert_eq!(
            run.dir(Path::new("v4/runs")),
            Path::new("v4/runs/2026-12-22-go-climbing")
        );
        Ok(())
    }

    #[test]
    #[expect(
        clippy::disallowed_methods,
        reason = "writes a test scaffold in a temp folder"
    )]
    fn counts_tries_and_keeps_hashes() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let scaffold = dir.path().join("spread-02.png");
        fs::write(&scaffold, b"scaffold")?;
        let mut run = RunRecord::new("go-climbing", "2026-12-22")?;
        let it = item("spread-02", Some(scaffold));
        assert_eq!(
            run.record_try(&it, "fake", &Reply::Refused("no".into()))?,
            1
        );
        assert_eq!(
            run.record_try(&it, "fake", &Reply::Picture(b"abc".to_vec()))?,
            2
        );
        let rec = run
            .item(Flow::Whole, "spread-02")
            .ok_or_else(|| anyhow::anyhow!("no item"))?;
        assert_eq!(rec.inputs.len(), 1);
        assert_eq!(rec.inputs[0].sha256, sha256_hex(b"scaffold"));
        assert_eq!(rec.tries[0].verdict, Verdict::Refused);
        assert_eq!(rec.tries[0].note.as_deref(), Some("no"));
        assert_eq!(rec.tries[1].verdict, Verdict::Unchecked);
        assert_eq!(
            rec.tries[1].result_sha256.as_deref(),
            Some(sha256_hex(b"abc").as_str())
        );
        Ok(())
    }

    #[test]
    #[expect(clippy::disallowed_methods, reason = "reads the saved record back")]
    fn saves_and_opens_the_same_record() -> Result<()> {
        let runs = tempfile::tempdir()?;
        let mut run = RunRecord::new("go-climbing", "2026-12-22")?;
        run.record_try(&item("cover", None), "person-flow", &Reply::HandedOff)?;
        let path = run.save(runs.path())?;
        assert!(path.ends_with("2026-12-22-go-climbing/run.toml"));
        let text = fs::read_to_string(&path)?;
        assert!(text.contains("[[item]]"), "{text}");
        assert!(text.contains("[[item.try]]"), "{text}");
        assert!(text.contains("verdict = \"waiting\""), "{text}");
        assert_eq!(
            RunRecord::open(runs.path(), "go-climbing", "2026-12-22")?,
            run
        );
        Ok(())
    }

    #[test]
    fn open_starts_fresh_when_there_is_no_file() -> Result<()> {
        let runs = tempfile::tempdir()?;
        let run = RunRecord::open(runs.path(), "go-climbing", "2026-12-22")?;
        assert!(run.items.is_empty());
        Ok(())
    }

    #[test]
    #[expect(
        clippy::disallowed_methods,
        reason = "copies a record into another run folder"
    )]
    fn open_refuses_a_record_for_another_run() -> Result<()> {
        let runs = tempfile::tempdir()?;
        let run = RunRecord::new("go-climbing", "2026-12-22")?;
        let path = run.save(runs.path())?;
        let moved = runs.path().join("2026-12-23-go-climbing");
        fs::create_dir_all(&moved)?;
        fs::copy(&path, moved.join(FILE))?;
        assert!(RunRecord::open(runs.path(), "go-climbing", "2026-12-23").is_err());
        Ok(())
    }

    #[test]
    fn results_fill_waiting_tries_then_add_more() -> Result<()> {
        let mut run = RunRecord::new("go-climbing", "2026-12-22")?;
        run.record_try(&item("spread-02", None), "person-flow", &Reply::HandedOff)?;
        assert_eq!(
            run.record_result(Flow::Whole, "spread-02", "person-flow", b"a")?,
            Recorded::New(1)
        );
        assert_eq!(
            run.record_result(Flow::Whole, "spread-02", "person-flow", b"a")?,
            Recorded::Again(1)
        );
        assert_eq!(
            run.record_result(Flow::Whole, "spread-02", "person-gemini", b"b")?,
            Recorded::New(2)
        );
        let rec = run
            .item(Flow::Whole, "spread-02")
            .ok_or_else(|| anyhow::anyhow!("no item"))?;
        assert_eq!(rec.tries.len(), 2);
        assert!(rec.tries.iter().all(|t| t.verdict == Verdict::Unchecked));
        assert_eq!(rec.tries[1].seat, "person-gemini");
        assert!(
            run.record_result(Flow::Whole, "cover", "person-flow", b"c")
                .is_err()
        );
        // The same id in another flow is another item.
        assert!(
            run.record_result(Flow::Scene, "spread-02", "person-flow", b"c")
                .is_err()
        );
        Ok(())
    }

    #[test]
    fn flows_of_one_spread_keep_their_own_prompts_and_tries() -> Result<()> {
        let mut run = RunRecord::new("go-climbing", "2026-12-22")?;
        let scene = item_in(Flow::Scene, "spread-02", None);
        let figures = item_in(Flow::Figures, "spread-02", None);
        assert_eq!(run.record_try(&scene, "person-flow", &Reply::HandedOff)?, 1);
        assert_eq!(
            run.record_try(&figures, "person-flow", &Reply::HandedOff)?,
            1
        );
        assert_eq!(
            run.record_result(Flow::Figures, "spread-02", "person-flow", b"f")?,
            Recorded::New(1)
        );
        assert_eq!(
            run.record_result(Flow::Scene, "spread-02", "person-flow", b"s")?,
            Recorded::New(1)
        );
        run.note_change(Flow::Figures, "spread-02", 1, 0.25)?;
        assert!(run.note_change(Flow::Clean, "spread-02", 1, 0.25).is_err());
        let rec = |flow| {
            run.item(flow, "spread-02")
                .ok_or_else(|| anyhow::anyhow!("no {flow} item"))
        };
        assert_eq!(rec(Flow::Scene)?.prompt, scene.prompt);
        assert_eq!(rec(Flow::Figures)?.prompt, figures.prompt);
        assert_eq!(rec(Flow::Scene)?.key(), "scene/spread-02");
        assert_eq!(rec(Flow::Scene)?.tries.len(), 1);
        assert_eq!(
            rec(Flow::Scene)?.tries[0].result_sha256.as_deref(),
            Some(sha256_hex(b"s").as_str())
        );
        assert_eq!(rec(Flow::Scene)?.tries[0].changed_outside_seams, None);
        assert_eq!(
            rec(Flow::Figures)?.tries[0].changed_outside_seams,
            Some(0.25)
        );
        Ok(())
    }

    #[test]
    fn reads_an_older_record_with_flows_mixed_in_one_item() -> Result<()> {
        // Before items were keyed by flow, a figures batch rewrote the scene
        // item and numbered its tries after the scene's. Such a record still
        // reads, under the flow it was last written with.
        let old = r#"
book = "go-climbing"
date = "2026-12-22"

[[item]]
id = "spread-02"
flow = "figures"
prompt = "Paint the figures."

[[item.try]]
number = 1
seat = "person-flow"
verdict = "unchecked"

[[item.try]]
number = 2
seat = "person-flow"
verdict = "waiting"
"#;
        let mut run: RunRecord = toml::from_str(old)?;
        assert!(run.item(Flow::Scene, "spread-02").is_none());
        assert_eq!(
            run.record_result(Flow::Figures, "spread-02", "person-flow", b"f")?,
            Recorded::New(2)
        );
        let scene = item_in(Flow::Scene, "spread-02", None);
        assert_eq!(run.record_try(&scene, "person-flow", &Reply::HandedOff)?, 1);
        assert_eq!(run.items.len(), 2);
        Ok(())
    }
}
