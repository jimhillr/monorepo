use super::*;
use crate::record::Try;
use crate::scaffold::book::{find, parse_books};

fn item(verdicts: &[Verdict]) -> ItemRecord {
    ItemRecord {
        id: "spread-02".into(),
        flow: Flow::Whole,
        prompt: String::new(),
        inputs: Vec::new(),
        tries: (1..)
            .zip(verdicts)
            .map(|(number, verdict)| Try {
                number,
                seat: "fake".into(),
                verdict: *verdict,
                result_sha256: (*verdict != Verdict::Waiting && *verdict != Verdict::Refused)
                    .then(|| format!("sha-{number}")),
                note: None,
                changed_outside_seams: None,
            })
            .collect(),
    }
}

#[test]
fn an_item_stands_where_its_best_try_puts_it() {
    use Verdict::{Fail, NeedsClean, Pass, Refused, Unchecked, Waiting};
    for (verdicts, batches, want) in [
        (vec![Fail, Pass, Unchecked], 1, Standing::Passed(2)),
        (vec![Fail, NeedsClean], 1, Standing::NeedsClean(2)),
        (vec![Fail, Unchecked], 1, Standing::Review),
        (vec![Fail, Waiting], 2, Standing::Waiting),
        // Four pictures of one upload are still one batch.
        (vec![Fail, Fail, Fail, Fail], 1, Standing::Again),
        (vec![Refused, Fail], 2, Standing::Again),
        (vec![Fail, Refused, Fail], 3, Standing::ForJim),
    ] {
        assert_eq!(standing(&item(&verdicts), batches, 3), want, "{verdicts:?}");
    }
}

fn entry(n: u32, verdict: Verdict, note: &str) -> ReviewFile {
    ReviewFile {
        items: vec![Entry {
            id: "spread-02".into(),
            r#try: n,
            sha256: Some(format!("sha-{n}")),
            verdict,
            note: note.into(),
        }],
    }
}

#[test]
fn verdicts_go_into_the_record_once_and_bad_ones_are_refused() -> Result<()> {
    let mut run = RunRecord::new("01-go-climbing", "2026-12-23")?;
    run.items = vec![item(&[Verdict::Unchecked, Verdict::Waiting])];
    let fail = entry(1, Verdict::Fail, " Miss Willow\nlost her glasses ");
    assert_eq!(apply(&fail, Flow::Whole, &mut run)?, 1);
    assert_eq!(apply(&fail, Flow::Whole, &mut run)?, 0);
    let t = &run.items[0].tries[0];
    assert_eq!(t.verdict, Verdict::Fail);
    assert_eq!(t.note.as_deref(), Some("Miss Willow lost her glasses"));

    let mut other = entry(1, Verdict::Pass, "");
    other.items[0].sha256 = Some("another".into());
    let mut refused = entry(2, Verdict::Refused, "the app said no");
    let mut waiting_pass = entry(2, Verdict::Pass, "");
    for f in [&mut refused, &mut waiting_pass] {
        f.items[0].sha256 = None;
    }
    for bad in [
        entry(1, Verdict::NeedsClean, ""),
        entry(9, Verdict::Pass, ""),
        entry(1, Verdict::Refused, "no"),
        other,
        waiting_pass,
    ] {
        assert!(apply(&bad, Flow::Whole, &mut run).is_err(), "{bad:?}");
    }
    assert_eq!(apply(&refused, Flow::Whole, &mut run)?, 1);
    // A failed check can be overturned.
    assert_eq!(
        apply(&entry(1, Verdict::Pass, ""), Flow::Whole, &mut run)?,
        1
    );
    assert_eq!(run.items[0].tries[0].note, None);
    Ok(())
}

#[test]
fn the_next_prompt_says_what_was_wrong_and_a_refusal_adds_nothing() {
    let notes = [
        "Pip moved; the hand has six fingers.".to_owned(),
        "Pip moved".to_owned(),
    ];
    assert_eq!(
        again("Repaint it.", &notes),
        "Repaint it. Fix what went wrong last time: Pip moved; the hand has six fingers."
    );
    assert_eq!(again("Repaint it.", &[]), "Repaint it.");
}

#[test]
fn the_checklist_comes_from_the_manuscript_and_cast_notes() -> Result<()> {
    let books = parse_books(
        r#"[{"n": 1, "slug": "01-go-climbing", "title": "Go Climbing",
            "humans": "Kate (a child who climbs)", "cast": "Pip (can shrink)",
            "spreads": [{"lines": ["a"], "pic": "Kate ties in beside Pip."}]}]"#,
    )?;
    let book = find(&books, "1")?;
    let who = ["pip".to_owned(), "kate".to_owned()];
    let whole = checklist(Flow::Whole, "spread-01", &who, Some(book)).join("\n");
    assert!(
        whole.contains("Pip (can shrink), Kate (a child who climbs)"),
        "{whole}"
    );
    assert!(whole.contains("Kate ties in beside Pip."), "{whole}");
    assert!(
        whole.contains("fingers") && whole.contains("Ropes"),
        "{whole}"
    );
    let cover = checklist(Flow::Whole, "cover-front", &who, Some(book)).join("\n");
    assert!(cover.contains("It works as the front cover"), "{cover}");
    let scene = checklist(Flow::Scene, "spread-01", &who, None).join("\n");
    assert!(scene.contains("No characters"), "{scene}");
    let diagram = checklist(Flow::Diagram, "spread-01", &who, None).join("\n");
    assert!(!diagram.contains("No arrows"), "{diagram}");
    let cast = checklist(Flow::Cast, "cast-pip", &[], Some(book)).join("\n");
    assert!(
        cast.contains("One character only, Pip (can shrink)"),
        "{cast}"
    );
    Ok(())
}
