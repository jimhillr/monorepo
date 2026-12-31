//! The feedback routes on SQLite, the engine D1 runs, through the same
//! `product_db` statements the Worker sends.

use std::cell::Cell;

use rusqlite::types::Value as Sql;
use rusqlite::{Connection, params_from_iter};
use serde::de::DeserializeOwned;

use product_db::{Error, Select, Statement, Value, Write, WriteBatch, budget, check_statement};

use super::store::FeedbackDb;
use super::wire::{Action, FeedbackPage, Input, Note, Practice, Reply, State, Width};
use super::{Author, handle};
use crate::access::tests::{NOW, run};

/// Counts the reads that reach the database.
pub struct Counted<'a> {
    db: &'a Sqlite,
    pub reads: Cell<usize>,
}

impl<'a> Counted<'a> {
    pub fn new(db: &'a Sqlite) -> Self {
        Self {
            db,
            reads: Cell::new(0),
        }
    }
}

impl FeedbackDb for Counted<'_> {
    async fn all<T: DeserializeOwned>(&self, query: &Select) -> Result<Vec<T>, Error> {
        self.reads.set(self.reads.get() + 1);
        self.db.all(query).await
    }

    async fn write(&self, writes: &[Write]) -> Result<(), Error> {
        self.db.write(writes).await
    }
}

/// Blue Eel's database in memory, with every migration applied.
pub struct Sqlite {
    db: Connection,
    budget: u64,
}

/// `0032`: what the school pages kept deleted, and each educator's own
/// program for a learner.
pub const ONE_TO_ONE: &str = include_str!("../../migrations/0032_blue_eel_one_to_one.sql");

/// What starts the three years for the accounts there are.
pub const NOBODY_OPENS: &str = include_str!("../../migrations/0036_blue_eel_nobody_opens.sql");

impl Sqlite {
    pub fn new() -> Self {
        Self::with_budget(budget::ROWS_WRITTEN_PER_DAY)
    }

    pub fn with_budget(budget: u64) -> Self {
        let made = Self::up_to_schools(budget);
        made.db.execute_batch(ONE_TO_ONE).unwrap();
        made.db.execute_batch(NOBODY_OPENS).unwrap();
        made
    }

    /// As it was before `0032`, to test what that deletes.
    pub fn before_one_to_one() -> Self {
        Self::up_to_schools(budget::ROWS_WRITTEN_PER_DAY)
    }

    fn up_to_schools(budget: u64) -> Self {
        let db = Connection::open_in_memory().unwrap();
        db.execute_batch(include_str!("../../migrations/0001_blue_eel_access.sql"))
            .unwrap();
        db.execute_batch(include_str!("../../migrations/0002_blue_eel_feedback.sql"))
            .unwrap();
        db.execute_batch(include_str!(
            "../../migrations/0003_blue_eel_learner_sharing.sql"
        ))
        .unwrap();
        db.execute_batch(include_str!("../../migrations/0004_blue_eel_guardians.sql"))
            .unwrap();
        db.execute_batch(include_str!(
            "../../migrations/0005_blue_eel_no_devices.sql"
        ))
        .unwrap();
        db.execute_batch(include_str!("../../migrations/0006_blue_eel_tracings.sql"))
            .unwrap();
        db.execute_batch(include_str!(
            "../../migrations/0007_blue_eel_expert_asks.sql"
        ))
        .unwrap();
        db.execute_batch(include_str!(
            "../../migrations/0008_blue_eel_data_rights.sql"
        ))
        .unwrap();
        db.execute_batch(include_str!("../../migrations/0009_blue_eel_grants.sql"))
            .unwrap();
        db.execute_batch(include_str!(
            "../../migrations/0010_blue_eel_consent_forms.sql"
        ))
        .unwrap();
        db.execute_batch(include_str!(
            "../../migrations/0021_blue_eel_consent_forms_plain.sql"
        ))
        .unwrap();
        db.execute_batch(include_str!(
            "../../migrations/0011_blue_eel_no_device_sharing.sql"
        ))
        .unwrap();
        db.execute_batch(include_str!("../../migrations/0012_blue_eel_programs.sql"))
            .unwrap();
        db.execute_batch(include_str!(
            "../../migrations/0013_blue_eel_grant_practice.sql"
        ))
        .unwrap();
        db.execute_batch(include_str!("../../migrations/0014_blue_eel_retention.sql"))
            .unwrap();
        db.execute_batch(include_str!("../../migrations/0015_blue_eel_flags.sql"))
            .unwrap();
        db.execute_batch(include_str!(
            "../../migrations/0016_blue_eel_expert_questions.sql"
        ))
        .unwrap();
        db.execute_batch(include_str!("../../migrations/0017_blue_eel_schools.sql"))
            .unwrap();
        db.execute_batch(include_str!(
            "../../migrations/0020_blue_eel_practice_notes.sql"
        ))
        .unwrap();
        db.execute_batch(include_str!(
            "../../migrations/0022_blue_eel_class_practice.sql"
        ))
        .unwrap();
        db.execute_batch(include_str!(
            "../../migrations/0023_blue_eel_account_undo.sql"
        ))
        .unwrap();
        db.execute_batch(include_str!(
            "../../migrations/0024_blue_eel_expert_opened.sql"
        ))
        .unwrap();
        db.execute_batch(include_str!("../../migrations/0025_blue_eel_help_desk.sql"))
            .unwrap();
        db.execute_batch(include_str!(
            "../../migrations/0026_blue_eel_agent_access.sql"
        ))
        .unwrap();
        db.execute_batch(include_str!(
            "../../migrations/0027_blue_eel_tracing_scores.sql"
        ))
        .unwrap();
        db.execute_batch(include_str!(
            "../../migrations/0028_blue_eel_expert_agreement_version.sql"
        ))
        .unwrap();
        db.execute_batch(include_str!(
            "../../migrations/0029_blue_eel_confirmed_roles_kept.sql"
        ))
        .unwrap();
        db.execute_batch(include_str!(
            "../../migrations/0030_blue_eel_school_years.sql"
        ))
        .unwrap();
        db.execute_batch(concat!(
            include_str!("../../migrations/0031_blue_eel_no_inactivity_warning.sql"),
            include_str!("../../migrations/0035_blue_eel_forget_turned_away.sql"),
            include_str!("../../migrations/0037_blue_eel_admin_in_app.sql"),
            include_str!("../../migrations/0038_blue_eel_labels.sql"),
        ))
        .unwrap();
        db.execute_batch(include_str!(
            "../../migrations/0033_blue_eel_experts_logs_end.sql"
        ))
        .unwrap();
        db.execute_batch(include_str!("../../migrations/0034_blue_eel_waiting.sql"))
            .unwrap();
        Self { db, budget }
    }

    /// As [`Self::batch`], for SQL that may refuse.
    pub fn try_batch(&self, sql: &str) -> rusqlite::Result<()> {
        self.db.execute_batch(sql)
    }

    /// Runs `sql` as is, to set up a case the routes can't reach.
    pub fn write_sql(&self, sql: &str) {
        self.db.execute_batch(sql).unwrap();
    }

    /// Every table the migrations make.
    pub fn tables(&self) -> Vec<String> {
        let sql = "SELECT name FROM sqlite_master WHERE type = 'table'";
        let mut statement = self.db.prepare(sql).unwrap();
        let names = statement.query_map([], |r| r.get(0)).unwrap();
        names.map(Result::unwrap).collect()
    }

    /// Blue Eel's database with the personas' `sample` column too
    /// (migration 0022), for the routes pinned by `persona::Scoped`.
    pub fn with_personas() -> Self {
        let db = Self::new();
        db.batch(include_str!("../../migrations/0022_blue_eel_personas.sql"));
        db
    }

    /// How many rows `table` holds.
    pub fn count(&self, table: &str) -> i64 {
        self.db
            .query_row(&format!("SELECT COUNT(*) FROM {table}"), [], |r| r.get(0))
            .unwrap()
    }

    /// Makes `table` hold exactly the rows `from`'s does.
    pub fn copy(&self, table: &str, from: &Self) {
        let mut statement = from.db.prepare(&format!("SELECT * FROM {table}")).unwrap();
        let columns = statement.column_count();
        let slots = vec!["?"; columns].join(", ");
        let mut rows = statement.query([]).unwrap();
        // The history can't be deleted from, so its own rows are skipped.
        if !table.ends_with("_history") {
            self.db
                .execute(&format!("DELETE FROM {table}"), [])
                .unwrap();
        }
        while let Some(row) = rows.next().unwrap() {
            let values: Vec<Sql> = (0..columns).map(|i| row.get(i).unwrap()).collect();
            self.db
                .execute(
                    &format!("INSERT OR IGNORE INTO {table} VALUES ({slots})"),
                    params_from_iter(values),
                )
                .unwrap();
        }
    }

    /// Every row of `table` as text, to check what is never kept.
    pub fn dump(&self, table: &str) -> String {
        use std::fmt::Write as _;
        let mut statement = self.db.prepare(&format!("SELECT * FROM {table}")).unwrap();
        let columns = statement.column_count();
        let mut out = String::new();
        let mut rows = statement.query([]).unwrap();
        while let Some(row) = rows.next().unwrap() {
            for i in 0..columns {
                let value: Sql = row.get(i).unwrap();
                let _ = write!(out, "{value:?} ");
            }
            out.push('\n');
        }
        out
    }

    /// The guardian history's events, oldest first.
    pub fn events(&self) -> Vec<String> {
        let mut statement = self
            .db
            .prepare("SELECT event FROM blue_eel_learner_history ORDER BY at, rowid")
            .unwrap();
        statement
            .query_map([], |r| r.get(0))
            .unwrap()
            .map(Result::unwrap)
            .collect()
    }

    /// The names of the indexes a migration made on `table`, sorted.
    pub fn indexes(&self, table: &str) -> Vec<String> {
        let mut statement = self
            .db
            .prepare(&format!(
                "SELECT name FROM pragma_index_list('{table}') WHERE origin = 'c' ORDER BY name"
            ))
            .unwrap();
        statement
            .query_map([], |r| r.get(0))
            .unwrap()
            .map(Result::unwrap)
            .collect()
    }

    /// The columns of `table`, in order; empty when there is no such table.
    pub fn columns(&self, table: &str) -> Vec<String> {
        let mut statement = self
            .db
            .prepare(&format!("SELECT name FROM pragma_table_info('{table}')"))
            .unwrap();
        statement
            .query_map([], |r| r.get(0))
            .unwrap()
            .map(Result::unwrap)
            .collect()
    }

    /// Runs `sql` as is, to try what the triggers refuse.
    pub fn raw(&self, sql: &str) -> rusqlite::Result<usize> {
        self.db.execute(sql, [])
    }

    /// The one integer `sql` selects.
    pub fn query_i64(&self, sql: &str) -> i64 {
        self.db.query_row(sql, [], |r| r.get(0)).unwrap()
    }

    /// Runs every statement in `sql`, as `wrangler d1 execute --file` does.
    pub fn batch(&self, sql: &str) {
        self.db.execute_batch(sql).unwrap();
    }

    fn params(statement: &Statement) -> Vec<Sql> {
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
}

fn database(e: &rusqlite::Error) -> Error {
    Error::Database {
        message: e.to_string(),
    }
}

impl FeedbackDb for Sqlite {
    #[allow(clippy::unused_async_trait_impl)] // D1's signature.
    async fn all<T: DeserializeOwned>(&self, query: &Select) -> Result<Vec<T>, Error> {
        let statement = Statement::select(query)?;
        check_statement(&statement)?;
        let mut prepared = self.db.prepare(statement.sql()).map_err(|e| database(&e))?;
        let names: Vec<String> = prepared.column_names().map(str::to_owned).collect();
        let rows = prepared
            .query_map(params_from_iter(Self::params(&statement)), |row| {
                let mut object = serde_json::Map::new();
                for (i, name) in names.iter().enumerate() {
                    let value = match row.get::<_, Sql>(i)? {
                        Sql::Text(t) => serde_json::Value::from(t),
                        Sql::Integer(n) => serde_json::Value::from(n),
                        Sql::Real(n) => serde_json::Value::from(n),
                        Sql::Null | Sql::Blob(_) => serde_json::Value::Null,
                    };
                    object.insert(name.clone(), value);
                }
                Ok(serde_json::Value::Object(object))
            })
            .map_err(|e| database(&e))?;
        rows.map(|row| {
            let row = row.map_err(|e| database(&e))?;
            serde_json::from_value(row).map_err(|e| Error::Database {
                message: e.to_string(),
            })
        })
        .collect()
    }

    #[allow(clippy::unused_async_trait_impl)] // D1's signature.
    async fn write(&self, writes: &[Write]) -> Result<(), Error> {
        let batch = WriteBatch::new(budget::day(NOW * 1000), self.budget, writes)?;
        let tx = self.db.unchecked_transaction().map_err(|e| database(&e))?;
        for statement in &batch.statements {
            check_statement(statement)?;
            tx.execute(statement.sql(), params_from_iter(Self::params(statement)))
                .map_err(|e| budget::refused(self.budget, &e.to_string()))?;
        }
        tx.commit().map_err(|e| database(&e))
    }
}

const EXPERT: Author = Author {
    sub: "auth0|expert",
    admin: false,
};

const ADMIN: Author = Author {
    sub: "auth0|owner",
    admin: true,
};

fn get(db: &Sqlite, who: Author) -> FeedbackPage {
    let answer = run(handle(db, who, "GET", "", NOW));
    assert_eq!(answer.status, 200, "{}", answer.body);
    serde_json::from_str(&answer.body).unwrap()
}

fn post(db: &Sqlite, who: Author, action: &Action) -> (u16, String) {
    let body = serde_json::to_string(action).unwrap();
    let answer = run(handle(db, who, "POST", &body, NOW));
    (answer.status, answer.body)
}

fn add(letter: &str, text: &str) -> Action {
    Action::Add {
        version: "v2".into(),
        aligned: false,
        letter: letter.into(),
        tags: vec!["size".into(), "shape".into()],
        text: text.into(),
        name: "Ana".into(),
        keep_out_of_repo: false,
    }
}

/// A setup from the Practice lab, with `on_screen` showing.
pub fn practice(on_screen: Option<&str>) -> Practice {
    Practice {
        modes: [
            ("letters", "v1"),
            ("aligned", "on"),
            ("live-feedback", "on"),
        ]
        .map(|(mode, choice)| (mode.to_owned(), choice.to_owned()))
        .into(),
        on_screen: on_screen.map(str::to_owned),
        width: Width::Medium,
        input: Input::Pen,
    }
}

fn add_practice(practice: Practice) -> Action {
    Action::AddPractice {
        tags: vec!["hints".into(), "check".into()],
        text: "The orange came too late.".into(),
        name: "Ana".into(),
        practice,
    }
}

fn first_id(db: &Sqlite) -> String {
    get(db, EXPERT).notes[0].id.clone()
}

fn history(db: &Sqlite) -> Vec<String> {
    let mut statement = db
        .db
        .prepare("SELECT change FROM blue_eel_feedback_history ORDER BY at, change")
        .unwrap();
    statement
        .query_map([], |row| row.get::<_, String>(0))
        .unwrap()
        .map(Result::unwrap)
        .collect()
}

#[test]
fn a_note_from_before_practice_notes_is_still_a_letters() {
    let db = Sqlite::new();
    db.write_sql(
        "INSERT INTO blue_eel_feedback (id, version, aligned, letter, tags, body, author_sub, author_name, at, state, keep_out_of_repo)
         VALUES ('old', 'v2', 0, 'a', 'shape', 'Old', 'auth0|expert', 'Ana', 1, 'open', 0)",
    );
    assert_eq!(get(&db, EXPERT).notes[0].practice, None);
}

#[test]
fn an_expert_leaves_a_note_and_everyone_sees_it() {
    let db = Sqlite::new();
    assert_eq!(get(&db, EXPERT).notes.len(), 0);
    let (status, body) = post(&db, EXPERT, &add("a", "  The tail of a is too short. "));
    assert_eq!(status, 200, "{body}");
    let page: FeedbackPage = serde_json::from_str(&body).unwrap();
    assert!(!page.may_set_state);
    let note = &page.notes[0];
    assert_eq!(note.text, "The tail of a is too short.");
    assert_eq!(note.letter, "a");
    assert_eq!(note.version, "v2");
    assert_eq!(note.tags, ["shape", "size"]);
    assert_eq!(note.author, "Ana");
    assert_eq!(note.state, State::Open);
    assert_eq!(note.at, NOW);
    assert!(!body.contains("auth0|"), "never the author's account ID");
    let seen_by_admin = get(&db, ADMIN);
    assert!(seen_by_admin.may_set_state);
    // New to everyone but its author.
    assert!(seen_by_admin.notes[0].new && !note.new);
    let mut same = seen_by_admin.notes.clone();
    same[0].new = false;
    assert_eq!(same, page.notes);
    assert_eq!(history(&db), ["added"]);
}

#[test]
fn a_practice_note_keeps_its_setup_and_nothing_else() {
    let db = Sqlite::new();
    let (status, body) = post(&db, EXPERT, &add_practice(practice(Some("have"))));
    assert_eq!(status, 200, "{body}");
    let note = &get(&db, ADMIN).notes[0];
    assert_eq!(note.practice, Some(practice(Some("have"))));
    assert_eq!(note.tags, ["check", "hints"]);
    // The lettering version and what was on screen, as a letter's note has.
    assert_eq!((note.version.as_str(), note.aligned), ("v1", true));
    assert_eq!(note.letter, "have");
    assert_eq!(history(&db), ["added"]);
    assert!(db.dump("blue_eel_feedback").contains("\"practice\""));
}

#[test]
fn a_practice_note_never_carries_anything_typed() {
    let db = Sqlite::new();
    // A learner's name practiced as a word, a mode Blue Eel doesn't have
    // and a choice a mode doesn't have.
    let mut mode = practice(None);
    mode.modes.insert("learner".into(), "Zoe".into());
    let mut choice = practice(None);
    choice.modes.insert("font".into(), "Zoe".into());
    for refused in [practice(Some("Zoe")), practice(Some("")), mode, choice] {
        let (status, body) = post(&db, EXPERT, &add_practice(refused.clone()));
        assert_eq!(status, 400, "{refused:?}: {body}");
    }
    // Nor a field beside the ones the page shows.
    let mut extra = serde_json::json!(add_practice(practice(None)));
    extra["practice"]["learner"] = "Zoe".into();
    let answer = run(handle(&db, EXPERT, "POST", &extra.to_string(), NOW));
    assert_eq!(answer.status, 400, "{}", answer.body);
    assert_eq!(db.count("blue_eel_feedback"), 0);
}

#[test]
fn a_practice_note_is_done_without_a_lettering_version() {
    let db = Sqlite::new();
    post(&db, EXPERT, &add_practice(practice(None)));
    let done = Action::SetState {
        id: first_id(&db),
        state: State::Done,
        done_in: None,
    };
    assert_eq!(post(&db, EXPERT, &done).0, 403);
    assert_eq!(post(&db, ADMIN, &done).0, 200);
    let note = &get(&db, EXPERT).notes[0];
    assert_eq!((note.state, note.done_in.as_deref()), (State::Done, None));
}

#[test]
fn experts_reply_oldest_first() {
    let db = Sqlite::new();
    post(&db, EXPERT, &add("g", "The descender should curve left."));
    let id = first_id(&db);
    for (who, text, name) in [(ADMIN, "Agreed.", "Jim"), (EXPERT, "Thanks!", "Ana")] {
        let reply = Action::Reply {
            id: id.clone(),
            text: text.into(),
            name: name.into(),
        };
        // Different times keep the order clear.
        let body = serde_json::to_string(&reply).unwrap();
        let at = if name == "Jim" { NOW + 1 } else { NOW + 2 };
        assert_eq!(run(handle(&db, who, "POST", &body, at)).status, 200);
    }
    let replies = &get(&db, EXPERT).notes[0].replies;
    assert_eq!(
        replies,
        &[
            Reply {
                new: true,
                text: "Agreed.".into(),
                author: "Jim".into(),
                at: NOW + 1
            },
            Reply {
                new: false,
                text: "Thanks!".into(),
                author: "Ana".into(),
                at: NOW + 2
            },
        ]
    );
    assert_eq!(history(&db), ["added", "replied", "replied"]);
}

#[test]
fn a_reply_to_a_missing_note_is_a_404() {
    let db = Sqlite::new();
    let reply = Action::Reply {
        id: "nope".into(),
        text: "Hello".into(),
        name: "Ana".into(),
    };
    assert_eq!(post(&db, EXPERT, &reply).0, 404);
    assert_eq!(history(&db).len(), 0);
}

#[test]
fn only_the_admin_moves_a_note_and_done_names_a_version() {
    let db = Sqlite::new();
    post(&db, EXPERT, &add("k", "The arm and leg should meet."));
    let id = first_id(&db);
    let done = |done_in: Option<&str>| Action::SetState {
        id: id.clone(),
        state: State::Done,
        done_in: done_in.map(str::to_owned),
    };
    let (status, body) = post(&db, EXPERT, &done(Some("v3")));
    assert_eq!(status, 403, "{body}");
    assert_eq!(post(&db, ADMIN, &done(None)).0, 400);
    assert_eq!(post(&db, ADMIN, &done(Some("ideal"))).0, 400);
    assert_eq!(post(&db, ADMIN, &done(Some("v3"))).0, 200);
    let note = &get(&db, EXPERT).notes[0];
    assert_eq!(note.state, State::Done);
    assert_eq!(note.done_in.as_deref(), Some("v3"));

    let reopen = Action::SetState {
        id: id.clone(),
        state: State::Open,
        done_in: Some("v9".into()),
    };
    // Later, so the history ID differs from the first change's.
    let body = serde_json::to_string(&reopen).unwrap();
    assert_eq!(run(handle(&db, ADMIN, "POST", &body, NOW + 5)).status, 200);
    let note = &get(&db, EXPERT).notes[0];
    assert_eq!((note.state, note.done_in.as_deref()), (State::Open, None));
    assert_eq!(history(&db), ["added", "state", "state"]);
}

#[test]
fn bad_notes_are_refused_with_what_to_fix() {
    let db = Sqlite::new();
    let mut cases = vec![
        (add("ab", "x"), "one letter"),
        (add("a", "   "), "write something"),
        (add("a", &"x".repeat(2001)), "2,000"),
    ];
    let mut bad_version = add("a", "x");
    if let Action::Add { version, .. } = &mut bad_version {
        *version = "v2; DROP TABLE".into();
    }
    cases.push((bad_version, "lettering version"));
    let mut bad_tag = add("a", "x");
    if let Action::Add { tags, .. } = &mut bad_tag {
        tags.push("vibes".into());
    }
    cases.push((bad_tag, "a tag is"));
    for (action, words) in cases {
        let (status, body) = post(&db, EXPERT, &action);
        assert_eq!(status, 400, "{action:?}");
        assert!(body.contains(words), "{body}");
    }
    for junk in ["", "{}", r#"{"action":"delete","id":"x"}"#, "not json"] {
        assert_eq!(
            run(handle(&db, EXPERT, "POST", junk, NOW)).status,
            400,
            "{junk}"
        );
    }
    assert_eq!(get(&db, EXPERT).notes.len(), 0);
}

#[test]
fn the_same_note_sent_twice_in_a_second_is_kept_once() {
    let db = Sqlite::new();
    assert_eq!(post(&db, EXPERT, &add("a", "Same")).0, 200);
    let (status, body) = post(&db, EXPERT, &add("a", "Same"));
    assert_eq!(status, 503);
    assert!(body.contains("sent it twice"), "{body}");
    assert_eq!(get(&db, EXPERT).notes.len(), 1);
}

#[test]
fn past_the_daily_budget_nothing_is_kept() {
    // The charge row and the note's rows don't fit in 3.
    let db = Sqlite::with_budget(3);
    let (status, body) = post(&db, EXPERT, &add("a", "Too much today"));
    assert_eq!(status, 503);
    assert!(body.contains("try again tomorrow"), "{body}");
    assert_eq!(get(&db, EXPERT).notes.len(), 0);
    assert_eq!(history(&db).len(), 0);
}

#[test]
fn the_history_is_append_only() {
    let db = Sqlite::new();
    post(&db, EXPERT, &add("a", "Kept"));
    // `../retention/tests.rs` ends the rows three years old. This one is
    // from `NOW`.
    for (sql, why) in [
        (
            "UPDATE blue_eel_feedback_history SET change = 'x'",
            "append-only",
        ),
        (
            "DELETE FROM blue_eel_feedback_history",
            "kept for three years",
        ),
    ] {
        let refused = db.db.execute(sql, []).unwrap_err().to_string();
        assert!(refused.contains(why), "{refused}");
    }
}

#[test]
fn a_note_kept_out_of_the_repo_says_so() {
    let db = Sqlite::new();
    let mut private = add("b", "Just between us");
    if let Action::Add {
        keep_out_of_repo,
        aligned,
        tags,
        ..
    } = &mut private
    {
        *keep_out_of_repo = true;
        *aligned = true;
        tags.clear();
    }
    post(&db, EXPERT, &private);
    let note = &get(&db, EXPERT).notes[0];
    assert!(note.keep_out_of_repo && note.aligned);
    assert_eq!(note.tags.len(), 0);
}

/// The page and actions the app reads, in `tests/feedback-wire.json`; the
/// app's test reads the same file with its own copy of the types.
#[test]
fn the_wire_file_is_what_the_worker_sends_and_takes() {
    #[derive(serde::Deserialize)]
    struct Wire {
        page: FeedbackPage,
        actions: Vec<Action>,
    }
    let wire: Wire = serde_json::from_str(include_str!("../../tests/feedback-wire.json")).unwrap();
    let db = Sqlite::new();
    let mut at = NOW;
    for action in &wire.actions {
        let body = serde_json::to_string(action).unwrap();
        let answer = run(handle(&db, ADMIN, "POST", &body, at));
        assert_eq!(answer.status, 200, "{action:?}: {}", answer.body);
        at += 60;
    }
    let mut page = get(&db, ADMIN);
    // The IDs are hashes; the file names them for reading. It also marks
    // two notes as new and moved for the app, while the admin wrote all of
    // these, so none is news to them.
    for (note, named) in page.notes.iter_mut().zip(&wire.page.notes) {
        assert!(!note.has_news());
        note.id.clone_from(&named.id);
        (note.new, note.moved) = (named.new, named.moved);
    }
    assert_eq!(page, wire.page);
    let _: Vec<Note> = page.notes;
}
