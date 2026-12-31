//! No email outlives the request it came with (standards decision 0056):
//! read from the database itself, table by table.

use super::sql::Sql;
use super::tests::{ANN, BOB, JIM, LEVELS, NOW, SCHEMA, SqliteStore, run};
use super::*;
use crate::Schema;
use crate::levels::Levels;

const JIM_EMAIL: &str = "jim@example.com";
const ANN_EMAIL: &str = "ann@example.com";

fn app<S: AccessStore>(store: S) -> Access<S> {
    let schema = Schema::parse(SCHEMA).unwrap();
    let levels = Levels::parse(LEVELS, &schema).unwrap();
    Access::in_app(schema, levels, store).unwrap()
}

/// An app whose owner has just become its first admin.
fn started<S: AccessStore>(store: S) -> Access<S> {
    let a = app(store);
    let made = run(a.bootstrap(JIM_EMAIL, JIM, Some(JIM_EMAIL), NOW));
    assert_eq!(made, Ok(Bootstrap::Made));
    a
}

/// Every text value in every table of the database.
fn everything(store: &SqliteStore) -> String {
    let names = |query: &str| -> Vec<String> {
        let mut statement = store.db.prepare(query).unwrap();
        let rows = statement.query_map([], |row| row.get(0)).unwrap();
        rows.collect::<Result<_, _>>().unwrap()
    };
    let mut all = String::new();
    for table in names("SELECT name FROM sqlite_schema WHERE type = 'table'") {
        for column in names(&format!("SELECT name FROM pragma_table_info('{table}')")) {
            let values = format!("SELECT COALESCE(CAST({column} AS TEXT), '') FROM {table}");
            all.push_str(&names(&values).join("\n"));
            all.push('\n');
        }
    }
    all
}

#[test]
fn no_table_holds_an_email_after_the_first_admin_or_an_approval() {
    let a = started(SqliteStore::new());
    assert!(
        everything(a.store()).contains(JIM),
        "the admin's row is there"
    );
    assert!(!everything(a.store()).contains('@'));

    run(async {
        a.ask(ANN, "Ann", ANN_EMAIL, NOW).await.unwrap();
        a.ask(BOB, "", "bob@example.com", NOW).await.unwrap();
        let open = everything(a.store());
        assert!(open.contains(ANN_EMAIL) && open.contains("Ann"));
        let asked = a.requests(JIM).await.unwrap();
        assert_eq!(asked[0].name.as_deref(), Some("Ann"));
        assert_eq!(asked[1].name, None);

        a.appoint(JIM, ANN, "admin", "Ann, school therapist", "", NOW)
            .await
            .unwrap();
        a.decline(JIM, BOB).await.unwrap();
        // The owner's other account, back in with the same email.
        a.recover(JIM_EMAIL, "google-oauth2|jim", Some(JIM_EMAIL), NOW)
            .await
            .unwrap();
    });
    let kept = everything(a.store());
    assert!(kept.contains("Ann, school therapist"));
    assert!(!kept.contains('@'), "{kept}");

    run(a.remove(JIM, ANN, "left", NOW)).unwrap();
    assert!(!everything(a.store()).contains("Ann"), "the label goes too");
}

fn labels_are_checked<S: AccessStore>(store: S) {
    let a = started(store);
    let long = "x".repeat(MAX_NAME + 1);
    run(async {
        a.ask(ANN, "", ANN_EMAIL, NOW).await.unwrap();
        for bad in [ANN_EMAIL, "@", "ann\u{ff20}example.com", "a\nb", &long] {
            let refused = Err(AccessError::BadName);
            assert_eq!(a.ask(BOB, bad, "bob@example.com", NOW).await, refused);
            let appointed = a.appoint(JIM, ANN, "reviewer", bad, "", NOW).await;
            assert_eq!(appointed, Err(AccessError::BadName), "{bad}");
            assert_eq!(a.set_label(JIM, JIM, bad).await, refused, "{bad}");
        }
        assert_eq!(a.requests(JIM).await.unwrap().len(), 1);

        a.appoint(JIM, ANN, "reviewer", " ", "", NOW).await.unwrap();
        let label = async || {
            let row = a.store().appointment(ANN).await.unwrap().unwrap();
            row.label
        };
        assert_eq!(label().await, None);
        a.set_label(JIM, ANN, "Ann ").await.unwrap();
        assert_eq!(label().await.as_deref(), Some("Ann"));
        a.set_label(JIM, ANN, "").await.unwrap();
        assert_eq!(label().await, None);

        let refused = a.set_label(ANN, ANN, "Boss").await;
        assert_eq!(refused, Err(AccessError::Forbidden));
        let nobody = a.set_label(JIM, BOB, "Bob").await;
        assert_eq!(nobody, Err(AccessError::NotAppointed));
    });
}

#[test]
fn a_label_is_short_never_an_email_and_only_an_admins_to_set() {
    labels_are_checked(MemoryStore::new());
    labels_are_checked(SqliteStore::new());
}

/// Blue Eel's tables, until they move.
fn emails_still_work<S: AccessStore>(store: S) {
    let a = started(store);
    run(async {
        assert!(!a.keeps_labels());
        a.ask(ANN, "", ANN_EMAIL, NOW).await.unwrap();
        // A label or a name would be lost, so it is refused.
        let bad = Err(AccessError::BadName);
        assert_eq!(a.ask(BOB, "Bob", "bob@example.com", NOW).await, bad);
        let named = a.appoint(JIM, ANN, "reviewer", "Ann", "", NOW).await;
        assert_eq!(named, Err(AccessError::BadName));
        a.appoint(JIM, ANN, "reviewer", "", "", NOW).await.unwrap();
        for label in ["Ann", ""] {
            assert_eq!(a.set_label(JIM, ANN, label).await, bad);
        }
        let ann = a.store().appointment(ANN).await.unwrap().unwrap();
        assert_eq!(ann.email.as_deref(), Some(ANN_EMAIL));
        assert_eq!(ann.label, None);
    });
}

#[test]
fn tables_that_keep_emails_work_as_before() {
    emails_still_work(MemoryStore::with_emails());
    emails_still_work(SqliteStore::with(Sql::with_emails("blue_eel").unwrap()));
}

/// Blue Eel's tables, while both are written.
fn both_are_kept<S: AccessStore>(store: S) {
    let a = started(store);
    run(async {
        assert!(a.keeps_labels());
        a.ask(ANN, "Ann", ANN_EMAIL, NOW).await.unwrap();
        a.ask(BOB, "", "bob@example.com", NOW).await.unwrap();
        let asked = a.requests(JIM).await.unwrap();
        assert_eq!(asked[0].name.as_deref(), Some("Ann"));
        a.appoint(JIM, ANN, "reviewer", "Ann, school", "", NOW)
            .await
            .unwrap();
        a.appoint(JIM, BOB, "reviewer", "", "", NOW).await.unwrap();
        assert_eq!(a.requests(JIM).await.unwrap(), []);

        let row = async |sub| a.store().appointment(sub).await.unwrap().unwrap();
        let ann = row(ANN).await;
        assert_eq!(ann.label.as_deref(), Some("Ann, school"));
        assert_eq!(ann.email.as_deref(), Some(ANN_EMAIL));
        assert_eq!((ann.appointed_by.as_str(), ann.appointed_at), (JIM, NOW));
        let bob = row(BOB).await;
        assert_eq!(bob.label, None);
        assert_eq!(bob.email.as_deref(), Some("bob@example.com"));

        a.set_label(JIM, BOB, "Bob").await.unwrap();
        assert_eq!(row(BOB).await.label.as_deref(), Some("Bob"));
        assert_eq!(a.appointments(JIM).await.unwrap().len(), 3);
    });
}

#[test]
fn a_moving_app_writes_labels_and_emails() {
    both_are_kept(MemoryStore::moving());
    let moved = SqliteStore::with(Sql::with_emails("blue_eel").unwrap());
    let sql = Sql::moving("blue_eel").unwrap();
    moved.db.execute_batch(&sql.add_labels()).unwrap();
    both_are_kept(SqliteStore { db: moved.db, sql });
}

#[test]
fn the_version_before_still_works_on_a_moving_apps_tables() {
    let moved = SqliteStore::with(Sql::with_emails("blue_eel").unwrap());
    let sql = Sql::moving("blue_eel").unwrap();
    moved.db.execute_batch(&sql.add_labels()).unwrap();
    emails_still_work(moved);
}

#[test]
fn moving_empty_tables_ends_with_the_same_columns_and_triggers() {
    let (old, new) = (
        Sql::with_emails("blue_eel").unwrap(),
        Sql::new("blue_eel").unwrap(),
    );
    let moved = SqliteStore::with(old.clone());
    moved.db.execute_batch(&old.admin_migration()).unwrap();
    moved.db.execute_batch(&new.emails_to_labels()).unwrap();
    let fresh = SqliteStore::with(new);
    let columns = |store: &SqliteStore, table: &str| -> Vec<(String, String, bool)> {
        let query = format!(
            "SELECT name, type, \"notnull\" FROM pragma_table_info('{table}') ORDER BY name"
        );
        let mut statement = store.db.prepare(&query).unwrap();
        let rows = statement
            .query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))
            .unwrap();
        rows.collect::<Result<_, _>>().unwrap()
    };
    for table in ["blue_eel_access_requests", "blue_eel_appointments"] {
        assert_eq!(columns(&moved, table), columns(&fresh, table), "{table}");
    }
    let (old, sql) = (SqliteStore::with(old), Sql::moving("blue_eel").unwrap());
    old.db.execute_batch(&sql.add_labels()).unwrap();
    let fresh = SqliteStore::with(sql);
    for table in ["blue_eel_access_requests", "blue_eel_appointments"] {
        assert_eq!(columns(&old, table), columns(&fresh, table), "{table}");
    }
    // And the last admin is still kept.
    let db = &moved.db;
    let add = "INSERT INTO blue_eel_appointments VALUES ('auth0|jim', 'admin', '', 0, NULL)";
    db.execute(add, []).unwrap();
    assert!(db.execute("DELETE FROM blue_eel_appointments", []).is_err());
}
