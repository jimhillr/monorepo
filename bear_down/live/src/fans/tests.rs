//! What fans send, checked and kept on `SQLite`, the engine D1 runs.

use feedback_worker::Outcome as Feedback;
use product_db::{Statement, Value};
use rusqlite::types::Value as Sql;
use rusqlite::{Connection, params_from_iter};

use super::*;
use feedback_worker::retention::{KEEP_DAYS, PAGE, SentAt, delete_through, expired};

const SITE: &str = "https://bear-down.jimhillr.com";
/// 2026-12-23T00:00:00Z.
const NOW: u64 = 1_797_984_000;
const SEEN: &str = r#"{"arm":"a","season":2026,"week":16,"team":"KC"}"#;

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
    execute(db, &Statement::insert(insert).unwrap());
}

fn execute(db: &Connection, statement: &Statement) -> usize {
    db.execute(statement.sql(), params_from_iter(bound(statement)))
        .unwrap()
}

fn bound(statement: &Statement) -> Vec<Sql> {
    statement
        .values()
        .iter()
        .map(|v| match v {
            Value::Text(t) => Sql::Text(t.clone()),
            Value::Int(n) => Sql::Integer(*n),
            Value::Real(n) => Sql::Real(*n),
            Value::Null => Sql::Null,
        })
        .collect()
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
        "note":"It mattered","about":{"item":"KC.2026_16_PHI_DAL",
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
            "KC.2026_16_PHI_DAL".to_owned(),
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

/// BEAR-030: the Threats list's disagreement is its own topic, kept with
/// the team, the week and the order the page showed, and no A/B arm.
#[test]
fn a_disagreement_with_the_threats_is_kept_with_the_order_shown() {
    let body = r#"{"product":"bear-down","build":"abc1234","page":"/threats","topic":"threats",
        "note":"The Vikings are too low","about":{"item":"CHI.2026_17.threats",
        "shown":"SF-MIN"}}"#;
    let header = |name: &str| (name == "content-type").then(|| "application/json".to_owned());
    let kept = feedback_worker::check(&FEEDBACK_CONFIG, "POST", SITE, header, body.as_bytes());
    let Feedback::Keep(feedback) = kept else {
        panic!("{kept:?}");
    };
    let db = database();
    run(&db, &feedback_worker::insert(&feedback, "row", 1));
    let row: (String, String, String, String) = db
        .query_row(
            "SELECT topic, note, about_item, about_shown FROM feedback",
            [],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
        )
        .unwrap();
    assert_eq!(
        row,
        (
            "threats".to_owned(),
            "The Vikings are too low".to_owned(),
            "CHI.2026_17.threats".to_owned(),
            "SF-MIN".to_owned()
        )
    );
    // A topic the page doesn't have is refused.
    let other = body.replace("\"topic\":\"threats\"", "\"topic\":\"rivals\"");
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
fn an_exposure_names_a_real_guide_and_nothing_else() {
    for (from, to) in [
        (r#""arm":"a""#, r#""arm":"c""#),
        ("2026", "2024"),
        ("2026", "2027"),
        ("2026", "65535"),
        (r#""week":16"#, r#""week":0"#),
        (r#""week":16"#, r#""week":23"#),
        (r#""team""#, r#""tab":"afc_west","team""#),
        (r#""team""#, r#""tab":"picks","team""#),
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

/// A page loaded before there was one list still says which ranking it opened;
/// it counts under that name, and a page without one under `picks`.
#[test]
fn an_older_page_still_counts_the_ranking_it_names() {
    let db = database();
    for old in ["super_bowl", "playoffs", "nfc_north"] {
        let body = SEEN.replace(r#""team""#, &format!(r#""tab":"{old}","team""#));
        let Outcome::Count(seen) = send(&[], &body) else {
            panic!("{body} should count");
        };
        run(&db, &seen.insert(NOW));
    }
    let Outcome::Count(seen) = send(&[], SEEN) else {
        panic!("a real exposure should count");
    };
    run(&db, &seen.insert(NOW));
    let mut tabs = db
        .prepare("SELECT tab FROM exposures ORDER BY tab")
        .unwrap();
    let tabs: Vec<String> = tabs
        .query_map([], |r| r.get(0))
        .unwrap()
        .map(Result::unwrap)
        .collect();
    assert_eq!(tabs, ["nfc_north", "picks", "playoffs", "super_bowl"]);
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
    // The fans' share can be passed by one page of the sweep at most.
    let page = u64::from(PAGE) * product_db::budget::rows_per_write(&FEEDBACK);
    assert!(looks_a_day * rows_a_build + page < left);
}

/// Keeps `count` notes, sent a second apart from `from` (Unix seconds).
fn keep_notes(db: &Connection, from: u64, count: u64) {
    for i in 0..count {
        let sent = i64::try_from((from + i) * 1000).unwrap();
        run(
            db,
            &Insert::row(&FEEDBACK)
                .value("id", format!("{sent}"))
                .value("build", "abc1234")
                .value("page", "/")
                .value("topic", "verdict")
                .value("note", "It mattered")
                .value("created_at", sent),
        );
    }
}

/// One step of the sweep at `now`, as the Worker runs it: how many rows it
/// deleted, or `None` when nothing is old enough.
fn sweep_step(db: &Connection, now: u64) -> Option<usize> {
    let find = Statement::select(&expired(
        i64::try_from(now * 1000).unwrap(),
        Some(OLDER_PROMISE),
    ))
    .unwrap();
    let mut rows = db.prepare(find.sql()).unwrap();
    let old: Vec<SentAt> = rows
        .query_map(params_from_iter(bound(&find)), |r| {
            Ok(SentAt {
                created_at: r.get(0)?,
            })
        })
        .unwrap()
        .map(Result::unwrap)
        .collect();
    let last = *old.last()?;
    let delete = Statement::delete(&delete_through(last)).unwrap();
    Some(execute(db, &delete))
}

/// Well after the old promise's last feedback has gone: 2030-12-22.
const LATER: u64 = NOW + 4 * 365 * time::DAY;

/// Feedback sent while the page said 90 days goes at 90 days; what is sent
/// from then on stays 2 years.
#[test]
fn the_old_promise_stands_for_what_was_sent_under_it() {
    let until = u64::try_from(OLDER_PROMISE.until_ms).unwrap() / 1000;
    assert_eq!(time::format(until), "2026-12-28T00:00:00Z");
    let db = database();
    keep_notes(&db, until - 1, 2);
    let old_gone = until + u64::from(OLDER_PROMISE.days) * time::DAY;
    assert_eq!(sweep_step(&db, old_gone - 1), None);
    assert_eq!(sweep_step(&db, old_gone), Some(1));
    let new_gone = until + u64::from(KEEP_DAYS) * time::DAY;
    assert_eq!(sweep_step(&db, new_gone), None);
    assert_eq!(sweep_step(&db, new_gone + 1), Some(1));
}

/// The exposures are only counts, kept while the two versions are compared.
#[test]
fn a_sweep_leaves_the_counts() {
    let Outcome::Count(seen) = send(&[], SEEN) else {
        panic!("a real exposure should count");
    };
    let db = database();
    run(&db, &seen.insert(LATER - 1000 * time::DAY));
    keep_notes(&db, LATER - 1000 * time::DAY, 1);
    assert_eq!(sweep_step(&db, LATER), Some(1));
    let counted: i64 = db
        .query_row("SELECT COUNT(*) FROM exposures", [], |r| r.get(0))
        .unwrap();
    assert_eq!(counted, 1);
}

#[test]
fn a_finished_sweep_waits_for_the_next_utc_day() {
    let today = NOW / time::DAY;
    assert!(sweep_due(None, NOW));
    assert!(sweep_due(Some(today - 1), NOW));
    assert!(!sweep_due(Some(today), NOW));
    assert!(!sweep_due(Some(today), NOW + time::DAY - 1));
    assert!(sweep_due(Some(today), NOW + time::DAY));
    assert_eq!(swept_date(today).as_deref(), Some("2026-12-23"));
}

/// The privacy file and the guide promise what the sweep keeps.
#[test]
fn the_privacy_promise_is_what_the_sweep_does() {
    let kept = format!("bout {} years", KEEP_DAYS / 365);
    let old = format!("about {} days", OLDER_PROMISE.days);
    for text in [
        include_str!("../../../docs/privacy.toml"),
        include_str!("../../../docs/user/rooting-guide.md"),
    ] {
        assert!(text.contains(&kept));
        assert!(text.contains("December 28, 2026"));
        assert!(text.contains(&old));
    }
}
