//! Risk decision 0004, PRIV-301 to PRIV-303: a soft-deleted owner is
//! invisible to every `Select`, undo brings everything back, and the
//! sweep erases exactly the due owners and stops at the budget.

use rusqlite::Connection;

use crate::deletion::{self, Erase, Swept, UNDO_DAYS};
use crate::{
    Column, Error, Index, Insert, Kind, Op, Order, Select, Statement, Table, Write, WriteBatch,
    add_soft_delete, check_statement, migration,
};

use super::sqlite::{rows, rows_of, write};
use super::tables::{FEEDBACK, NOTES};

/// Owned, with the owner leading the key.
static PICTURES: Table = Table {
    name: "pictures",
    columns: &[
        Column::owner("owner_sub", Kind::Text),
        Column::new("id", Kind::Text),
        Column::new("title", Kind::Text),
        Column::new("made_at", Kind::Integer),
    ],
    key: &["owner_sub", "id"],
    indexes: &[],
};

/// Owned, with the owner leading an index.
static SETTINGS: Table = Table {
    name: "settings",
    columns: &[
        Column::new("id", Kind::Text),
        Column::owner("sub", Kind::Text),
        Column::new("value", Kind::Text),
    ],
    key: &["id"],
    indexes: &[Index {
        name: "settings_by_sub",
        columns: &["sub"],
    }],
};

static OWNED: [&Table; 2] = [&PICTURES, &SETTINGS];

const DAY: u64 = 86_400_000;
const BUDGET: u64 = 10_000;
const NONE: [String; 0] = [];

fn db() -> Connection {
    let db = Connection::open_in_memory().unwrap();
    db.execute_batch(&migration(&[&PICTURES, &SETTINGS, &NOTES]).unwrap())
        .unwrap();
    db
}

fn day_of(now: u64) -> u64 {
    crate::budget::day(now)
}

/// Two pictures and a setting for each owner.
fn seed(db: &mut Connection, owners: &[&str]) {
    for owner in owners {
        let writes: Vec<Write> = vec![
            Insert::row(&PICTURES)
                .value("owner_sub", *owner)
                .value("id", "p1")
                .value("title", "cat")
                .value("made_at", 1)
                .into(),
            Insert::row(&PICTURES)
                .value("owner_sub", *owner)
                .value("id", "p2")
                .value("title", "dog")
                .value("made_at", 2)
                .into(),
            Insert::row(&SETTINGS)
                .value("id", format!("s-{owner}"))
                .value("sub", *owner)
                .value("value", "dark")
                .into(),
        ];
        write(db, 0, BUDGET, &writes).unwrap();
    }
}

fn soft_delete(db: &mut Connection, owner: &str, now: u64, erase: Erase) -> Result<(), Error> {
    let writes = deletion::soft_delete(&OWNED, owner, &format!("rec-{owner}"), now, erase)?;
    write(db, day_of(now), BUDGET, &writes)
}

/// The sweep as `ProductDb::sweep` runs it, on SQLite.
fn sweep(db: &mut Connection, now: u64, budget: u64, limit: u32) -> Swept {
    let mut swept = Swept::default();
    for due in rows(db, &deletion::due(now, limit)) {
        let (id, owner) = due.split_once('|').unwrap();
        let used = rows_of(db, &crate::budget::used(day_of(now)).unwrap())
            .first()
            .map_or(0, |n| n.parse().unwrap());
        if !deletion::sweep_may_continue(used, budget) {
            swept.stopped_for_budget = true;
            break;
        }
        let writes = deletion::erase(&OWNED, id, owner, now).unwrap();
        match write(db, day_of(now), budget, &writes) {
            Ok(()) => swept.erased += 1,
            Err(Error::OverBudget { .. }) => {
                swept.stopped_for_budget = true;
                break;
            }
            Err(e) => panic!("{e}"),
        }
    }
    swept
}

/// Every shape of `Select` a product can make on the owned tables.
fn every_select(owner: &str) -> Vec<(Select, &'static str)> {
    vec![
        (Select::all(&PICTURES), "pictures"),
        (
            Select::all(&PICTURES).filter("owner_sub", Op::Eq, owner),
            "pictures",
        ),
        (
            Select::all(&PICTURES)
                .columns(&["title"])
                .filter("made_at", Op::Ge, 0)
                .order_by("made_at", Order::Desc)
                .limit(10),
            "pictures",
        ),
        (Select::all(&PICTURES).count(), "pictures"),
        (
            Select::all(&PICTURES).any_of("id", ["p1", "p2"]),
            "pictures",
        ),
        (
            Select::all(&PICTURES).any_of("owner_sub", [owner]),
            "pictures",
        ),
        (
            Select::all(&SETTINGS).filter("sub", Op::Eq, owner),
            "settings",
        ),
        (Select::all(&SETTINGS).count(), "settings"),
    ]
}

fn all_rows(db: &Connection, owner: &str) -> Vec<Vec<String>> {
    every_select(owner)
        .into_iter()
        .map(|(q, _)| rows(db, &q))
        .collect()
}

#[test]
fn test_migration_adds_deleted_at_and_records_only_for_owned_tables() {
    let owned = migration(&[&PICTURES, &SETTINGS]).unwrap();
    assert!(owned.contains("  deleted_at INTEGER,\n  PRIMARY KEY (owner_sub, id)"));
    assert!(owned.contains("CREATE TABLE IF NOT EXISTS product_db_deletions"));
    assert!(owned.contains("CREATE UNIQUE INDEX IF NOT EXISTS product_db_deletions_by_owner"));
    let db = db();
    db.execute_batch(&owned).unwrap(); // safe to run twice

    // A product with no owned tables gets the same migration as before.
    let plain = migration(&[&FEEDBACK, &NOTES]).unwrap();
    assert!(!plain.contains("deleted_at"));
    assert!(!plain.contains("product_db_deletions"));
}

#[test]
fn test_add_soft_delete_turns_it_on_for_an_existing_table() {
    static BEFORE: Table = Table {
        name: "settings",
        columns: &[
            Column::new("id", Kind::Text),
            Column::new("sub", Kind::Text),
            Column::new("value", Kind::Text),
        ],
        key: &["id"],
        indexes: &[Index {
            name: "settings_by_sub",
            columns: &["sub"],
        }],
    };
    let db = Connection::open_in_memory().unwrap();
    db.execute_batch(&migration(&[&BEFORE]).unwrap()).unwrap();
    db.execute_batch(&add_soft_delete(&SETTINGS).unwrap())
        .unwrap();
    db.execute_batch(
        "SELECT deleted_at FROM settings; SELECT owner_hash FROM product_db_deletions;",
    )
    .unwrap();
    assert!(add_soft_delete(&NOTES).is_err());
}

#[test]
fn test_bad_owned_tables_are_refused() {
    static TWO_OWNERS: Table = Table {
        name: "t",
        columns: &[
            Column::owner("a", Kind::Text),
            Column::owner("b", Kind::Text),
        ],
        key: &["a"],
        indexes: &[],
    };
    static NUMBER_OWNER: Table = Table {
        name: "t",
        columns: &[Column::owner("a", Kind::Integer)],
        key: &["a"],
        indexes: &[],
    };
    static OPTIONAL_OWNER: Table = Table {
        name: "t",
        columns: &[
            Column::new("id", Kind::Text),
            Column {
                required: false,
                ..Column::owner("a", Kind::Text)
            },
        ],
        key: &["a", "id"],
        indexes: &[],
    };
    static OWNER_NOT_LEADING: Table = Table {
        name: "t",
        columns: &[
            Column::new("id", Kind::Text),
            Column::owner("a", Kind::Text),
        ],
        key: &["id", "a"],
        indexes: &[],
    };
    static OWN_DELETED_AT: Table = Table {
        name: "t",
        columns: &[Column::new("deleted_at", Kind::Integer)],
        key: &["deleted_at"],
        indexes: &[],
    };
    static RECORDS_NAME: Table = Table {
        name: "product_db_deletions",
        columns: &[Column::new("a", Kind::Text)],
        key: &["a"],
        indexes: &[],
    };
    for table in [
        &TWO_OWNERS,
        &NUMBER_OWNER,
        &OPTIONAL_OWNER,
        &OWNER_NOT_LEADING,
        &OWN_DELETED_AT,
        &RECORDS_NAME,
    ] {
        assert!(
            matches!(migration(&[table]), Err(Error::BadTable { .. })),
            "{}",
            table.columns[0].name
        );
    }
    assert!(matches!(
        deletion::soft_delete(&[&NOTES], "a", "r", 0, Erase::Now),
        Err(Error::BadTable { .. })
    ));
}

#[test]
fn test_a_soft_deleted_owner_is_invisible_to_every_select() {
    let mut db = db();
    seed(&mut db, &["ann", "bob"]);
    let before = all_rows(&db, "ann");
    soft_delete(&mut db, "ann", 5 * DAY, Erase::AfterUndoWindow).unwrap();

    for (query, table) in every_select("ann") {
        let sql = Statement::select(&query).unwrap();
        assert!(sql.sql().contains("deleted_at IS NULL"), "{}", sql.sql());
        let seen = rows(&db, &query).join(",");
        assert!(!seen.contains("ann"), "{table}: {seen}");
    }
    assert_eq!(rows(&db, &Select::all(&PICTURES).count()), ["2"]);
    assert_eq!(rows(&db, &Select::all(&SETTINGS).count()), ["1"]);
    assert_eq!(
        rows(
            &db,
            &Select::all(&PICTURES).filter("owner_sub", Op::Eq, "ann")
        ),
        NONE
    );

    // A product can't name deleted_at, or see past the filter, by itself.
    let unknown = |q: Select| matches!(Statement::select(&q), Err(Error::UnknownColumn { .. }));
    assert!(unknown(Select::all(&PICTURES).filter(
        "deleted_at",
        Op::IsNotNull,
        None::<i64>
    )));
    assert!(unknown(Select::all(&PICTURES).columns(&["deleted_at"])));
    assert!(unknown(
        Select::all(&PICTURES).order_by("deleted_at", Order::Asc)
    ));
    let set = crate::Update::rows(&PICTURES).set("deleted_at", None::<i64>);
    assert!(matches!(
        Statement::update(&set),
        Err(Error::UnknownColumn { .. })
    ));

    // Only an explicit including_deleted sees them.
    let all = Select::all(&PICTURES)
        .including_deleted()
        .columns(&["owner_sub", "deleted_at"])
        .filter("owner_sub", Op::Eq, "ann");
    assert_eq!(rows(&db, &all), vec![format!("ann|{}", 5 * DAY); 2]);

    // Unowned tables are unchanged.
    let notes = Statement::select(&Select::all(&NOTES)).unwrap();
    assert!(!notes.sql().contains("deleted_at"));

    // Undo brings everything back as it was.
    let undo = deletion::undo(&OWNED, "ann").unwrap();
    write(&mut db, 6, BUDGET, &undo).unwrap();
    assert_eq!(all_rows(&db, "ann"), before);
    assert_eq!(rows(&db, &deletion::pending("ann")), NONE);
}

#[test]
fn test_pending_shows_when_the_owner_is_erased() {
    let mut db = db();
    seed(&mut db, &["ann", "kid"]);
    soft_delete(&mut db, "ann", DAY, Erase::AfterUndoWindow).unwrap();
    soft_delete(&mut db, "kid", DAY, Erase::Now).unwrap();
    assert_eq!(
        rows(&db, &deletion::pending("ann")),
        [format!("rec-ann|{DAY}|{}", DAY + UNDO_DAYS * DAY)]
    );
    assert_eq!(
        rows(&db, &deletion::pending("kid")),
        [format!("rec-kid|{DAY}|{DAY}")]
    );
    assert_eq!(rows(&db, &deletion::pending("bob")), NONE);

    // A second request while one waits is refused whole; ProductDb
    // checks pending first.
    let again = soft_delete(&mut db, "ann", 2 * DAY, Erase::Now);
    assert!(matches!(again, Err(Error::Database { .. })), "{again:?}");

    // Erase now instead.
    write(&mut db, 3, BUDGET, &deletion::erase_now("ann", 3 * DAY)).unwrap();
    assert_eq!(
        rows(&db, &deletion::pending("ann")),
        [format!("rec-ann|{DAY}|{}", 3 * DAY)]
    );
}

#[test]
fn test_the_sweep_erases_exactly_the_due_owners() {
    let mut db = db();
    seed(&mut db, &["ann", "bob", "cat", "dan"]);
    soft_delete(&mut db, "ann", 0, Erase::AfterUndoWindow).unwrap();
    soft_delete(&mut db, "bob", 50 * DAY, Erase::AfterUndoWindow).unwrap();
    soft_delete(&mut db, "cat", 10 * DAY, Erase::AfterUndoWindow).unwrap();
    write(&mut db, 11, BUDGET, &deletion::erase_now("cat", 11 * DAY)).unwrap();

    // Not due yet a moment before day 90.
    assert_eq!(sweep(&mut db, 90 * DAY - 1, BUDGET, 100).erased, 1); // cat
    let now = 90 * DAY;
    assert_eq!(
        sweep(&mut db, now, BUDGET, 100),
        Swept {
            erased: 1, // ann
            stopped_for_budget: false
        }
    );

    let owners = |db: &Connection, table: &'static Table, owner: &str| {
        rows(
            db,
            &Select::all(table)
                .including_deleted()
                .columns(&[owner])
                .order_by(owner, Order::Asc),
        )
    };
    // Erased: every row, deleted or not. Waiting: still there, hidden.
    assert_eq!(
        owners(&db, &PICTURES, "owner_sub"),
        ["bob", "bob", "dan", "dan"]
    );
    assert_eq!(owners(&db, &SETTINGS, "sub"), ["bob", "dan"]);
    assert_eq!(
        rows(&db, &Select::all(&SETTINGS).columns(&["sub"])),
        ["dan"]
    );

    // The records keep the random ID, the hash and the dates, not the ID.
    let records = Select::all(&deletion::DELETIONS)
        .columns(&["id", "owner", "owner_hash", "erased_at"])
        .order_by("id", Order::Asc);
    assert_eq!(
        rows(&db, &records),
        [
            format!("rec-ann|NULL|{}|{now}", deletion::owner_hash("ann")),
            format!("rec-bob|bob|{}|NULL", deletion::owner_hash("bob")),
            format!(
                "rec-cat|NULL|{}|{}",
                deletion::owner_hash("cat"),
                90 * DAY - 1
            ),
        ]
    );

    // Undo after erasure brings nothing back; a later sweep finds nothing.
    write(&mut db, 91, BUDGET, &deletion::undo(&OWNED, "ann").unwrap()).unwrap();
    assert!(
        owners(&db, &PICTURES, "owner_sub")
            .iter()
            .all(|o| o != "ann")
    );
    assert_eq!(sweep(&mut db, 91 * DAY, BUDGET, 100), Swept::default());

    // Bob is erased on his own day 90.
    assert_eq!(sweep(&mut db, 140 * DAY, BUDGET, 100).erased, 1);
    assert_eq!(owners(&db, &SETTINGS, "sub"), ["dan"]);
}

#[test]
fn test_the_sweep_stops_at_the_budget_and_the_limit() {
    let owners: Vec<String> = (0..6).map(|i| format!("o{i}")).collect();
    let names: Vec<&str> = owners.iter().map(String::as_str).collect();
    let mut db = db();
    seed(&mut db, &names);
    for owner in &names {
        soft_delete(&mut db, owner, 0, Erase::Now).unwrap();
    }
    let now = DAY * 3;

    // The limit bounds one sweep.
    assert_eq!(sweep(&mut db, now - DAY, BUDGET, 2).erased, 2);

    // Each erase charges 1 (usage) + 1 (pictures) + 2 (settings and its
    // index) + 3 (the record and its two indexes) = 7 rows, and the sweep
    // stops once half the budget is used: with 20, after two owners.
    let swept = sweep(&mut db, now, 20, 100);
    assert_eq!(
        swept,
        Swept {
            erased: 2,
            stopped_for_budget: true
        }
    );
    assert_eq!(rows(&db, &deletion::due(now, 100)).len(), 2);

    // Tomorrow the rest go.
    assert_eq!(sweep(&mut db, now + DAY, 20, 100).erased, 2);
    assert_eq!(rows(&db, &deletion::due(now + DAY, 100)), NONE);
    assert!(!deletion::sweep_may_continue(10, 20));
    assert!(deletion::sweep_may_continue(9, 20));
}

#[test]
fn test_every_deletion_statement_passes_the_check() {
    let writes = [
        deletion::soft_delete(&OWNED, "x", "r", 1, Erase::Now).unwrap(),
        deletion::undo(&OWNED, "x").unwrap(),
        deletion::erase_now("x", 1),
        deletion::erase(&OWNED, "r", "x", 1).unwrap(),
    ];
    for w in &writes {
        let batch = WriteBatch::new(1, BUDGET, w).unwrap();
        for statement in &batch.statements {
            check_statement(statement).unwrap();
        }
    }
    check_statement(&Statement::select(&deletion::pending("x")).unwrap()).unwrap();
    check_statement(&Statement::select(&deletion::due(1, 10)).unwrap()).unwrap();
}

#[test]
fn test_owner_hash_is_sha256_hex() {
    assert_eq!(
        deletion::owner_hash("abc"),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
}
