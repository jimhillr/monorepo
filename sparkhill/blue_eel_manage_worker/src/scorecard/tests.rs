//! The scorecard on SQLite, the engine D1 runs, through the same
//! `product_db` statements the Worker sends.

use sparkhill_tracing::agreement::CHECKS;
use sparkhill_tracing::labelled::{Label, LabelledTracing, Wrong};
use sparkhill_tracing::letters::{LetterSet, Letters, letter};

use super::wire::{Agreement, PATH, Row, Scorecard};
use super::{BATCH, handle, tables};
use crate::access::tests::{NOW, run};
use crate::feedback::tests::Sqlite;
use crate::persona::Scoped;
use crate::tracings;

const EXPERT: &str = "auth0|expert";

/// `c` as v2 draws it, saved as an expert's tracing labeled `label`, each
/// stroke drawn end to start when `backwards`.
fn traced(c: char, label: Label, backwards: bool) -> String {
    let letters = Letters::of(LetterSet::Ideal);
    let mut strokes = letter(letters, c).unwrap().points();
    if backwards {
        for stroke in &mut strokes {
            stroke.reverse();
        }
    }
    let path: Vec<serde_json::Value> = strokes
        .iter()
        .flat_map(|stroke| {
            let last = stroke.len() - 1;
            stroke.iter().enumerate().map(move |(i, (x, y))| match i {
                0 => serde_json::json!({"x": x, "y": y, "type": "start"}),
                i if i == last => serde_json::json!({"x": x, "y": y, "type": "end"}),
                _ => serde_json::json!({"x": x, "y": y}),
            })
        })
        .collect();
    let recording = serde_json::json!({
        "boundary": {"capLine": 0, "baseLine": 100},
        "path": path,
    });
    let tracing = LabelledTracing::new(&c.to_string(), "Tracing", label, &recording.to_string())
        .unwrap()
        .with_lettering(letters.version());
    serde_json::to_string(&tracing).unwrap()
}

fn upload(db: &Sqlite, files: &[String]) {
    let files: Vec<_> = files
        .iter()
        .map(|text| serde_json::json!({"name": "a.json", "text": text}))
        .collect();
    let body = serde_json::json!({ "files": files }).to_string();
    let answer = run(tracings::handle(db, EXPERT, "POST", &body, NOW));
    assert_eq!(answer.status, 200, "{}", answer.body);
}

fn read(db: &Sqlite) -> Scorecard {
    let answer = run(handle(db));
    assert_eq!(answer.status, 200, "{}", answer.body);
    serde_json::from_str(&answer.body).unwrap()
}

/// Keeps `n` right tracings of an `a`, as an upload before the scores did.
fn unscored(db: &Sqlite, n: u32) {
    let file = traced('a', Label::Right, false);
    for i in 0..n {
        db.write_sql(&format!(
            "INSERT INTO blue_eel_tracings
             (id, version, aligned, expression, technique, label, file, uploaded_by, at, state)
             VALUES ('t{i:04}', 'v2', 0, 'a', 'Tracing', 'right', '{file}', '{EXPERT}', {i}, 'new')"
        ));
    }
}

#[test]
fn the_migration_is_the_table() {
    assert_eq!(
        include_str!("../../migrations/0027_blue_eel_tracing_scores.sql"),
        tables::migration().unwrap(),
        "regenerate the migration from scorecard::tables::migration()"
    );
}

#[test]
fn each_upload_is_scored_by_both_checks_as_it_is_kept() {
    let db = Sqlite::new();
    upload(
        &db,
        &[
            traced('o', Label::Right, false),
            traced('o', Label::Wrong(Wrong::Direction), true),
            // An expert who calls a good o wrong disagrees with the check.
            traced('o', Label::Wrong(Wrong::Shape), false),
            // And one who calls a backwards o right.
            traced('o', Label::Right, true),
            traced('b', Label::Right, false),
        ],
    );
    assert_eq!(db.count("blue_eel_tracing_scores"), 5);
    let scorecard = read(&db);
    assert_eq!(scorecard.waiting, 0);
    let letters: Vec<&str> = scorecard
        .rows
        .iter()
        .map(|r| r.expression.as_str())
        .collect();
    assert_eq!(letters, ["b", "o"]);
    let o = &scorecard.rows[1];
    assert_eq!((o.version.as_str(), o.aligned), ("v2", false));
    assert_eq!((o.right, o.wrong), (2, 2));
    let curves = Agreement {
        agreed: 2,
        wrong_passes: 1,
        wrong_misses: 1,
    };
    assert_eq!(o.curves, curves);
    let all = |a: Agreement| a.agreed + a.wrong_passes + a.wrong_misses;
    assert_eq!(all(o.points), 4);
}

#[test]
fn it_answers_counts_and_nothing_else() {
    let db = Sqlite::new();
    upload(&db, &[traced('a', Label::Right, false)]);
    let body = run(handle(&db)).body;
    let id = db.dump("blue_eel_tracings");
    let id = id.split('"').nth(1).unwrap();
    for never in [EXPERT, id, "recording", "path", "uploaded_by", "file"] {
        assert!(!body.contains(never), "{never} in {body}");
    }
    let scores = db.dump("blue_eel_tracing_scores");
    assert!(scores.contains(id) && !scores.contains(EXPERT));
}

#[test]
fn older_tracings_are_scored_a_batch_a_read_and_only_once() {
    let db = Sqlite::new();
    unscored(&db, BATCH + 3);
    let first = read(&db);
    assert_eq!(first.waiting, 3);
    assert_eq!(first.rows[0].right, BATCH);
    let second = read(&db);
    assert_eq!(second.waiting, 0);
    assert_eq!(second.rows[0].right, BATCH + 3);
    // A kept result is never worked out again.
    db.write_sql("UPDATE blue_eel_tracing_scores SET curves = 0 WHERE tracing_id = 't0000'");
    assert_eq!(read(&db).rows[0].curves.wrong_misses, 1);
}

#[test]
fn a_change_to_the_checks_scores_every_tracing_again() {
    let db = Sqlite::new();
    unscored(&db, 2);
    read(&db);
    db.write_sql("UPDATE blue_eel_tracing_scores SET checks = 'older', curves = 0");
    let again = read(&db);
    assert_eq!((again.waiting, again.rows[0].curves.agreed), (0, 2));
    assert_eq!(db.count("blue_eel_tracing_scores"), 2);
    assert!(!db.dump("blue_eel_tracing_scores").contains("older"));
}

#[test]
fn a_spent_day_still_answers_and_keeps_nothing() {
    let db = Sqlite::with_budget(1);
    unscored(&db, 2);
    let scorecard = read(&db);
    assert_eq!((scorecard.waiting, scorecard.rows[0].right), (0, 2));
    assert_eq!(db.count("blue_eel_tracing_scores"), 0);
}

#[test]
fn a_deleted_tracing_takes_its_score_with_it() {
    let db = Sqlite::new();
    unscored(&db, 2);
    read(&db);
    db.write_sql("DELETE FROM blue_eel_tracings WHERE id = 't0000'");
    assert_eq!(db.count("blue_eel_tracing_scores"), 1);
    assert_eq!(read(&db).rows[0].right, 1);
}

/// A persona sees sample rows only (`crate::persona`), so its scorecard never
/// counts a real tracing, and a real one never counts a sample.
#[test]
fn a_persona_and_a_real_session_never_count_each_others_tracings() {
    let db = Sqlite::with_personas();
    unscored(&db, 2);
    let rights = |persona| {
        let answer = run(handle(&Scoped::new(&db, persona)));
        let scorecard: Scorecard = serde_json::from_str(&answer.body).unwrap();
        scorecard.rows.iter().map(|r| r.right).sum::<u32>()
    };
    assert_eq!((rights(false), rights(true)), (2, 0));
    db.write_sql("UPDATE blue_eel_tracings SET sample = 1 WHERE id = 't0000'");
    assert_eq!((rights(false), rights(true)), (1, 1));
}

#[test]
fn no_tracings_is_an_empty_scorecard() {
    let empty = Scorecard {
        rows: vec![],
        waiting: 0,
    };
    assert_eq!(read(&Sqlite::new()), empty);
}

/// The app's copy of the wire types reads the same file.
#[test]
fn the_wire_file_is_what_the_worker_sends() {
    assert_eq!(PATH, "/api/tracings/scorecard");
    let file = include_str!("../../tests/scorecard-wire.json");
    let wire: Scorecard = serde_json::from_str(file).unwrap();
    let sent = serde_json::to_value(&wire).unwrap();
    assert_eq!(
        sent,
        serde_json::from_str::<serde_json::Value>(file).unwrap()
    );
    let a: &Row = &wire.rows[1];
    assert_eq!((a.expression.as_str(), a.right + a.wrong), ("a", 11));
}

/// The load evals measure reading kept scores, not scoring.
#[test]
fn the_load_evals_seed_scores_by_todays_checks() {
    let seed = include_str!("../../perf/seed.sql");
    assert!(
        seed.contains(&format!("'{CHECKS}'")),
        "put {CHECKS} in perf/seed.sql's blue_eel_tracing_scores"
    );
}
