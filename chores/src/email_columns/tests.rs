use std::collections::BTreeMap;

use super::sql::{Schema, from_rust};
use super::{AllowList, database_of, is_test, judge, render};

fn schema(files: &[&str]) -> Schema {
    let mut s = Schema::default();
    for (i, sql) in files.iter().enumerate() {
        s.apply(&format!("000{i}.sql"), sql);
    }
    s
}

/// The findings for one database `db`, as `rule: message`.
fn check(files: &[&str], list: &str) -> Vec<String> {
    let databases = BTreeMap::from([("db".to_string(), schema(files))]);
    let list: AllowList = toml::from_str(list).unwrap();
    judge(&databases, &list, |todo| todo == "open.md")
        .into_iter()
        .map(|f| format!("{}: {}", f.rule, f.message))
        .collect()
}

const PEOPLE: &str = "CREATE TABLE people (sub TEXT PRIMARY KEY, email TEXT NOT NULL);";

#[test]
fn an_email_on_an_ordinary_table_fails() {
    let found = check(&[PEOPLE], "");
    assert_eq!(found.len(), 1);
    assert!(found[0].starts_with("PID-102: people.email"), "{found:?}");
}

#[test]
fn only_what_every_migration_leaves_counts() {
    for later in [
        "ALTER TABLE people DROP COLUMN email;",
        "alter table people rename column email to label;",
        "DROP TABLE IF EXISTS people;",
    ] {
        assert!(check(&[PEOPLE, later], "").is_empty(), "{later}");
    }
    let renamed = [
        "CREATE TABLE p (sub TEXT, label TEXT);",
        "ALTER TABLE p RENAME TO q;",
        "ALTER TABLE q ADD COLUMN mail_to TEXT;",
    ];
    assert!(check(&renamed, "")[0].contains("q.mail_to"));
    // Made once: a second `IF NOT EXISTS` changes nothing.
    let twice = [
        "CREATE TABLE p (sub TEXT);",
        "CREATE TABLE IF NOT EXISTS p (email TEXT);",
    ];
    assert!(check(&twice, "").is_empty());
}

#[test]
fn a_request_may_keep_one_only_with_an_end_date() {
    let open = "CREATE TABLE a_requests (sub TEXT, email TEXT, expires_at INTEGER);";
    assert!(check(&[open], "").is_empty());
    let endless = "CREATE TABLE a_requests (sub TEXT, email TEXT);";
    assert_eq!(check(&[endless], "").len(), 1);
    let roles = "CREATE TABLE a_access_requests (sub TEXT, email TEXT, requested_at INTEGER);";
    assert!(check(&[roles], "").is_empty());
    // An end date alone doesn't make a request.
    let grant = "CREATE TABLE a_grants (sub TEXT, email TEXT, expires_at INTEGER);";
    assert_eq!(check(&[grant], "").len(), 1);
}

#[test]
fn a_key_or_an_index_on_one_fails_even_on_a_request() {
    let table = |email: &str, more: &str| {
        format!("CREATE TABLE a_requests (id TEXT, email {email}, expires_at INTEGER{more});")
    };
    for (email, more, index) in [
        ("TEXT PRIMARY KEY", "", ""),
        ("TEXT UNIQUE", "", ""),
        ("TEXT", ", PRIMARY KEY (id, email)", ""),
        ("TEXT", ", UNIQUE (email)", ""),
        ("TEXT", "", "CREATE INDEX i ON a_requests (email, id);"),
        (
            "TEXT",
            "",
            "CREATE UNIQUE INDEX i ON a_requests (lower(email));",
        ),
        (
            "TEXT",
            "",
            "CREATE INDEX i ON a_requests (id) WHERE email <> '';",
        ),
    ] {
        let found = check(&[&table(email, more), index], "");
        assert_eq!(found.len(), 1, "{email}{more}{index}: {found:?}");
        assert!(found[0].starts_with("PID-101"), "{found:?}");
    }
    let dropped = ["CREATE INDEX i ON a_requests (email);", "DROP INDEX i;"];
    assert!(check(&[&table("TEXT", ""), dropped[0], dropped[1]], "").is_empty());
}

#[test]
fn comments_text_checks_and_triggers_are_not_columns() {
    let sql = "-- CREATE TABLE x (email TEXT);
        /* email TEXT, */
        CREATE TABLE \"notes\" (
          id TEXT, -- who to email, if (ever)
          kind TEXT DEFAULT 'email TEXT, it''s (' CHECK (kind IN ('email', 'a')),
          CHECK (length(id) > 0), CONSTRAINT one FOREIGN KEY (id) REFERENCES people (email)
        );
        CREATE TRIGGER t BEFORE DELETE ON notes BEGIN SELECT RAISE(ABORT, 'no email'); END;";
    let s = schema(&[sql]);
    let names: Vec<&str> = s.tables["notes"].iter().map(|c| c.name.as_str()).collect();
    assert_eq!(names, ["id", "kind"]);
    assert_eq!(s.tables.len(), 1);
    assert!(check(&[sql], "").is_empty());
}

#[test]
fn the_list_allows_and_only_shrinks() {
    let entry = |more: &str| {
        format!("[[column]]\ndatabase = \"db\"\ntable = \"people\"\ncolumn = \"email\"\n{more}")
    };
    let reason = "reason = \"mail from people with no account\"\n";
    assert!(check(&[PEOPLE], &entry(reason)).is_empty());
    assert!(check(&[PEOPLE], &entry(&format!("{reason}until = \"open.md\""))).is_empty());
    let one = |files: &[&str], list: &str, says: &str| {
        let found = check(files, list);
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(
            found[0].starts_with("PID-100") && found[0].contains(says),
            "{found:?}"
        );
    };
    one(&[PEOPLE], &entry(""), "no reason");
    one(
        &[PEOPLE],
        &entry(&format!("{reason}until = \"done.md\"")),
        "done.md, which is closed",
    );
    one(
        &["CREATE TABLE people (sub TEXT);"],
        &entry(reason),
        "is gone",
    );
    one(
        &[PEOPLE],
        &entry(&format!("{reason}key_until = \"open.md\"")),
        "no longer a key",
    );
    // Allowing the column doesn't allow finding people by it.
    let index = "CREATE INDEX i ON people (email);";
    assert!(check(&[PEOPLE, index], &entry(reason))[0].starts_with("PID-101"));
    let both = entry(&format!("{reason}key_until = \"open.md\""));
    assert!(check(&[PEOPLE, index], &both).is_empty());
}

#[test]
fn a_whole_database_can_be_allowed() {
    let list = "[[database]]\ndatabase = \"db\"\nreason = \"a file on the seller's computer\"";
    assert!(check(&[PEOPLE], list).is_empty());
    assert!(check(&["CREATE TABLE p (sub TEXT);"], list)[0].contains("delete its entry"));
}

#[test]
fn reads_the_tables_in_rust_strings() {
    let rust = r#"
        /// Runs `CREATE TABLE` (once).
        pub const A: &str = "CREATE TABLE IF NOT EXISTS usage (\n  \
            day INTEGER PRIMARY KEY,\n  \
            owner_email TEXT\n\
            );\n";
        let b = format!("CREATE TABLE {t}_people (\n {name}email TEXT, CHECK (n < 1))");
        let c = "CREATE TABLE {PIECES} (n INTEGER PRIMARY KEY, piece BLOB);";
#[cfg(test)]
mod tests {
        const D: &str = "CREATE TABLE made_up (email TEXT)";
}
"#;
    let s = schema(&[&from_rust(rust)]);
    let columns = |t: &str| -> Vec<&str> { s.tables[t].iter().map(|c| c.name.as_str()).collect() };
    assert_eq!(columns("usage"), ["day", "owner_email"]);
    assert_eq!(columns("_people"), ["email"]);
    assert!(!s.tables.contains_key("made_up"));
}

#[test]
fn a_migrations_folder_is_one_database() {
    assert_eq!(
        database_of("a/worker/migrations/0001_x.sql"),
        "a/worker/migrations"
    );
    assert_eq!(database_of("a/db/schema.sql"), "a/db/schema.sql");
    assert_eq!(database_of("a/src/store.rs"), "a/src/store.rs");
    for path in [
        "a/tests/x.sql",
        "a/src/tests.rs",
        "a/src/tests/b.rs",
        "a/src/b_tests.rs",
    ] {
        assert!(is_test(path), "{path}");
    }
    assert!(!is_test("a/migrations/0001_latests.sql"));
}

#[test]
fn says_where_the_rules_are() {
    assert!(render(&[]).contains("ok"));
}

/// Every table and column here is what `SQLite` itself makes of the same
/// migrations; see the pull request that added this check.
#[test]
fn a_column_kept_to_the_end_names_the_file_that_made_it() {
    let s = schema(&[PEOPLE, "ALTER TABLE people ADD COLUMN phone INTEGER;"]);
    let files: Vec<&str> = s.tables["people"].iter().map(|c| c.file.as_str()).collect();
    assert_eq!(files, ["0000.sql", "0000.sql", "0001.sql"]);
}
