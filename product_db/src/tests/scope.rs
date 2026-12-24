//! A [`Scope`] keeps each side to its own rows: under `sample = 1` no
//! statement reads, changes or deletes a `sample = 0` row, and the other
//! way round, upserts included.

use crate::{Delete, Insert, Op, Scope, Select, Statement, Update, Write, check_statement};

use super::sqlite::{db, rows, rows_of, write};
use super::tables::{FEEDBACK, NOTES};

const COVERED: &[&str] = &["feedback"];

fn real() -> Scope {
    Scope::new("sample", 0, COVERED)
}

fn sample() -> Scope {
    Scope::new("sample", 1, COVERED)
}

fn with_sample_column() -> rusqlite::Connection {
    let db = db();
    db.execute_batch("ALTER TABLE feedback ADD COLUMN sample INTEGER NOT NULL DEFAULT 0;")
        .unwrap();
    db
}

fn add(scope: &Scope, id: &str) -> Write {
    scope.write(&Write::Insert(
        Insert::row(&FEEDBACK)
            .value("id", id)
            .value("topic", "t")
            .value("created_at", 1),
    ))
}

fn ids(db: &rusqlite::Connection, scope: &Scope) -> Vec<String> {
    rows(db, &scope.select(&Select::all(&FEEDBACK).columns(&["id"])))
}

#[test]
fn test_each_scope_reads_only_its_own_rows() {
    let mut db = with_sample_column();
    write(&mut db, 1, 100, &[add(&real(), "r1"), add(&sample(), "s1")]).unwrap();
    assert_eq!(ids(&db, &real()), ["r1"]);
    assert_eq!(ids(&db, &sample()), ["s1"]);
    let either = Select::all(&FEEDBACK)
        .columns(&["id"])
        .any_of("id", ["r1", "s1"]);
    assert_eq!(rows(&db, &sample().select(&either)), ["s1"]);
    let count = sample().select(&Select::all(&FEEDBACK).count());
    assert_eq!(rows(&db, &count), ["1"]);
}

#[test]
fn test_a_scope_never_changes_or_deletes_the_other_side() {
    let mut db = with_sample_column();
    write(&mut db, 1, 100, &[add(&real(), "r1"), add(&sample(), "s1")]).unwrap();
    let every_note = Write::Update(Update::rows(&FEEDBACK).set("note", "x"));
    let every_row = Write::Delete(Delete::rows(&FEEDBACK));
    write(&mut db, 1, 100, &sample().writes(&[every_note])).unwrap();
    let notes = Select::all(&FEEDBACK).columns(&["id", "note"]);
    assert_eq!(rows(&db, &real().select(&notes)), ["r1|NULL"]);
    write(&mut db, 1, 100, &sample().writes(&[every_row])).unwrap();
    assert_eq!(ids(&db, &real()), ["r1"]);
    assert_eq!(ids(&db, &sample()), Vec::<String>::new());
}

#[test]
fn test_a_pinned_upsert_never_updates_the_other_sides_row() {
    let mut db = with_sample_column();
    write(&mut db, 1, 100, &[add(&real(), "r1")]).unwrap();
    let upsert = Write::Insert(
        Insert::row(&FEEDBACK)
            .value("id", "r1")
            .value("topic", "taken")
            .value("created_at", 2)
            .or_update(&["topic"]),
    );
    write(
        &mut db,
        1,
        100,
        &sample().writes(std::slice::from_ref(&upsert)),
    )
    .unwrap();
    let topic = Select::all(&FEEDBACK)
        .columns(&["topic"])
        .filter("id", Op::Eq, "r1");
    assert_eq!(rows(&db, &real().select(&topic)), ["t"]);
    assert_eq!(rows(&db, &sample().select(&topic)), Vec::<String>::new());
    // The same side's upsert still updates its own row.
    write(&mut db, 1, 100, &real().writes(&[upsert])).unwrap();
    assert_eq!(rows(&db, &real().select(&topic)), ["taken"]);
}

#[test]
fn test_tables_not_covered_are_left_as_they_are() {
    let query = Select::all(&NOTES).filter("id", Op::Eq, 1);
    assert_eq!(sample().select(&query), query);
    let delete = Write::Delete(Delete::rows(&NOTES));
    assert_eq!(sample().write(&delete), delete);
}

#[test]
fn test_every_pinned_shape_passes_the_check() {
    let db = with_sample_column();
    let shapes = [
        Statement::select(&sample().select(&Select::all(&FEEDBACK))).unwrap(),
        Statement::select(
            &sample().select(
                &Select::all(&FEEDBACK)
                    .filter("topic", Op::Eq, "a")
                    .filter("rating", Op::IsNull, 0)
                    .limit(3),
            ),
        )
        .unwrap(),
        Statement::update(&match sample().write(&Write::Update(
            Update::rows(&FEEDBACK)
                .set("note", "n")
                .filter("id", Op::Eq, "a"),
        )) {
            Write::Update(q) => q,
            _ => unreachable!(),
        })
        .unwrap(),
        Statement::insert(&match add(&sample(), "a") {
            Write::Insert(q) => q.or_update(&["topic"]),
            _ => unreachable!(),
        })
        .unwrap(),
    ];
    for statement in &shapes {
        check_statement(statement).unwrap();
        assert!(statement.sql().contains("sample"), "{}", statement.sql());
        let _ = rows_of(&db, statement);
    }
    assert_eq!(
        shapes[1].sql(),
        "SELECT id, topic, rating, note, created_at FROM feedback WHERE sample = ?1 AND topic = ?2 AND rating IS NULL LIMIT 3"
    );
}

#[test]
fn test_the_column_can_only_be_set_through_the_scope() {
    let insert = Insert::row(&FEEDBACK).value("id", "a").value("sample", 1);
    assert!(Statement::insert(&insert).is_err());
    let update = Update::rows(&FEEDBACK).set("sample", 1);
    assert!(Statement::update(&update).is_err());
}
