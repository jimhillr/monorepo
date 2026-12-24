//! Every statement the builders make is one plain statement on one table,
//! hand-written SQL is refused, and user text is never written into SQL.

use crate::budget;
use crate::query::Params;
use crate::{
    Delete, Error, Insert, MAX_ANY_OF, Op, Order, Select, Statement, Update, Value, check_statement,
};

use super::sqlite::{db, rows, run};
use super::tables::{FEEDBACK, NOTES};

/// Every shape the builders make: each op, order, limit, count, columns,
/// upserts, and the budget statements.
fn every_shape() -> Vec<Statement> {
    let mut out = Vec::new();
    for op in Op::ALL {
        out.push(Statement::select(&Select::all(&FEEDBACK).filter("topic", op, "x")).unwrap());
        out.push(
            Statement::select(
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
        out.push(Statement::select(&Select::all(&NOTES).filter("score", op, 1.5).count()).unwrap());
        out.push(
            Statement::update(
                &Update::rows(&FEEDBACK)
                    .set("note", None::<&str>)
                    .filter("id", op, "a"),
            )
            .unwrap(),
        );
        out.push(Statement::delete(&Delete::rows(&NOTES).filter("id", op, 1)).unwrap());
    }
    for ids in [vec![], vec!["a"], vec!["a", "b", "c"]] {
        let listed = Select::all(&FEEDBACK).any_of("id", ids);
        out.push(Statement::select(&listed).unwrap());
        out.push(Statement::select(&listed.filter("rating", Op::Ge, 3).limit(9)).unwrap());
    }
    out.push(Statement::select(&Select::all(&FEEDBACK)).unwrap());
    out.push(Statement::select(&Select::all(&FEEDBACK).limit(1)).unwrap());
    out.push(Statement::select(&Select::all(&FEEDBACK).order_by("id", Order::Asc)).unwrap());
    out.push(Statement::update(&Update::rows(&NOTES).set("body", "b").set("score", 2.0)).unwrap());
    out.push(Statement::delete(&Delete::rows(&FEEDBACK)).unwrap());
    let insert = Insert::row(&FEEDBACK)
        .value("id", "a")
        .value("topic", "t")
        .value("created_at", 1);
    out.push(Statement::insert(&insert).unwrap());
    out.push(Statement::insert(&insert.clone().or_update(&["topic", "note"])).unwrap());
    out.push(Statement::insert(&insert.clone().or_update(&[])).unwrap());
    out.push(Statement::insert(&insert.or_add(&["created_at"])).unwrap());
    out.push(Statement::insert(&Insert::row(&NOTES).value("id", 1)).unwrap());
    out.push(budget::charge(1, 2, 3).unwrap());
    out.push(budget::top_up(1, 2).unwrap());
    out.push(budget::used(1).unwrap());
    out
}

#[test]
fn test_every_statement_passes_the_check_and_runs() {
    let db = db();
    let shapes = every_shape();
    assert!(shapes.len() > 40);
    for statement in &shapes {
        check_statement(statement).unwrap();
        let sql = statement.sql();
        let prepared = db.prepare(sql).unwrap();
        assert_eq!(
            prepared.parameter_count(),
            statement.values().len(),
            "{sql}"
        );
    }
}

fn statement(sql: &str, values: usize) -> Statement {
    Statement::build(|p: &mut Params| {
        for i in 0..values {
            p.push(Value::Int(i64::try_from(i).unwrap()));
        }
        Ok(sql.to_owned())
    })
    .unwrap_or_else(|_| panic!("refused: {sql}"))
}

#[test]
fn test_hand_written_sql_is_refused() {
    let refused = [
        ("SELECT id FROM feedback WHERE id = ?1 OR 1 = 1", 1),
        (
            "SELECT id FROM feedback WHERE id IN (SELECT id FROM notes)",
            0,
        ),
        ("SELECT id FROM feedback UNION SELECT id FROM notes", 0),
        ("SELECT id FROM feedback JOIN notes", 0),
        ("SELECT id FROM feedback, notes", 0),
        ("SELECT id FROM feedback; DELETE FROM notes", 0),
        ("SELECT id FROM feedback -- x", 0),
        ("SELECT id FROM feedback WHERE note = 'x'", 0),
        ("SELECT id FROM feedback WHERE id = ?2", 1),
        ("SELECT id FROM feedback WHERE id = ?1", 2),
        ("INSERT INTO feedback (id) SELECT id FROM notes", 0),
        ("PRAGMA table_info(feedback)", 0),
        ("WITH x AS (SELECT 1) SELECT id FROM feedback", 0),
        ("ATTACH DATABASE ?1 AS y", 1),
        ("DROP TABLE feedback", 0),
        ("UPDATE feedback SET note = ?1 FROM notes", 1),
        ("", 0),
    ];
    for (sql, n) in refused {
        let result = Statement::build(|p: &mut Params| {
            for _ in 0..n {
                p.push(Value::Null);
            }
            Ok(sql.to_owned())
        });
        assert!(matches!(result, Err(Error::Refused { .. })), "{sql}");
    }
    statement("DELETE FROM feedback WHERE id = ?1", 1);
}

#[test]
fn test_unknown_columns_are_refused() {
    let unknown = |r: Result<Statement, Error>| matches!(r, Err(Error::UnknownColumn { .. }));
    assert!(unknown(Statement::select(&Select::all(&FEEDBACK).filter(
        "x",
        Op::Eq,
        1
    ))));
    assert!(unknown(Statement::select(
        &Select::all(&FEEDBACK).any_of("x", [1])
    )));
    assert!(unknown(Statement::select(
        &Select::all(&FEEDBACK).columns(&["id; DROP"])
    )));
    assert!(unknown(Statement::select(
        &Select::all(&FEEDBACK).order_by("nope", Order::Asc)
    )));
    assert!(unknown(Statement::insert(
        &Insert::row(&FEEDBACK).value("x", 1)
    )));
    assert!(unknown(Statement::update(
        &Update::rows(&FEEDBACK).set("x", 1)
    )));
    assert!(unknown(Statement::delete(&Delete::rows(&FEEDBACK).filter(
        "x",
        Op::Eq,
        1
    ))));
    assert!(Statement::insert(&Insert::row(&FEEDBACK)).is_err());
    assert!(Statement::update(&Update::rows(&FEEDBACK)).is_err());
    assert!(Statement::insert(&Insert::row(&NOTES).value("id", 1).value("id", 2)).is_err());
}

#[test]
fn test_filters_order_limit_and_upserts() {
    let db = db();
    for (id, rating, at) in [("a", Some(5), 3), ("b", None, 1), ("c", Some(2), 2)] {
        let insert = Insert::row(&FEEDBACK)
            .value("id", id)
            .value("topic", "help")
            .value("rating", rating.map(i64::from))
            .value("created_at", at);
        run(&db, &Statement::insert(&insert).unwrap());
    }
    let ids = |q: Select| rows(&db, &q.columns(&["id"]));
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

    let upsert = Insert::row(&FEEDBACK)
        .value("id", "a")
        .value("topic", "idea")
        .value("note", "again")
        .value("created_at", 6)
        .or_update(&["note"]);
    run(&db, &Statement::insert(&upsert).unwrap());
    run(&db, &Statement::insert(&upsert).unwrap());
    let a = Select::all(&FEEDBACK)
        .columns(&["topic", "note"])
        .filter("id", Op::Eq, "a");
    assert_eq!(rows(&db, &a), ["help|again"]);
    run(
        &db,
        &Statement::delete(&Delete::rows(&FEEDBACK).filter("id", Op::Eq, "a")).unwrap(),
    );
    assert_eq!(rows(&db, &Select::all(&FEEDBACK).count()), ["2"]);
}

#[test]
fn test_any_of_reads_the_rows_listed_and_refuses_too_many() {
    let db = db();
    for (id, at) in [("a", 3), ("b", 1), ("c", 2)] {
        let insert = Insert::row(&FEEDBACK)
            .value("id", id)
            .value("topic", "help")
            .value("created_at", at);
        run(&db, &Statement::insert(&insert).unwrap());
    }
    let ids = |q: Select| rows(&db, &q.columns(&["id"]).order_by("id", Order::Asc));
    let listed = |ids: &[&str]| Select::all(&FEEDBACK).any_of("id", ids.iter().copied());
    assert_eq!(ids(listed(&["c", "a", "nobody", "a"])), ["a", "c"]);
    assert_eq!(
        ids(listed(&["c", "a"]).filter("created_at", Op::Gt, 2)),
        ["a"]
    );
    assert_eq!(ids(listed(&[])), Vec::<String>::new());
    let evil = listed(&["a') OR 1 = 1 --"]);
    assert!(!Statement::select(&evil).unwrap().sql().contains("OR"));
    assert_eq!(ids(evil), Vec::<String>::new());
    let of = |n: usize| Statement::select(&Select::all(&NOTES).any_of("id", vec![1; n]));
    assert!(of(MAX_ANY_OF).is_ok());
    assert!(matches!(of(MAX_ANY_OF + 1), Err(Error::BadQuery { .. })));
}

#[test]
fn test_or_add_counts_on_the_row_it_finds() {
    let db = db();
    let seen = Insert::row(&FEEDBACK)
        .value("id", "a")
        .value("topic", "t")
        .value("created_at", 2)
        .or_add(&["created_at"]);
    for _ in 0..3 {
        run(&db, &Statement::insert(&seen).unwrap());
    }
    let all = Select::all(&FEEDBACK).columns(&["id", "created_at"]);
    assert_eq!(rows(&db, &all), ["a|6"]);
    let unknown = seen.or_add(&["nope"]);
    assert!(Statement::insert(&unknown).is_err());
}

#[test]
fn test_user_text_is_bound_not_written_into_sql() {
    let db = db();
    let evil = "x'); DELETE FROM feedback; --";
    let insert = Insert::row(&FEEDBACK)
        .value("id", evil)
        .value("topic", evil)
        .value("created_at", 1);
    let statement = Statement::insert(&insert).unwrap();
    assert!(!statement.sql().contains("DELETE"));
    run(&db, &statement);
    assert_eq!(
        rows(&db, &Select::all(&FEEDBACK).columns(&["topic"])),
        [evil]
    );
}
