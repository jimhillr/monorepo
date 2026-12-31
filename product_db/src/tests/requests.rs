//! Standards decision 0056: an email and name sit only on an open request
//! or invitation, and every way it can close erases them in one write.

use rusqlite::Connection;

use crate::deletion::{self, Erase};
use crate::requests::{self, Clock, MAX_DAYS, OnClose, Part};
use crate::{
    Column, Delete, Error, Index, Insert, Kind, Op, Select, Statement, Table, Update, Value, Write,
    WriteBatch, check_statement, migration,
};

use super::sqlite::{rows, write};
use super::tables::NOTES;

/// Requests whose row stays after closing, one a person.
static ASKS: Table = Table {
    name: "asks",
    columns: &[
        Column::asker("sub"),
        Column::shared_email("email"),
        Column::shared_name("name"),
        Column::optional("outcome", Kind::Text),
        Column::ends_at("ends_at", OnClose::KeepIds, Clock::Millis),
    ],
    key: &["sub"],
    indexes: &[Index {
        name: "asks_by_end",
        columns: &["ends_at"],
    }],
};

/// Requests whose row goes, as Blue Eel's do: times in seconds, and an
/// email column that can't be empty.
static SHARES: Table = Table {
    name: "shares",
    columns: &[
        Column::new("id", Kind::Text),
        Column::asker("sub"),
        Column {
            required: true,
            ..Column::shared_email("email")
        },
        Column::ends_at("expires_at", OnClose::DeleteRow, Clock::Seconds),
    ],
    key: &["id"],
    indexes: &[],
};

/// Invitations whose row stays.
static INVITES: Table = Table {
    name: "invites",
    columns: &[
        Column::new("id", Kind::Text),
        Column::new("invited_by", Kind::Text),
        Column::invitee("sub"),
        Column::shared_email("email"),
        Column::shared_name("name"),
        Column::ends_at("ends_at", OnClose::KeepIds, Clock::Millis),
    ],
    key: &["id"],
    indexes: &[
        Index {
            name: "invites_by_sub",
            columns: &["sub"],
        },
        Index {
            name: "invites_by_end",
            columns: &["ends_at"],
        },
    ],
};

/// Invitations whose row goes.
static PASSES: Table = Table {
    name: "passes",
    columns: &[
        Column::new("id", Kind::Text),
        Column::invitee("sub"),
        Column::shared_email("email"),
        Column::ends_at("ends_at", OnClose::DeleteRow, Clock::Millis),
    ],
    key: &["id"],
    indexes: &[],
};

const DAY: u64 = 86_400_000;
const NOW: u64 = 1_000 * DAY;
const NONE: [String; 0] = [];

fn db() -> Connection {
    let db = Connection::open_in_memory().unwrap();
    let sql = migration(&[&ASKS, &SHARES, &INVITES, &PASSES, &NOTES]).unwrap();
    db.execute_batch(&sql).unwrap();
    db
}

fn save(db: &mut Connection, writes: &[Write]) {
    write(db, 0, 10_000, writes).unwrap();
}

fn ask(sub: &str) -> Insert {
    Insert::row(&ASKS)
        .value("sub", sub)
        .value("email", format!("{sub}@example.com"))
        .value("name", sub)
}

fn share(id: &str, sub: &str) -> Insert {
    Insert::row(&SHARES)
        .value("id", id)
        .value("sub", sub)
        .value("email", format!("{sub}@example.com"))
}

fn invite(id: &str) -> Insert {
    Insert::row(&INVITES)
        .value("id", id)
        .value("invited_by", "pat")
        .value("email", format!("{id}@example.com"))
        .value("name", id)
}

fn pass(id: &str) -> Insert {
    Insert::row(&PASSES)
        .value("id", id)
        .value("email", format!("{id}@example.com"))
}

fn open(db: &mut Connection, row: Insert, days: u64) {
    save(db, &[requests::open(row, NOW, NOW + days * DAY).unwrap()]);
}

fn all(db: &Connection, table: &'static Table) -> Vec<String> {
    rows(db, &Select::all(table))
}

fn refused<T: std::fmt::Debug>(result: Result<T, Error>, says: &str) {
    let message = result.unwrap_err().to_string();
    assert!(message.contains(says), "{message}");
}

#[test]
fn test_closing_a_request_erases_the_email_and_name_in_one_write() {
    let mut db = db();
    open(&mut db, ask("ana"), 14);
    open(&mut db, ask("bob"), 14);
    let close = requests::close(&ASKS, &["ana".into()]).unwrap();
    assert!(matches!(close, Write::Update(_)));
    let approved = Update::rows(&ASKS)
        .set("outcome", "approved")
        .filter("sub", Op::Eq, "ana");
    save(&mut db, &[close, approved.into()]);

    let end = NOW + 14 * DAY;
    assert_eq!(
        all(&db, &ASKS),
        [
            format!("ana|NULL|NULL|approved|{end}"),
            format!("bob|bob@example.com|bob|NULL|{end}"),
        ]
    );
    let waiting = requests::open_rows(&ASKS, NOW).unwrap().columns(&["sub"]);
    assert_eq!(rows(&db, &waiting), ["bob"]);

    // Asking again opens the same row with a new end.
    let again = ask("ana").or_update(&["outcome"]);
    save(
        &mut db,
        &[requests::open(again, NOW, NOW + 20 * DAY).unwrap()],
    );
    let ana = Select::all(&ASKS).filter("sub", Op::Eq, "ana");
    assert_eq!(
        rows(&db, &ana),
        [format!("ana|ana@example.com|ana|NULL|{}", NOW + 20 * DAY)]
    );
}

#[test]
fn test_closing_deletes_the_row_when_the_table_says_so() {
    let mut db = db();
    open(&mut db, share("s1", "ana"), 14);
    open(&mut db, share("s2", "bob"), 14);
    save(
        &mut db,
        &[requests::close(&SHARES, &["s1".into()]).unwrap()],
    );
    let end = (NOW + 14 * DAY) / 1000;
    assert_eq!(all(&db, &SHARES), [format!("s2|bob|bob@example.com|{end}")]);
    refused(requests::close(&SHARES, &[]), "1 key columns, not 0");
    refused(requests::close(&NOTES, &[1.into()]), "holds no requests");
}

#[test]
fn test_accepting_an_invitation_puts_the_account_on_and_erases_the_email() {
    let mut db = db();
    for id in ["i1", "i2", "i3"] {
        open(&mut db, invite(id), 7);
    }
    let end = NOW + 7 * DAY;
    let accept = |id: &str, sub: &str, now| requests::accept(&INVITES, &[id.into()], sub, now);
    save(&mut db, &[accept("i1", "ana", NOW).unwrap()]);
    // Taken, withdrawn or out of time: nobody else can have it.
    save(&mut db, &[accept("i1", "eve", NOW).unwrap()]);
    save(
        &mut db,
        &[
            requests::close(&INVITES, &["i2".into()]).unwrap(),
            accept("i2", "eve", NOW).unwrap(),
            accept("i3", "eve", end).unwrap(),
        ],
    );
    assert_eq!(
        all(&db, &INVITES),
        [
            format!("i1|pat|ana|NULL|NULL|{end}"),
            format!("i2|pat|NULL|NULL|NULL|{end}"),
            format!("i3|pat|NULL|i3@example.com|i3|{end}"),
        ]
    );

    open(&mut db, pass("p1"), 7);
    open(&mut db, pass("p2"), 7);
    let take = |id: &str, now| requests::accept(&PASSES, &[id.into()], "ana", now).unwrap();
    save(&mut db, &[take("p1", NOW), take("p2", end)]);
    assert_eq!(rows(&db, &Select::all(&PASSES).columns(&["id"])), ["p2"]);
    refused(
        requests::accept(&ASKS, &["ana".into()], "ana", NOW),
        "not invitations",
    );
}

#[test]
fn test_the_sweep_closes_exactly_the_ended_ones() {
    let mut db = db();
    for (id, days) in [("early", 3), ("late", 4)] {
        open(&mut db, ask(id), days);
        open(&mut db, share(id, id), days);
        open(&mut db, invite(id), days);
        open(&mut db, pass(id), days);
    }
    let tables: [&Table; 4] = [&ASKS, &SHARES, &INVITES, &PASSES];
    let sweep = |now| requests::close_ended(&tables, now).unwrap();
    let before = tables.map(|t| all(&db, t));
    // In a table kept in seconds, a moment before is a second before.
    save(&mut db, &sweep(NOW + 3 * DAY - 1000));
    assert_eq!(tables.map(|t| all(&db, t)), before);

    save(&mut db, &sweep(NOW + 3 * DAY));
    let emails = |table| rows(&db, &Select::all(table).columns(&["email"]));
    assert_eq!(emails(&ASKS), ["NULL", "late@example.com"]);
    assert_eq!(emails(&SHARES), ["late@example.com"]);
    assert_eq!(emails(&INVITES), ["NULL", "late@example.com"]);
    assert_eq!(emails(&PASSES), ["late@example.com"]);
    refused(requests::close_ended(&[&NOTES], NOW), "holds no requests");
}

#[test]
fn test_nothing_stays_open_more_than_30_days() {
    let ends = |ends_at| requests::open(ask("ana"), NOW, ends_at);
    let last = NOW + MAX_DAYS * DAY;
    assert!(ends(last).is_ok());
    refused(ends(last + 1), "within 30 days (PID-103)");
    refused(ends(NOW), "must end after now");
    refused(ends(0), "must end after now");

    // No other write can open a row, move its end or put an email back.
    let plain = ask("ana").value("ends_at", 1);
    refused(Statement::insert(&plain), "requests::open");
    for column in ["email", "name", "sub", "ends_at"] {
        let set = Update::rows(&ASKS).set(column, "x");
        refused(Statement::update(&set), "only product_db::requests writes");
    }
    let Write::Insert(adds) = requests::open(ask("ana").or_add(&["ends_at"]), NOW, last).unwrap()
    else {
        panic!("not an insert");
    };
    refused(Statement::insert(&adds), "requests::open");
}

#[test]
fn test_open_refuses_a_row_that_would_be_neither_open_nor_closed() {
    let end = NOW + DAY;
    for email in [Value::Null, "".into()] {
        let row = Insert::row(&ASKS).value("sub", "ana").value("email", email);
        refused(requests::open(row, NOW, end), "has no email");
    }
    let taken = invite("i1").value("sub", "ana");
    refused(requests::open(taken, NOW, end), "until someone accepts");
    // A renewal must not put one person's email on another's row.
    for row in [invite("i1"), share("s1", "ana")] {
        let renews = row.or_update(&["email"]);
        refused(requests::open(renews, NOW, end), "can't be renewed");
    }
    let row = Insert::row(&NOTES).value("id", 1);
    refused(requests::open(row, NOW, end), "holds no requests");
}

#[test]
fn test_an_email_change_deletes_only_that_accounts_open_requests() {
    let mut db = db();
    for sub in ["ana", "bob", "cat"] {
        open(&mut db, ask(sub), 14);
        open(&mut db, share(&format!("s-{sub}"), sub), 14);
    }
    save(&mut db, &[requests::close(&ASKS, &["cat".into()]).unwrap()]);
    for sub in ["ana", "cat"] {
        save(&mut db, &requests::cancel(&[&ASKS, &SHARES], sub).unwrap());
    }
    // Cat's closed request stays: it holds no email.
    let subs = |table| rows(&db, &Select::all(table).columns(&["sub"]));
    assert_eq!(subs(&ASKS), ["bob", "cat"]);
    assert_eq!(subs(&SHARES), ["bob"]);
    refused(requests::cancel(&[&INVITES], "ana"), "holds invitations");
}

#[test]
fn test_a_deleted_accounts_open_requests_never_come_back() {
    let mut db = db();
    open(&mut db, ask("ana"), 14);
    open(&mut db, share("s1", "ana"), 14);
    open(&mut db, share("s2", "bob"), 14);
    open(&mut db, invite("i1"), 14);
    let accept = requests::accept(&INVITES, &["i1".into()], "ana", NOW).unwrap();
    save(&mut db, &[accept]);

    let tables: [&Table; 3] = [&ASKS, &SHARES, &INVITES];
    let delete = deletion::soft_delete(&tables, "ana", "r1", NOW, Erase::AfterUndoWindow);
    save(&mut db, &delete.unwrap());
    assert_eq!(all(&db, &ASKS), NONE);
    assert_eq!(all(&db, &INVITES), NONE);
    save(&mut db, &deletion::undo(&tables, "ana").unwrap());
    let ids = |table, column| rows(&db, &Select::all(table).columns(&[column]));
    assert_eq!(ids(&ASKS, "sub"), NONE);
    assert_eq!(ids(&SHARES, "id"), ["s2"]);
    assert_eq!(ids(&INVITES, "sub"), ["ana"]);

    // Erased for good: nothing names the account.
    open(&mut db, share("s3", "ana"), 14);
    save(
        &mut db,
        &deletion::erase(&tables, "r1", "ana", NOW).unwrap(),
    );
    assert_eq!(rows(&db, &Select::all(&SHARES).columns(&["id"])), ["s2"]);
    assert_eq!(all(&db, &INVITES), NONE);
}

#[test]
fn test_no_query_finds_a_person_by_email_or_name() {
    for column in ["email", "name"] {
        for op in Op::ALL {
            let find = Select::all(&ASKS).filter(column, op, "x");
            refused(Statement::select(&find), "PID-101");
            refused(Statement::select(&find.count()), "PID-101");
            let set = Update::rows(&ASKS).set("outcome", "x");
            refused(Statement::update(&set.filter(column, op, "x")), "PID-101");
            let delete = Delete::rows(&ASKS).filter(column, op, "x");
            refused(Statement::delete(&delete), "PID-101");
        }
        let any = Select::all(&ASKS).any_of(column, ["x"]);
        refused(Statement::select(&any), "PID-101");
        let open = requests::open_rows(&ASKS, NOW).unwrap();
        refused(
            Statement::select(&open.filter(column, Op::Eq, "x")),
            "PID-101",
        );
    }
}

#[test]
fn test_every_request_statement_passes_the_check() {
    let mut writes = requests::close_ended(&[&ASKS, &SHARES], NOW).unwrap();
    writes.extend(requests::cancel(&[&ASKS, &SHARES], "ana").unwrap());
    for table in [&INVITES, &PASSES] {
        writes.push(requests::close(table, &["i".into()]).unwrap());
        writes.push(requests::accept(table, &["i".into()], "ana", NOW).unwrap());
    }
    for statement in &WriteBatch::new(1, 100, &writes).unwrap().statements {
        check_statement(statement).unwrap();
    }
    for table in [&ASKS, &SHARES] {
        let query = requests::open_rows(table, NOW).unwrap();
        check_statement(&Statement::select(&query).unwrap()).unwrap();
    }
}

/// `name` with these columns, keyed by its first.
fn table(name: &'static str, columns: &'static [Column], indexes: &'static [Index]) -> Table {
    let key: &'static [&'static str] = match columns[0].name {
        "email" => &["email"],
        "sub" => &["sub"],
        _ => &["id"],
    };
    Table {
        name,
        columns,
        key,
        indexes,
    }
}

const ID: Column = Column::new("id", Kind::Text);
const EMAIL: Column = Column::shared_email("email");
const ASKER: Column = Column::asker("sub");
const DROPPED: Column = Column::ends_at("ends_at", OnClose::DeleteRow, Clock::Millis);
const KEPT: Column = Column::ends_at("ends_at", OnClose::KeepIds, Clock::Millis);
const BY_SUB: Index = Index {
    name: "by_sub",
    columns: &["sub"],
};

#[test]
fn test_half_declared_requests_are_refused() {
    const GOOD: &[Column] = &[ID, EMAIL, ASKER, DROPPED];
    const KEEPS: &[Column] = &[ID, EMAIL, ASKER, KEPT];
    const REQUIRED: Column = Column {
        required: true,
        ..EMAIL
    };
    const NUMBER: Column = Column {
        kind: Kind::Integer,
        ..EMAIL
    };
    const BY_EMAIL: &[Index] = &[Index {
        name: "by_email",
        columns: &["sub", "email"],
    }];
    const BY_END: &[Index] = &[Index {
        name: "by_end",
        columns: &["ends_at"],
    }];
    const MADE_BY: Column = Column::owner("made_by", Kind::Text);
    let parts = "needs one shared email";
    let cases: [(&'static [Column], &'static [Index], &str); 12] = [
        (&[ID, EMAIL, ASKER], &[], parts),
        (&[ID, ASKER, DROPPED], &[], parts),
        (&[ID, EMAIL, DROPPED], &[], parts),
        (
            const { &[ID, EMAIL, ASKER, Column::invitee("who"), DROPPED] },
            &[],
            parts,
        ),
        (
            const { &[ID, EMAIL, Column::shared_email("other"), ASKER, DROPPED] },
            &[],
            parts,
        ),
        (&[EMAIL, ASKER, DROPPED], &[], "(PID-101)"),
        (GOOD, BY_EMAIL, "(PID-101)"),
        (KEEPS, &[BY_SUB], "every row"),
        (KEEPS, BY_END, "neither the key"),
        (&[ID, REQUIRED, ASKER, KEPT], BY_END, "can't be erased"),
        (&[ID, EMAIL, ASKER, KEPT, MADE_BY], BY_END, "already belong"),
        (&[ID, NUMBER, ASKER, DROPPED], &[], "wrong type"),
    ];
    for (columns, indexes, says) in cases {
        refused(table("t", columns, indexes).check(), says);
    }
    table("t", GOOD, &[]).check().unwrap();
}

#[test]
fn test_an_email_or_phone_column_is_refused_anywhere_else() {
    const PEOPLE: &[Column] = &[ID, Column::new("email", Kind::Text)];
    const PHONES: &[Column] = &[ID, Column::optional("phone", Kind::Integer)];
    const OWNER: &[Column] = &[ID, Column::owner("email", Kind::Text)];
    const SECOND: &[Column] = &[
        ID,
        EMAIL,
        ASKER,
        DROPPED,
        Column::new("mail_to", Kind::Text),
    ];
    for columns in [PEOPLE, PHONES, OWNER, SECOND] {
        let people = table("people", columns, &[]);
        refused(people.check(), "PID-102");
    }
    // What Blue Eel's old tables still have, by name, and nothing else.
    table("blue_eel_adult_seen", PEOPLE, &[]).check().unwrap();
    refused(table("blue_eel_adult_seen", PHONES, &[]).check(), "PID-102");
}

#[test]
fn test_closed_rows_belong_to_their_account() {
    assert_eq!(ASKS.owner(), Some("sub"));
    assert_eq!(INVITES.owner(), Some("sub"));
    assert_eq!(SHARES.owner(), None);
    assert_eq!(ASKS.columns[1].part, Some(Part::Email));
    let sql = migration(&[&ASKS]).unwrap();
    assert!(sql.contains("  email TEXT,\n  name TEXT,\n"), "{sql}");
    assert!(sql.contains("  deleted_at INTEGER,\n"), "{sql}");
}
