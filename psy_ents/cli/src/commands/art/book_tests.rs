//! The book from checked pictures, end to end.

use std::path::{Path, PathBuf};

use anyhow::Result;

use super::book::BOOK_FILE;
use super::check_tests::Loop;
use super::files::{read_bytes, read_text};
use super::tests::{BOOK, repaint, run, s};
use crate::record::Verdict;
use crate::seat::Flow;

fn book(l: &Loop, out: &Path, batches: &[&PathBuf], more: &[&str]) -> Result<()> {
    let mut args = vec![
        "art".to_owned(),
        "book".into(),
        "--books".into(),
        s(&l.books),
        "--scaffolds".into(),
        s(&l.p.book),
        "--out".into(),
        s(out),
    ];
    if !batches.is_empty() {
        args.extend(["--runs".to_owned(), s(&l.p.runs)]);
    }
    for batch in batches {
        args.extend(["--batch".to_owned(), s(batch)]);
    }
    args.extend(more.iter().map(|&a| a.to_owned()));
    run(&args)
}

fn error(result: Result<()>) -> String {
    result.err().map_or_default(|e| format!("{e:#}"))
}

#[test]
fn a_draft_needs_no_pictures_but_a_book_does() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let l = Loop::new(dir.path())?;
    let out = dir.path().join("books");
    let refused = error(book(&l, &out, &[], &[]));
    assert!(
        refused.contains(
            "no passed picture for spread-01, spread-02, spread-03, cover-front, cover-back"
        ),
        "{refused}"
    );
    assert!(!out.exists(), "a refused book leaves nothing");

    book(&l, &out, &[], &["--draft"])?;
    assert!(!out.join(BOOK).exists(), "a draft never looks finished");
    let made = read_text(&out.join(format!("{BOOK}-draft")).join(BOOK_FILE))?;
    assert!(made.contains("draft = true") && made.contains(r#"from = "scaffold""#));

    let refused = error(book(&l, &out, &[], &["--draft", "--front", "9:left"]));
    assert!(refused.contains("spread 9"), "{refused}");
    Ok(())
}

#[test]
fn a_book_is_made_of_the_whole_and_clean_pictures_that_passed() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let l = Loop::new(dir.path())?;
    let out = dir.path().join("books");
    let whole = l.p.batch("whole", None)?;
    l.p.answer_all(&whole, &|u| repaint(u, Some(Flow::Whole)))?;
    l.check(&whole, false)?;
    l.review(
        "whole",
        &[
            ("spread-01", Verdict::Pass, ""),
            ("spread-02", Verdict::Pass, ""),
            ("spread-03", Verdict::NeedsClean, "the sky has a harsh line"),
            ("cover-front", Verdict::Pass, ""),
            ("cover-back", Verdict::Pass, ""),
        ],
    )?;
    l.check(&whole, true)?;
    let refused = error(book(&l, &out, &[&whole], &[]));
    assert!(
        refused.contains("no passed picture for spread-03"),
        "{refused}"
    );

    let clean = l.folder("clean");
    l.p.answer_all(&clean, &|u| repaint(u, None))?;
    l.check(&clean, false)?;
    l.review("clean", &[("spread-03", Verdict::Pass, "")])?;
    l.check(&clean, false)?;
    book(&l, &out, &[&whole, &clean], &[])?;

    let folder = out.join(BOOK);
    let made = read_text(&folder.join(BOOK_FILE))?;
    assert!(made.contains("draft = false"), "{made}");
    assert_eq!(made.matches(r#"from = "whole 2026-12-23""#).count(), 4);
    assert_eq!(made.matches(r#"from = "clean 2026-12-23""#).count(), 1);
    for kind in ["", "-spreads", "-booklet"] {
        assert!(read_bytes(&folder.join(format!("{BOOK}{kind}.pdf")))?.starts_with(b"%PDF"));
    }
    assert!(made.contains(r#"id = "cover-front""#), "{made}");
    // Something else can stand in for a cover.
    let other = dir.path().join("other");
    book(&l, &other, &[&whole, &clean], &["--front", "2:right"])?;
    let made_other = read_text(&other.join(BOOK).join(BOOK_FILE))?;
    assert!(!made_other.contains(r#"id = "cover-front""#));
    // The same pictures make the same book, byte for byte.
    book(&l, &out, &[&whole, &clean], &[])?;
    assert_eq!(made, read_text(&folder.join(BOOK_FILE))?);

    let scene = l.p.batch("scene", None)?;
    let refused = error(book(&l, &out, &[&scene], &[]));
    assert!(refused.contains("is a scene batch"), "{refused}");
    Ok(())
}
