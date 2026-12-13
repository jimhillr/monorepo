//! FDBK-011: every statement the library makes is scoped to its tenant,
//! hand-written SQL is refused, and one tenant never sees another's rows.

use crate::query::Params;
use crate::{Delete, Error, Insert, Op, Order, Select, Statement, Tenant, Update, Value};
use crate::{budget, check_scoped};

use super::sqlite::{db, rows, run, scope};
use super::tables::{FEEDBACK, NOTES};

/// Every shape the builders make: each op, order, limit, count, columns,
/// upserts, and the budget statements.
fn every_shape() -> Vec<Statement> {
    let s = scope("blue_eel");
    let mut out = Vec::new();
    for op in Op::ALL {
        out.push(
            s.select(&Select::all(&FEEDBACK).filter("topic", op, "x"))
                .unwrap(),
        );
        out.push(
            s.select(
                &Select::all(&FEEDBACK)
                    .columns(&["id", "note"])
                    .filter("rating", op, 3)
                    .filter("created_at", Op::Gt, 10)
                    .order_by("created_at", Order::Desc)
                    .order_by("id", Order::Asc)
                    .limit(50),
            )
            .unwrap(),
        );
        out.push(
            s.select(&Select::all(&NOTES).filter("score", op, 1.5).count())
                .unwrap(),
        );
        out.push(
            s.update(
                &Update::rows(&FEEDBACK)
                    .set("note", None::<&str>)
                    .filter("id", op, "a"),
            )
            .unwrap(),
        );
        out.push(s.delete(&Delete::rows(&NOTES).filter("id", op, 1)).unwrap());
    }
    out.push(s.select(&Select::all(&FEEDBACK)).unwrap());
    out.push(s.select(&Select::all(&FEEDBACK).limit(1)).unwrap());
    out.push(
        s.select(&Select::all(&FEEDBACK).order_by("id", Order::Asc))
            .unwrap(),
    );
    out.push(
        s.update(&Update::rows(&NOTES).set("body", "b").set("score", 2.0))
            .unwrap(),
    );
    out.push(s.delete(&Delete::rows(&FEEDBACK)).unwrap());
    let insert = Insert::row(&FEEDBACK)
        .value("id", "a")
        .value("topic", "t")
        .value("created_at", 1);
    out.push(s.insert(&insert).unwrap());
    out.push(
        s.insert(&insert.clone().or_update(&["topic", "note"]))
            .unwrap(),
    );
    out.push(s.insert(&insert.or_update(&[])).unwrap());
    out.push(s.insert(&Insert::row(&NOTES).value("id", 1)).unwrap());
    out.push(budget::charge(&s, 1, 2, 3).unwrap());
    out.push(budget::top_up(&s, 1, 2).unwrap());
    out.push(budget::used(&s, 1).unwrap());
    out
}

#[test]
fn test_every_statement_binds_the_tenant() {
    let tenant = Tenant::new("blue_eel").unwrap();
    let shapes = every_shape();
    assert!(shapes.len() > 40);
    for statement in &shapes {
        check_scoped(statement, &tenant).unwrap();
        assert_eq!(statement.values()[0], Value::Text("blue_eel".to_owned()));
        let sql = statement.sql();
        assert!(
            sql.contains("WHERE tenant = ?1")
                || sql.contains("(tenant, ") && sql.contains("VALUES (?1"),
            "{sql}"
        );
    }
}

#[test]
fn test_every_statement_runs_in_sqlite() {
    let db = db();
    for statement in every_shape() {
        let sql = statement.sql();
        if sql.starts_with("SELECT") {
            let prepared = db.prepare(sql).unwrap();
            assert_eq!(
                prepared.parameter_count(),
                statement.values().len(),
                "{sql}"
            );
        } else if sql.contains("INSERT INTO feedback (tenant, id, topic, created_at)")
            || !sql.starts_with("INSERT")
        {
            run(&db, &statement);
        }
    }
}

fn statement(sql: &str, tenant: &str) -> Statement {
    let mut params = Params::new(tenant);
    params.push(Value::Int(1));
    Statement::new(sql.to_owned(), params)
}

#[test]
fn test_hand_written_or_unscoped_sql_is_refused() {
    let tenant = Tenant::new("blue_eel").unwrap();
    let refused = [
        "SELECT id FROM feedback",
        "SELECT id FROM feedback WHERE id = ?2",
        "SELECT id FROM feedback WHERE id = ?2 AND tenant = ?1",
        "SELECT id FROM feedback WHERE tenant = ?1 OR 1 = 1",
        "SELECT id FROM feedback WHERE tenant = ?1 AND id IN (SELECT id FROM feedback)",
        "SELECT id FROM feedback WHERE tenant = ?1 UNION SELECT id FROM notes",
        "SELECT id FROM feedback JOIN notes WHERE tenant = ?1",
        "SELECT id FROM feedback WHERE tenant = ?1; DELETE FROM notes",
        "SELECT id FROM feedback WHERE tenant = ?1 -- x",
        "SELECT id FROM feedback WHERE tenant = ?1 AND note = 'x'",
        "SELECT id FROM feedback WHERE tenant = ?10",
        "SELECT id FROM feedback WHERE tenant = ?1 AND tenant = ?1",
        "SELECT id FROM feedback, notes WHERE tenant = ?1",
        "UPDATE feedback SET note = ?2",
        "UPDATE feedback SET note = ?2 WHERE id = ?3",
        "DELETE FROM feedback",
        "DELETE FROM feedback WHERE id = ?2",
        "INSERT INTO feedback (id, tenant) VALUES (?2, ?1)",
        "INSERT INTO feedback (tenant, id) VALUES (?2, ?1)",
        "INSERT INTO feedback (tenant, id) SELECT tenant, id FROM notes",
        "PRAGMA table_info(feedback)",
        "WITH x AS (SELECT 1) SELECT id FROM feedback WHERE tenant = ?1",
        "ATTACH DATABASE 'x' AS y",
        "DROP TABLE feedback",
        "",
    ];
    for sql in refused {
        assert!(
            matches!(
                check_scoped(&statement(sql, "blue_eel"), &tenant),
                Err(Error::Unscoped { .. })
            ),
            "{sql}"
        );
    }
    // The right SQL bound to another tenant is refused too.
    let other = statement("DELETE FROM feedback WHERE tenant = ?1", "bear_down");
    assert!(check_scoped(&other, &tenant).is_err());
    let ok = statement("DELETE FROM feedback WHERE tenant = ?1", "blue_eel");
    check_scoped(&ok, &tenant).unwrap();
}

#[test]
fn test_unknown_columns_are_refused() {
    let s = scope("blue_eel");
    let unknown = |r: Result<Statement, Error>| matches!(r, Err(Error::UnknownColumn { .. }));
    assert!(unknown(s.select(&Select::all(&FEEDBACK).filter(
        "tenant",
        Op::Eq,
        "bear_down"
    ))));
    assert!(unknown(
        s.select(&Select::all(&FEEDBACK).columns(&["id; DROP"]))
    ));
    assert!(unknown(
        s.select(&Select::all(&FEEDBACK).order_by("nope", Order::Asc))
    ));
    assert!(unknown(
        s.insert(&Insert::row(&FEEDBACK).value("tenant", "bear_down"))
    ));
    assert!(unknown(
        s.update(&Update::rows(&FEEDBACK).set("tenant", "bear_down"))
    ));
    assert!(unknown(s.delete(&Delete::rows(&FEEDBACK).filter(
        "x",
        Op::Eq,
        1
    ))));
    assert!(s.insert(&Insert::row(&FEEDBACK)).is_err());
    assert!(s.update(&Update::rows(&FEEDBACK)).is_err());
    assert!(
        s.insert(&Insert::row(&NOTES).value("id", 1).value("id", 2))
            .is_err()
    );
}

#[test]
fn test_one_tenant_never_reads_or_changes_another() {
    let db = db();
    let (blue, bear) = (scope("blue_eel"), scope("bear_down"));
    for (s, note) in [(&blue, "blue note"), (&bear, "bear note")] {
        let insert = Insert::row(&FEEDBACK)
            .value("id", "same-id")
            .value("topic", "help")
            .value("note", note)
            .value("created_at", 5);
        run(&db, &s.insert(&insert).unwrap());
    }
    let all = Select::all(&FEEDBACK).columns(&["note"]);
    assert_eq!(rows(&db, &blue, &all), ["blue note"]);
    assert_eq!(rows(&db, &bear, &all), ["bear note"]);

    // Updating and deleting every row of one tenant leaves the other alone.
    run(
        &db,
        &blue
            .update(&Update::rows(&FEEDBACK).set("note", "changed"))
            .unwrap(),
    );
    run(&db, &blue.delete(&Delete::rows(&NOTES)).unwrap());
    assert_eq!(rows(&db, &bear, &all), ["bear note"]);
    run(&db, &blue.delete(&Delete::rows(&FEEDBACK)).unwrap());
    assert_eq!(rows(&db, &blue, &all), Vec::<String>::new());
    assert_eq!(rows(&db, &bear, &all), ["bear note"]);

    // An upsert on the same key only ever meets the tenant's own row.
    let upsert = Insert::row(&FEEDBACK)
        .value("id", "same-id")
        .value("topic", "idea")
        .value("note", "blue again")
        .value("created_at", 6)
        .or_update(&["note"]);
    run(&db, &blue.insert(&upsert).unwrap());
    run(&db, &blue.insert(&upsert).unwrap());
    assert_eq!(rows(&db, &blue, &all), ["blue again"]);
    assert_eq!(rows(&db, &bear, &all), ["bear note"]);
    assert_eq!(rows(&db, &bear, &Select::all(&FEEDBACK).count()), ["1"]);
}

#[test]
fn test_filters_order_and_limit() {
    let db = db();
    let s = scope("blue_eel");
    for (id, rating, at) in [("a", Some(5), 3), ("b", None, 1), ("c", Some(2), 2)] {
        let insert = Insert::row(&FEEDBACK)
            .value("id", id)
            .value("topic", "help")
            .value("rating", rating.map(i64::from))
            .value("created_at", at);
        run(&db, &s.insert(&insert).unwrap());
    }
    let ids = |q: Select| rows(&db, &s, &q.columns(&["id"]));
    assert_eq!(
        ids(Select::all(&FEEDBACK).order_by("created_at", Order::Desc)),
        ["a", "c", "b"]
    );
    assert_eq!(
        ids(Select::all(&FEEDBACK).filter("rating", Op::IsNull, Value::Null)),
        ["b"]
    );
    assert_eq!(
        ids(Select::all(&FEEDBACK)
            .filter("rating", Op::Ge, 2)
            .order_by("id", Order::Asc)),
        ["a", "c"]
    );
    assert_eq!(
        ids(Select::all(&FEEDBACK)
            .order_by("created_at", Order::Asc)
            .limit(1)),
        ["b"]
    );
}

#[test]
fn test_user_text_is_bound_not_written_into_sql() {
    let db = db();
    let s = scope("blue_eel");
    let evil = "x'); DELETE FROM feedback; --";
    let insert = Insert::row(&FEEDBACK)
        .value("id", evil)
        .value("topic", evil)
        .value("created_at", 1);
    let statement = s.insert(&insert).unwrap();
    assert!(!statement.sql().contains("DELETE"));
    run(&db, &statement);
    assert_eq!(
        rows(&db, &s, &Select::all(&FEEDBACK).columns(&["topic"])),
        [evil]
    );
}
