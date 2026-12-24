//! The loop end to end: check, review, next batch, and round again.

use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use image::{Rgba, RgbaImage};

use super::check::{CONTACT, FOR_JIM, PAINT, REVIEW_FILE, REVIEW_PAGE};
use super::files::read_text;
use super::tests::{BOOK, DATE, H, Pieces, W, repaint, run, s, scaffolds};
use crate::record::{RunRecord, Verdict};
use crate::review::ReviewFile;
use crate::seat::Flow;

pub(super) struct Loop {
    pub(super) p: Pieces,
    settings: PathBuf,
    pub(super) books: PathBuf,
}

impl Loop {
    #[expect(clippy::disallowed_methods, reason = "writes the test's settings")]
    pub(super) fn new(dir: &Path) -> Result<Self> {
        let settings = dir.join("pipeline.toml");
        fs::write(&settings, "[check]\nmin_side = 100\ntries = 2\n")?;
        Ok(Self {
            p: Pieces {
                book: scaffolds(dir)?,
                out: dir.join("batches"),
                runs: dir.join("runs"),
            },
            settings,
            books: dir.join("books.json"),
        })
    }

    pub(super) fn check(&self, batch: &Path, next: bool) -> Result<()> {
        let mut args = vec![
            "art".to_owned(),
            "check".into(),
            "--batch".into(),
            s(batch),
            "--scaffolds".into(),
            s(&self.p.book),
            "--runs".into(),
            s(&self.p.runs),
            "--books".into(),
            s(&self.books),
            "--settings".into(),
            s(&self.settings),
        ];
        if next {
            args.push("--next".into());
        }
        run(&args)
    }

    pub(super) fn folder(&self, name: &str) -> PathBuf {
        self.p.out.join(format!("{DATE}-{BOOK}-{name}"))
    }

    /// Set verdicts the way the reviewing agent does, in the file.
    #[expect(clippy::disallowed_methods, reason = "edits the test's review file")]
    pub(super) fn review(&self, flow: &str, verdicts: &[(&str, Verdict, &str)]) -> Result<()> {
        let path = self.folder(&format!("{flow}-check")).join(REVIEW_FILE);
        let mut file: ReviewFile = toml::from_str(&read_text(&path)?)?;
        for (id, verdict, note) in verdicts {
            let entry = file
                .items
                .iter_mut()
                .rfind(|e| e.id == *id)
                .with_context(|| format!("{id} is not up for review"))?;
            entry.verdict = *verdict;
            (*note).clone_into(&mut entry.note);
        }
        fs::write(&path, toml::to_string(&file)?)?;
        Ok(())
    }

    fn verdicts(&self, flow: Flow, id: &str) -> Result<Vec<Verdict>> {
        Ok(RunRecord::open(&self.p.runs, BOOK, DATE)?
            .item(flow, id)
            .with_context(|| format!("no {flow}/{id}"))?
            .tries
            .iter()
            .map(|t| t.verdict)
            .collect())
    }
}

/// A faithful answer, but for spread 1 a blank page.
fn blank_first(upload: &Path) -> Result<RgbaImage> {
    if upload.to_string_lossy().contains("spread-01") {
        return Ok(RgbaImage::from_pixel(320, 180, Rgba([240, 240, 240, 255])));
    }
    repaint(upload, Some(Flow::Whole))
}

#[test]
fn whole_loops_until_everything_passed_is_cleaned_or_is_with_jim() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let l = Loop::new(dir.path())?;
    let one = l.p.batch("whole", None)?;
    l.p.answer_all(&one, &blank_first)?;
    l.check(&one, false)?;

    // The code checks fail the blank page; the rest wait for the review.
    assert_eq!(l.verdicts(Flow::Whole, "spread-01")?, [Verdict::Fail]);
    assert_eq!(l.verdicts(Flow::Whole, "spread-02")?, [Verdict::Unchecked]);
    let check = l.folder("whole-check");
    assert!(check.join(CONTACT).exists());
    let page = read_text(&check.join(REVIEW_PAGE))?;
    assert!(
        page.contains("Exactly these are here, once each: Pip (can shrink)."),
        "{page}"
    );
    assert!(
        page.contains("(<../2026-12-23-01-go-climbing-whole/results/spread-02/try-1.png>)"),
        "{page}"
    );
    // No next batch before the review is done, and nothing is made by trying.
    assert!(l.check(&one, true).is_err());
    assert!(!l.folder("whole-2").exists());

    l.review(
        "whole",
        &[
            ("spread-02", Verdict::Pass, ""),
            ("spread-03", Verdict::NeedsClean, "the sky has a harsh line"),
            ("cover-front", Verdict::Pass, ""),
            ("cover-back", Verdict::Pass, ""),
        ],
    )?;
    // Spread 1 was redrawn meanwhile, so the next round sends the new drawing.
    let redrawn = RgbaImage::from_pixel(W, H, Rgba([10, 120, 200, 255]));
    redrawn.save(l.p.book.join("spread-01.png"))?;
    l.check(&one, true)?;
    assert!(check.join(PAINT).join("spread-02.png").exists());

    // The next batches hold only what failed and what needs cleaning.
    let two = l.folder("whole-2");
    let clean = l.folder("clean");
    assert_eq!(
        image::open(two.join("01-spread-01/upload.png"))?.to_rgba8(),
        redrawn
    );
    assert!(!two.join("02-spread-02").exists() && !two.join("02-spread-03").exists());
    let prompt = read_text(&two.join("01-spread-01/prompt.txt"))?;
    assert!(
        prompt.contains("Fix what went wrong last time: "),
        "{prompt}"
    );
    assert!(prompt.contains("Pip moved"), "{prompt}");
    assert!(read_text(&two.join("batch.html"))?.contains(", round 2"));
    assert!(clean.join("01-spread-03/upload.png").exists());
    assert!(clean.join("seams/spread-03.png").exists());
    assert!(
        read_text(&clean.join("01-spread-03/prompt.txt"))?.contains("the sky has a harsh line")
    );
    let upload = image::open(clean.join("01-spread-03/upload.png"))?;
    assert_eq!((upload.width(), upload.height()), (W, H));

    // Asking again makes nothing new while those are with Jim.
    l.check(&one, true)?;
    assert!(!l.folder("whole-3").exists() && !l.folder("clean-2").exists());

    // Spread 1 fails its last try, so it goes to Jim with the tries.
    l.p.answer_all(&two, &|_| {
        Ok(RgbaImage::from_pixel(320, 180, Rgba([230, 230, 230, 255])))
    })?;
    assert!(two.join("results/spread-01/try-2.png").exists());
    l.check(&two, true)?;
    assert!(check.join(FOR_JIM).join("spread-01.png").exists());
    assert!(!l.folder("whole-3").exists());

    // The clean pass is measured over the whole picture and reviewed too.
    l.p.answer_all(&clean, &|u| repaint(u, None))?;
    l.check(&clean, false)?;
    l.review("clean", &[("spread-03", Verdict::Fail, "a line is left")])?;
    l.check(&clean, true)?;
    let clean_two = l.folder("clean-2");
    assert!(clean_two.join("seams/spread-03.png").exists());
    assert!(read_text(&clean_two.join("01-spread-03/prompt.txt"))?.contains("a line is left"));
    Ok(())
}

#[test]
fn stitch_uses_the_try_that_passed_from_any_round() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let l = Loop::new(dir.path())?;
    let scene = l.p.batch("scene", None)?;
    l.p.answer_all(&scene, &|u| repaint(u, None))?;
    l.check(&scene, false)?;
    l.review(
        "scene",
        &[
            ("spread-01", Verdict::Fail, "a road was made up"),
            ("spread-02", Verdict::Pass, ""),
            ("spread-03", Verdict::Pass, ""),
            ("cover-front", Verdict::Pass, ""),
            ("cover-back", Verdict::Pass, ""),
        ],
    )?;
    l.check(&scene, true)?;
    let again = l.folder("scene-2");
    l.p.answer_all(&again, &|u| repaint(u, Some(Flow::Scene)))?;
    l.check(&scene, false)?;
    l.review("scene", &[("spread-01", Verdict::Pass, "")])?;
    l.check(&scene, false)?;
    assert_eq!(
        l.verdicts(Flow::Scene, "spread-01")?,
        [Verdict::Fail, Verdict::Pass]
    );
    let figures = l.p.batch("figures", None)?;
    l.p.answer_all(&figures, &|u| repaint(u, None))?;
    let out = dir.path().join("stitched");
    l.p.stitch(&scene, &figures, &out, &[])?;
    let record: super::stitch::StitchFile =
        toml::from_str(&read_text(&out.join(BOOK).join("stitch.toml"))?)?;
    assert_eq!(record.pages.len(), 5);
    assert_eq!(record.pages[0].pieces[0].r#try, 2);
    assert_eq!(record.pages[1].pieces[0].r#try, 1);
    Ok(())
}
