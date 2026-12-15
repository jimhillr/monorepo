//! The tracing uploads on SQLite, the engine D1 runs, through the same
//! `product_db` statements the Worker sends.

use sparkhill_tracing::labelled::{Label, LabelledTracing, Wrong};
use sparkhill_tracing::letters::LetterSet;

use super::wire::{File, FileResult, MAX_FILES, Outcome, State, TracingsPage, Upload};
use super::{MAX_BODY, check, handle, tables};
use crate::access::tests::{NOW, run};
use crate::feedback::tests::Sqlite;

const EXPERT: &str = "auth0|expert";
const ADMIN: &str = "auth0|owner";

const RECORDING: &str = r#"{"boundary":{"top":0,"capLine":10,"meanLine":40,"baseLine":70,"beardLine":100,"bottom":120},"path":[{"x":1,"y":2,"t":0,"type":"start"},{"x":3,"y":4,"t":16},{"x":5,"y":6,"t":33,"type":"end"}],"student":"dropped by new()"}"#;

/// A file as Blue Eel's compare mode saves it.
fn saved(expression: &str, label: Label) -> String {
    let tracing = LabelledTracing::new(expression, "Tracing", label, RECORDING)
        .unwrap()
        .with_lettering(LetterSet::LATEST.version());
    serde_json::to_string(&tracing).unwrap()
}

fn upload(files: &[(&str, String)]) -> String {
    serde_json::to_string(&Upload {
        files: files
            .iter()
            .map(|(name, text)| File {
                name: (*name).to_owned(),
                text: text.clone(),
            })
            .collect(),
    })
    .unwrap()
}

fn post(db: &Sqlite, sub: &str, body: &str) -> (u16, String) {
    let answer = run(handle(db, sub, "POST", body, NOW));
    (answer.status, answer.body)
}

fn page(body: &str) -> TracingsPage {
    serde_json::from_str(body).unwrap()
}

fn outcomes(results: &[FileResult]) -> Vec<Outcome> {
    results.iter().map(|r| r.outcome).collect()
}

/// `saved("a", Right)` with `edit` applied to its JSON.
fn edited(edit: impl FnOnce(&mut serde_json::Value)) -> String {
    let mut value: serde_json::Value = serde_json::from_str(&saved("a", Label::Right)).unwrap();
    edit(&mut value);
    value.to_string()
}

#[test]
fn the_migration_is_the_tables() {
    assert_eq!(
        include_str!("../../migrations/0006_blue_eel_tracings.sql"),
        tables::migration().unwrap(),
        "regenerate migrations/0006_blue_eel_tracings.sql from tracings::tables::migration()"
    );
}

#[test]
fn a_file_blue_eel_saved_is_kept_and_listed() {
    let db = Sqlite::new();
    let body = upload(&[
        ("blue-eel-a-right.json", saved("a", Label::Right)),
        (
            "blue-eel-cat-wrong.json",
            saved("cat", Label::Wrong(Wrong::Order)),
        ),
    ]);
    let (status, answer) = post(&db, EXPERT, &body);
    assert_eq!(status, 200, "{answer}");
    let listed = page(&answer);
    assert_eq!(outcomes(&listed.results), [Outcome::Saved, Outcome::Saved]);
    assert_eq!(listed.tracings.len(), 2);
    let cat = listed
        .tracings
        .iter()
        .find(|t| t.expression == "cat")
        .unwrap();
    assert_eq!(cat.version, LetterSet::LATEST.as_str());
    assert!(!cat.aligned);
    assert_eq!(cat.label, "wrong");
    assert_eq!(cat.reason.as_deref(), Some("order"));
    assert_eq!(cat.technique, "Tracing");
    assert_eq!(cat.state, State::New);
    assert!(cat.yours);
    assert_eq!(db.count("blue_eel_tracings"), 2);
    assert_eq!(db.count("blue_eel_tracings_history"), 2);

    // The admin sees them too, as someone else's, and never who sent them.
    let theirs = run(handle(&db, ADMIN, "GET", "", NOW));
    assert_eq!(theirs.status, 200);
    assert!(page(&theirs.body).tracings.iter().all(|t| !t.yours));
    assert!(!theirs.body.contains(EXPERT));
    assert!(!theirs.body.contains("recording"));
}

#[test]
fn the_kept_file_is_one_line_the_scorecard_reads() {
    let db = Sqlite::new();
    let text = saved("b", Label::Right);
    post(&db, EXPERT, &upload(&[("b.json", text.clone())]));
    let dump = db.dump("blue_eel_tracings");
    let checked = check::file(&text).unwrap();
    assert!(!checked.file.contains('\n'));
    let back: LabelledTracing = serde_json::from_str(&checked.file).unwrap();
    assert_eq!(
        back,
        serde_json::from_str::<LabelledTracing>(&text).unwrap()
    );
    assert!(dump.contains(&checked.id));
    assert!(!dump.contains("b.json"), "the file's name is never kept");
}

#[test]
fn the_same_tracing_twice_is_kept_once() {
    let db = Sqlite::new();
    let text = saved("a", Label::Right);
    let body = upload(&[("one.json", text.clone()), ("copy.json", text.clone())]);
    let (_, answer) = post(&db, EXPERT, &body);
    assert_eq!(
        outcomes(&page(&answer).results),
        [Outcome::Saved, Outcome::AlreadyThere]
    );
    let (_, again) = post(&db, ADMIN, &upload(&[("again.json", text)]));
    assert_eq!(outcomes(&page(&again).results), [Outcome::AlreadyThere]);
    assert_eq!(db.count("blue_eel_tracings"), 1);
}

#[test]
fn a_file_with_anything_beyond_the_format_is_refused() {
    let named = edited(|v| v["student"] = "Sam".into());
    let device = edited(|v| v["recording"]["device"] = "iPad".into());
    let point_note = edited(|v| v["recording"]["path"][0]["note"] = "Sam".into());
    let boundary_text = edited(|v| v["recording"]["boundary"]["top"] = "Sam".into());
    let point_type = edited(|v| v["recording"]["path"][0]["type"] = "Sam".into());
    let expression = edited(|v| v["expression"] = "Sam drew this".into());
    let app = edited(|v| v["app"] = "Sam's iPad".into());
    for (what, text) in [
        ("a top-level field", named),
        ("a recording field", device),
        ("a point field", point_note),
        ("text in the guide lines", boundary_text),
        ("a point type", point_type),
        ("a sentence as the letters", expression),
        ("text as the build", app),
    ] {
        let refused = check::file(&text);
        assert!(refused.is_err(), "{what}");
    }

    let db = Sqlite::new();
    let body = upload(&[
        ("named.json", edited(|v| v["student"] = "Sam".into())),
        ("fine.json", saved("a", Label::Right)),
    ]);
    let (status, answer) = post(&db, EXPERT, &body);
    assert_eq!(status, 200);
    let page = page(&answer);
    assert_eq!(outcomes(&page.results), [Outcome::Refused, Outcome::Saved]);
    assert_eq!(page.results[0].name, "named.json");
    assert!(page.results[0].why.as_deref().unwrap().ends_with('.'));
    assert!(!db.dump("blue_eel_tracings").contains("Sam"));
}

#[test]
fn files_that_aren_t_tracings_are_refused_with_a_reason() {
    let old = edited(|v| {
        v.as_object_mut().unwrap().remove("lettering");
    });
    let unknown_version = edited(|v| v["lettering"] = "v9 (dreamt)".into());
    let format = edited(|v| v["format"] = 2.into());
    let technique = edited(|v| v["technique"] = "Cursive".into());
    let right_with_reason = edited(|v| v["reason"] = "shape".into());
    let wrong_without = edited(|v| v["label"] = "wrong".into());
    let no_points = edited(|v| v["recording"]["path"] = serde_json::json!([]));
    let huge = format!(
        "{}{}",
        " ".repeat(super::wire::MAX_FILE_BYTES),
        saved("a", Label::Right)
    );
    for (what, text) in [
        ("not JSON", "hello".to_owned()),
        ("a list", "[]".to_owned()),
        ("saved before lettering versions", old),
        ("an unknown version", unknown_version),
        ("another format", format),
        ("another technique", technique),
        ("right with a reason", right_with_reason),
        ("wrong with no reason", wrong_without),
        ("no points", no_points),
        ("too big", huge),
    ] {
        assert!(check::file(&text).is_err(), "{what}");
    }
}

#[test]
fn older_and_aligned_lettering_names_read_as_their_versions() {
    let older = check::file(&edited(|v| v["lettering"] = "ideal 1.0".into())).unwrap();
    assert_eq!(older.version, LetterSet::Rigid.as_str());
    let aligned = format!("{} aligned", LetterSet::Ideal.version());
    let aligned = check::file(&edited(|v| v["lettering"] = aligned.into())).unwrap();
    assert_eq!(aligned.version, LetterSet::Ideal.as_str());
    assert!(aligned.aligned);
}

#[test]
fn an_upload_too_big_or_empty_or_too_many_is_refused_whole() {
    let db = Sqlite::new();
    assert_eq!(post(&db, EXPERT, "not json").0, 400);
    assert_eq!(post(&db, EXPERT, &upload(&[])).0, 400);
    let many: Vec<(&str, String)> = (0..=MAX_FILES)
        .map(|_| ("a.json", saved("a", Label::Right)))
        .collect();
    assert_eq!(post(&db, EXPERT, &upload(&many)).0, 400);
    assert_eq!(post(&db, EXPERT, &" ".repeat(MAX_BODY + 1)).0, 413);
    assert_eq!(db.count("blue_eel_tracings"), 0);
}

#[test]
fn past_the_day_s_budget_nothing_is_kept() {
    let db = Sqlite::with_budget(1);
    let (status, answer) = post(
        &db,
        EXPERT,
        &upload(&[("a.json", saved("a", Label::Right))]),
    );
    assert_eq!(status, 503);
    assert!(answer.contains("tomorrow"));
    assert_eq!(db.count("blue_eel_tracings"), 0);
}

#[test]
fn the_history_is_append_only() {
    let db = Sqlite::new();
    post(
        &db,
        EXPERT,
        &upload(&[("a.json", saved("a", Label::Right))]),
    );
    assert!(
        db.raw("UPDATE blue_eel_tracings_history SET change = 'x'")
            .is_err()
    );
    assert!(db.raw("DELETE FROM blue_eel_tracings_history").is_err());
}

/// The page and upload the app reads, in `tests/tracings-wire.json`; the
/// app's copy of the wire types reads the same file.
#[test]
fn the_wire_file_is_what_the_worker_sends_and_takes() {
    #[derive(serde::Deserialize)]
    struct Wire {
        upload: Upload,
        page: TracingsPage,
    }
    let wire: Wire = serde_json::from_str(include_str!("../../tests/tracings-wire.json")).unwrap();
    assert_eq!(wire.upload.files.len(), 1);
    assert_eq!(wire.page.results[0].outcome, Outcome::Refused);
    assert_eq!(wire.page.tracings[0].state, State::TakenUp);
}
