//! What fans send, checked and kept on `SQLite`, the engine D1 runs.

use feedback_worker::Outcome as Feedback;
use product_db::{Statement, Value};
use rusqlite::types::Value as Sql;
use rusqlite::{Connection, params_from_iter};

use super::*;

const SITE: &str = "https://bear-down.jimhillr.com";
/// 2026-12-23T00:00:00Z.
const NOW: u64 = 1_797_984_000;
const SEEN: &str = r#"{"arm":"a","season":2026,"week":16,"tab":"playoffs","team":"KC"}"#;

fn send(extra: &[(&str, &str)], body: &str) -> Outcome {
    let header = |name: &str| {
        extra
            .iter()
            .chain(&[
                ("origin", SITE),
                ("sec-fetch-site", "same-origin"),
                ("content-type", "application/json"),
            ])
            .find(|(key, _)| *key == name)
            .map(|(_, value)| (*value).to_owned())
    };
    check("POST", SITE, header, body.as_bytes(), NOW)
}

fn database() -> Connection {
    let db = Connection::open_in_memory().unwrap();
    // The database already has the record's tables and the budget table.
    db.execute_batch(include_str!("../../migrations/0001_bear_down_record.sql"))
        .unwrap();
    db.execute_batch(include_str!("../../migrations/0005_bear_down_feedback.sql"))
        .unwrap();
    db
}

fn run(db: &Connection, insert: &Insert) {
    let statement = Statement::insert(insert).unwrap();
    let values: Vec<Sql> = statement
        .values()
        .iter()
        .map(|v| match v {
            Value::Text(t) => Sql::Text(t.clone()),
            Value::Int(n) => Sql::Integer(*n),
            Value::Real(n) => Sql::Real(*n),
            Value::Null => Sql::Null,
        })
        .collect();
    db.execute(statement.sql(), params_from_iter(values))
        .unwrap();
}

#[test]
fn the_migration_is_the_one_committed() {
    assert_eq!(
        migration().unwrap(),
        include_str!("../../migrations/0005_bear_down_feedback.sql"),
        "regenerate migrations/0005_bear_down_feedback.sql from fans::migration()"
    );
}

#[test]
fn a_disagreement_is_kept_with_what_the_page_showed() {
    let body = r#"{"product":"bear-down","build":"abc1234","page":"/","topic":"verdict",
        "note":"It mattered","about":{"item":"KC.playoffs.2026_16_PHI_DAL",
        "shown":"doesnt_matter","variant":"a"}}"#;
    let header = |name: &str| (name == "content-type").then(|| "application/json".to_owned());
    let kept = feedback_worker::check(&FEEDBACK_CONFIG, "POST", SITE, header, body.as_bytes());
    let Feedback::Keep(feedback) = kept else {
        panic!("{kept:?}");
    };
    let db = database();
    run(&db, &feedback_worker::insert(&feedback, "row", 1));
    let row: (String, String, String, String) = db
        .query_row(
            "SELECT note, about_item, about_shown, variant FROM feedback",
            [],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
        )
        .unwrap();
    assert_eq!(
        row,
        (
            "It mattered".to_owned(),
            "KC.playoffs.2026_16_PHI_DAL".to_owned(),
            "doesnt_matter".to_owned(),
            "a".to_owned()
        )
    );
    // Another product's feedback is refused (FDBK-011).
    let other = body.replace("bear-down", "blue-eel");
    assert!(matches!(
        feedback_worker::check(&FEEDBACK_CONFIG, "POST", SITE, header, other.as_bytes()),
        Feedback::Refuse { status: 400, .. }
    ));
}

#[test]
fn exposures_are_only_counted_by_day() {
    let Outcome::Count(seen) = send(&[], SEEN) else {
        panic!("a real exposure should count");
    };
    let db = database();
    run(&db, &seen.insert(NOW));
    run(&db, &seen.insert(NOW + 3600));
    run(&db, &seen.insert(NOW + time::DAY));
    let mut rows = db
        .prepare("SELECT day, seen FROM exposures ORDER BY day")
        .unwrap();
    let rows: Vec<(i64, i64)> = rows
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
        .unwrap()
        .map(Result::unwrap)
        .collect();
    let day = i64::try_from(NOW / time::DAY).unwrap();
    assert_eq!(rows, [(day, 2), (day + 1, 1)]);
}

#[test]
fn only_the_site_may_send_an_exposure() {
    for (header, value) in [
        ("origin", "https://evil.example"),
        ("sec-fetch-site", "same-site"),
    ] {
        assert!(matches!(
            send(&[(header, value)], SEEN),
            Outcome::Refuse(403, _)
        ));
    }
    assert!(matches!(
        send(&[("content-type", "text/plain")], SEEN),
        Outcome::Refuse(415, _)
    ));
    assert!(matches!(
        check("GET", SITE, |_| None, b"", NOW),
        Outcome::Refuse(405, _)
    ));
    let long = format!("{SEEN}{}", " ".repeat(MAX_EXPOSURE_BODY));
    assert!(matches!(send(&[], &long), Outcome::Refuse(413, _)));
}

#[test]
fn an_exposure_names_a_real_ranking_and_nothing_else() {
    for (from, to) in [
        (r#""arm":"a""#, r#""arm":"c""#),
        ("2026", "2024"),
        ("2026", "2027"),
        ("2026", "65535"),
        (r#""week":16"#, r#""week":0"#),
        (r#""week":16"#, r#""week":23"#),
        ("playoffs", "afc_west"),
        ("KC", "kc"),
        ("KC", "OAK"),
        (r#""team":"KC""#, r#""team":"KC","id":"u1""#),
    ] {
        let body = SEEN.replace(from, to);
        assert_ne!(body, SEEN);
        assert!(
            matches!(send(&[], &body), Outcome::Refuse(400, _)),
            "{body}"
        );
    }
    // January's playoffs belong to last year's season.
    assert!(matches!(
        send(&[], &SEEN.replace("2026", "2025")),
        Outcome::Count(_)
    ));
}

#[test]
fn opted_out_and_synthetic_exposures_are_not_counted() {
    for header in [
        ("dnt", "1"),
        ("sec-gpc", "1"),
        ("x-jimhillr-synthetic", "1"),
        ("user-agent", "HeadlessChrome jimhillr-evals"),
    ] {
        assert_eq!(send(&[header], SEEN), Outcome::Drop, "{header:?}");
    }
}

/// A script that fills the fans' share of the day leaves the published
/// record its own.
#[test]
fn fans_leave_the_record_room_to_write() {
    assert!(within_day(0));
    assert!(!within_day(FAN_ROWS_PER_DAY));
    let left = product_db::budget::ROWS_WRITTEN_PER_DAY - FAN_ROWS_PER_DAY;
    let looks_a_day = time::DAY / crate::record::RECORD_EVERY;
    let rows_a_build = 1 + product_db::budget::rows_per_write(&crate::record::RECORD);
    assert!(looks_a_day * rows_a_build < left);
}
