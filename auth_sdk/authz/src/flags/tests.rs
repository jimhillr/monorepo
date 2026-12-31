//! The flags logic on the memory store, and the D1 store's SQL on real
//! SQLite: the resolver's order, failing closed, the cache, who may change
//! what, personas that only narrow, the `sample` rule, batches all or
//! nothing and the hash chain.

use std::future::Future;
use std::pin::pin;
use std::task::{Context, Poll, Waker};

use rusqlite::{Connection, params_from_iter};

use super::sql::{Sql, Statement, Value};
use super::*;
use crate::access::tests::end_up_to;
use crate::access::{Access, FLAGS_LOG, MemoryStore};
use crate::levels::Levels;
use crate::{Relationship, Schema};

const SCHEMA: &str = "definition user {}
    definition blue_eel {
      relation admin: user
      relation domain_expert: user
      relation reviewer: user
      permission appoint = admin
      permission tune = domain_expert + admin
      permission review = reviewer + domain_expert + admin
    }";

const LEVELS: &str = r#"
    [[level]]
    relation = "domain_expert"
    name = "Domain expert"
    description = "Reviews the lettering."

    [[level]]
    relation = "reviewer"
    name = "Reviewer"
    description = "Reads the feedback."
"#;

const FLAGS: &str = r#"
    [[flag]]
    key = "sponsor"
    description = "The sponsor buttons."

    [[flag]]
    key = "theme"
    description = "The colors."
    choices = ["classic", "earthy", "bright"]
"#;

const PERSONAS: &str = r#"
    [[sample]]
    key = "sample_family"
    description = "A sample guardian and two learners."

    [[persona]]
    key = "guardian"
    name = "Guardian \"G\""
    description = "A parent."
    flags = { theme = "bright" }
    level = "reviewer"
    sample = "sample_family"

    [[persona]]
    key = "new_fan"
    name = "New fan"
    description = "Nothing picked yet."
    flags = { sponsor = "on" }
"#;

const JIM: &str = "auth0|jim";
const ANN: &str = "auth0|ann";
const BOB: &str = "auth0|bob";
const NOW: u64 = 1_765_000_000;

/// Runs a future whose stores never wait (memory or SQLite).
fn run<F: Future>(future: F) -> F::Output {
    let mut future = pin!(future);
    match future
        .as_mut()
        .poll(&mut Context::from_waker(Waker::noop()))
    {
        Poll::Ready(out) => out,
        Poll::Pending => panic!("the test stores never wait"),
    }
}

/// Jim is the admin; Ann is a reviewer.
fn access() -> Access<MemoryStore> {
    let schema = Schema::parse(SCHEMA).unwrap();
    let levels = Levels::parse(LEVELS, &schema).unwrap();
    let admins = Relationship::parse_lines(&format!("blue_eel:main#admin@user:{JIM}")).unwrap();
    let a = Access::new(schema, levels, admins, MemoryStore::new()).unwrap();
    run(a.appoint(JIM, ANN, "reviewer", "", "reads", NOW)).unwrap();
    a
}

fn service<S: FlagStore>(store: S) -> FlagService<S> {
    let schema = Schema::parse(SCHEMA).unwrap();
    let levels = Levels::parse(LEVELS, &schema).unwrap();
    let flags = Flags::parse(FLAGS).unwrap();
    let personas = Personas::parse(PERSONAS, &flags, Some(&levels)).unwrap();
    FlagService::new(flags, personas, store)
}

fn choices(r: &Resolved) -> (Option<&str>, Option<&str>) {
    (r.choice("sponsor"), r.choice("theme"))
}

/// The same story on any store: the resolver's order, end to end.
fn story<S: FlagStore>(store: S) -> FlagService<S> {
    let a = access();
    let f = service(store);
    run(async {
        let fresh = f.resolve(Some(ANN), NOW).await;
        assert_eq!(
            choices(&fresh),
            (Some("off"), Some("classic")),
            "code defaults"
        );
        assert!(!fresh.is_on("sponsor"));

        f.set_state(&a, JIM, "sponsor", State::On, "launch", NOW)
            .await
            .unwrap();
        assert_eq!(f.resolve(None, NOW).await.choice("sponsor"), Some("on"));

        f.set_state(&a, JIM, "sponsor", State::Some, "pull back", NOW + 1)
            .await
            .unwrap();
        f.set_for(&a, JIM, ANN, "sponsor", "on", "trying it", None, NOW + 2)
            .await
            .unwrap();
        assert_eq!(
            f.resolve(Some(ANN), NOW + 2).await.choice("sponsor"),
            Some("on")
        );
        assert_eq!(
            f.resolve(Some(BOB), NOW + 2).await.choice("sponsor"),
            Some("off")
        );
        assert_eq!(
            f.resolve(None, NOW + 2).await.choice("sponsor"),
            Some("off")
        );

        f.set_for(
            &a,
            JIM,
            BOB,
            "theme",
            "earthy",
            "a week",
            Some(NOW + 100),
            NOW + 3,
        )
        .await
        .unwrap();
        assert_eq!(
            f.resolve(Some(BOB), NOW + 99).await.choice("theme"),
            Some("earthy")
        );
        assert_eq!(
            f.resolve(Some(BOB), NOW + 100).await.choice("theme"),
            Some("classic"),
            "an end date ends it"
        );

        f.clear_for(&a, JIM, ANN, "sponsor", "done", NOW + 4)
            .await
            .unwrap();
        assert_eq!(
            f.resolve(Some(ANN), NOW + 4).await.choice("sponsor"),
            Some("off")
        );

        persona_story(&a, &f).await;
    });
    f
}

/// The rest of [`story`]: a persona on, off by itself, and stopped, then
/// the history it all left.
async fn persona_story<S: FlagStore>(a: &Access<MemoryStore>, f: &FlagService<S>) {
    {
        f.start_persona(a, JIM, "guardian", NOW + 5).await.unwrap();
        let as_guardian = f.resolve(Some(JIM), NOW + 5).await;
        assert_eq!(choices(&as_guardian), (Some("off"), Some("bright")));
        let persona = as_guardian.persona().unwrap();
        assert_eq!(persona.level.as_deref(), Some("reviewer"));
        assert_eq!(persona.expires_at, NOW + 5 + PERSONA_SECS);
        assert_eq!(
            f.resolve(Some(ANN), NOW + 5).await.persona(),
            None,
            "for Jim only"
        );
        assert!(
            f.resolve(Some(JIM), NOW + 5 + PERSONA_SECS)
                .await
                .persona()
                .is_none(),
            "8 hours, then it ends by itself"
        );
        assert!(f.stop_persona(JIM, NOW + 6).await.unwrap().is_some());
        assert!(f.resolve(Some(JIM), NOW + 6).await.persona().is_none());
        assert_eq!(f.stop_persona(JIM, NOW + 7).await.unwrap(), None);

        let history = f.history(a, JIM).await.unwrap();
        let rows: Vec<_> = history
            .iter()
            .map(|e| {
                (
                    e.sub.as_str(),
                    e.flag.as_str(),
                    e.before.as_deref(),
                    e.after.as_deref(),
                )
            })
            .collect();
        assert_eq!(
            rows,
            [
                (EVERYONE, "sponsor", None, Some("on")),
                (EVERYONE, "sponsor", Some("on"), Some("some")),
                (ANN, "sponsor", None, Some("on")),
                (BOB, "theme", None, Some("earthy")),
                (ANN, "sponsor", Some("on"), None),
                (JIM, PERSONA_FLAG, None, Some("guardian")),
                (JIM, PERSONA_FLAG, Some("guardian"), None),
            ]
        );
        assert_eq!(f.verify_history().await.unwrap(), Ok(()));
    }
}

#[test]
fn the_resolver_runs_persona_then_own_then_everyone_then_default() {
    story(MemoryFlagStore::new());
}

#[test]
fn the_same_story_runs_on_sqlite() {
    let f = story(SqliteFlagStore::new());
    let db = &f.store().db;
    assert!(
        db.execute("UPDATE blue_eel_flag_history SET why = 'x'", [])
            .is_err()
    );
    assert!(db.execute("DELETE FROM blue_eel_flag_history", []).is_err());
    assert!(
        db.execute(
            "INSERT INTO blue_eel_flag_states VALUES ('sponsor', 'preview', 'x', 1) \
             ON CONFLICT (flag) DO UPDATE SET state = excluded.state",
            []
        )
        .is_err(),
        "the CHECK refuses a word that isn't a state"
    );
}

#[test]
fn a_store_error_gives_the_code_defaults() {
    let a = access();
    let f = service(MemoryFlagStore::new());
    run(async {
        f.set_state(&a, JIM, "theme", State::On, "go", NOW)
            .await
            .unwrap();
        f.start_persona(&a, JIM, "new_fan", NOW).await.unwrap();
        f.store().fail(true);
        let r = f.resolve(Some(JIM), NOW + STATES_CACHE_SECS).await;
        assert_eq!(choices(&r), (Some("off"), Some("classic")));
        assert!(r.persona().is_none());
        assert_eq!(r.session(), Session::Real);
        assert!(matches!(
            f.set_state(&a, JIM, "theme", State::Off, "x", NOW).await,
            Err(FlagError::Store(_))
        ));
    });
}

#[test]
fn rows_the_app_doesnt_declare_count_as_no_row() {
    let store = MemoryFlagStore::new();
    store.put_raw_state(StateRow {
        flag: "theme".to_owned(),
        state: "preview".to_owned(),
        set_by: JIM.to_owned(),
        set_at: NOW,
    });
    store.put_raw_state(StateRow {
        flag: "ghost".to_owned(),
        state: "on".to_owned(),
        set_by: JIM.to_owned(),
        set_at: NOW,
    });
    let raw = |flag: &str, choice: &str, expires_at| UserSetting {
        sub: ANN.to_owned(),
        flag: flag.to_owned(),
        choice: choice.to_owned(),
        expires_at,
        set_by: JIM.to_owned(),
        set_at: NOW,
        why: "x".to_owned(),
    };
    store.put_raw_user(raw("sponsor", "maybe", None));
    store.put_raw_user(raw("ghost", "on", None));
    store.put_raw_user(raw(PERSONA_FLAG, "guardian", None)); // No end: not a persona.
    let f = service(store);
    let r = run(f.resolve(Some(ANN), NOW));
    assert_eq!(choices(&r), (Some("off"), Some("classic")));
    assert_eq!(r.choice("ghost"), None);
    assert!(!r.is_on("ghost"));
    assert!(r.persona().is_none());
    f.store()
        .put_raw_user(raw(PERSONA_FLAG, "nobody", Some(NOW + 10)));
    assert!(run(f.resolve(Some(ANN), NOW)).persona().is_none());
}

#[test]
fn states_for_everyone_are_read_once_a_minute() {
    let a = access();
    let f = service(MemoryFlagStore::new());
    run(async {
        f.resolve(None, NOW).await;
        f.resolve(Some(ANN), NOW + 30).await;
        f.resolve(None, NOW + STATES_CACHE_SECS - 1).await;
        assert_eq!(f.store().state_reads(), 1);
        f.resolve(None, NOW + STATES_CACHE_SECS).await;
        assert_eq!(f.store().state_reads(), 2);
        f.set_state(&a, JIM, "sponsor", State::On, "go", NOW + 61)
            .await
            .unwrap();
        assert_eq!(
            f.resolve(None, NOW + 62).await.choice("sponsor"),
            Some("on"),
            "a change here clears this isolate's cache"
        );
    });
}

#[test]
fn an_app_with_no_flags_makes_no_calls() {
    let f = FlagService::new(
        Flags::default(),
        Personas::default(),
        MemoryFlagStore::new(),
    );
    let r = run(f.resolve(Some(ANN), NOW));
    assert_eq!(r.choices().count(), 0);
    assert_eq!(f.store().state_reads(), 0);
}

#[test]
fn only_the_admin_sets_flags() {
    let a = access();
    let f = service(MemoryFlagStore::new());
    run(async {
        assert_eq!(
            f.set_state(&a, ANN, "sponsor", State::On, "me", NOW).await,
            Err(FlagError::Forbidden)
        );
        assert_eq!(
            f.set_for(&a, ANN, ANN, "sponsor", "on", "me", None, NOW)
                .await,
            Err(FlagError::Forbidden),
            "not even for themselves"
        );
        assert_eq!(
            f.clear_for(&a, BOB, ANN, "sponsor", "x", NOW).await,
            Err(FlagError::Forbidden)
        );
        assert_eq!(f.history(&a, ANN).await, Err(FlagError::Forbidden));
        assert_eq!(f.user_settings(&a, ANN).await, Err(FlagError::Forbidden));
        assert_eq!(f.states_for_admin(&a, ANN).await, Err(FlagError::Forbidden));
        assert_eq!(
            f.set_state(&a, JIM, "sponsor", State::On, "  ", NOW).await,
            Err(FlagError::NeedsWhy)
        );
        assert_eq!(
            f.set_state(&a, JIM, "ghost", State::On, "x", NOW).await,
            Err(FlagError::UnknownFlag("ghost".to_owned()))
        );
        assert_eq!(
            f.set_for(&a, JIM, ANN, "theme", "neon", "x", None, NOW)
                .await,
            Err(FlagError::UnknownChoice {
                flag: "theme".to_owned(),
                choice: "neon".to_owned()
            })
        );
        assert_eq!(
            f.set_for(&a, JIM, ANN, "theme", "bright", "x", Some(NOW), NOW)
                .await,
            Err(FlagError::EndsInThePast)
        );
        assert!(matches!(
            f.set_for(&a, JIM, "has space", "theme", "bright", "x", None, NOW)
                .await,
            Err(FlagError::BadSubject(_))
        ));
        assert!(
            f.store().history().await.unwrap().is_empty(),
            "nothing written"
        );
    });
}

#[test]
fn personas_are_for_admins_and_only_for_themselves() {
    let a = access();
    let f = service(MemoryFlagStore::new());
    run(async {
        assert_eq!(
            f.start_persona(&a, ANN, "new_fan", NOW).await,
            Err(FlagError::Forbidden),
            "a reviewer isn't a tester"
        );
        assert_eq!(
            f.start_persona(&a, JIM, "ghost", NOW).await,
            Err(FlagError::UnknownPersona("ghost".to_owned()))
        );
        f.start_persona(&a, JIM, "new_fan", NOW).await.unwrap();
        f.start_persona(&a, JIM, "guardian", NOW + 1).await.unwrap();
        let r = f.resolve(Some(JIM), NOW + 1).await;
        assert_eq!(r.persona().unwrap().key, "guardian", "one at a time");
        assert_eq!(
            r.choice("sponsor"),
            Some("off"),
            "new fan's choices went with it"
        );
        assert_eq!(
            f.stop_persona(ANN, NOW + 2).await.unwrap(),
            None,
            "stopping touches only your own"
        );
        assert!(f.resolve(Some(JIM), NOW + 2).await.persona().is_some());
    });
}

#[test]
fn a_persona_only_narrows() {
    let a = access();
    let f = service(MemoryFlagStore::new());
    run(async {
        let real = f.resolve(Some(JIM), NOW).await;
        assert!(f.check(&a, JIM, "appoint", &real).await.unwrap());
        assert!(f.check(&a, JIM, "tune", &real).await.unwrap());

        f.start_persona(&a, JIM, "guardian", NOW).await.unwrap(); // Views as reviewer.
        let as_reviewer = f.resolve(Some(JIM), NOW).await;
        assert!(f.check(&a, JIM, "review", &as_reviewer).await.unwrap());
        assert!(!f.check(&a, JIM, "tune", &as_reviewer).await.unwrap());
        assert!(
            !f.check(&a, JIM, "appoint", &as_reviewer).await.unwrap(),
            "admin powers are hidden"
        );
        assert!(f.check(&a, JIM, "nonsense", &as_reviewer).await.is_err());

        f.start_persona(&a, JIM, "new_fan", NOW).await.unwrap(); // No level.
        let as_fan = f.resolve(Some(JIM), NOW).await;
        assert!(f.check(&a, JIM, "appoint", &as_fan).await.unwrap());

        // Viewing as a higher level never grants: Ann is a reviewer.
        assert!(
            !a.check_as(ANN, "tune", Some("domain_expert"))
                .await
                .unwrap()
        );
        assert!(
            a.check_as(ANN, "review", Some("domain_expert"))
                .await
                .unwrap()
        );
        assert!(!a.check_as(ANN, "review", Some("admin")).await.unwrap());
        assert!(!a.check_as(ANN, "review", Some("ghost")).await.unwrap());
        assert!(!a.check_as(BOB, "review", None).await.unwrap());
    });
}

#[test]
fn a_persona_session_touches_only_sample_rows() {
    let a = access();
    let f = service(MemoryFlagStore::new());
    run(async {
        let real = f.resolve(Some(JIM), NOW).await.session();
        assert_eq!(real, Session::Real);
        assert!(real.may_touch(false) && !real.may_touch(true));
        assert_eq!(real.sample_value(), 0);

        f.start_persona(&a, JIM, "guardian", NOW).await.unwrap();
        let persona = f.resolve(Some(JIM), NOW).await.session();
        assert_eq!(
            persona,
            Session::Persona {
                key: "guardian".to_owned(),
                sample: Some("sample_family".to_owned())
            }
        );
        assert!(persona.may_touch(true) && !persona.may_touch(false));
        assert_eq!(persona.sample_value(), 1);
    });
}

#[test]
fn a_stale_write_changes_nothing() {
    for store in [
        Box::new(MemoryFlagStore::new()) as Box<dyn Committing>,
        Box::new(SqliteFlagStore::new()),
    ] {
        store.stale_write();
    }
}

/// Two admins change flags at once from the same last row: the second
/// batch names a taken history id and nothing of it is kept.
trait Committing {
    fn stale_write(&self);
}

impl<S: FlagStore> Committing for S {
    fn stale_write(&self) {
        let setting = |choice: &str| {
            Change::SetUser(UserSetting {
                sub: ANN.to_owned(),
                flag: "sponsor".to_owned(),
                choice: choice.to_owned(),
                expires_at: None,
                set_by: JIM.to_owned(),
                set_at: NOW,
                why: "x".to_owned(),
            })
        };
        let entry = HistoryEntry {
            id: 1,
            at: NOW,
            actor_sub: JIM.to_owned(),
            sub: ANN.to_owned(),
            flag: "sponsor".to_owned(),
            before: None,
            after: Some("on".to_owned()),
            why: "x".to_owned(),
            prev_hash: crate::access::chain::GENESIS.to_owned(),
            hash: "first".to_owned(),
        };
        run(async {
            self.commit(&setting("on"), &entry).await.unwrap();
            let second = HistoryEntry {
                hash: "second".to_owned(),
                ..entry.clone()
            };
            assert!(self.commit(&setting("off"), &second).await.is_err());
            let mine = self.user_settings(ANN).await.unwrap();
            assert_eq!(mine.len(), 1);
            assert_eq!(mine[0].choice, "on", "the second change didn't land");
            assert_eq!(self.history().await.unwrap().len(), 1);
        });
    }
}

#[test]
fn the_chain_finds_an_edited_row() {
    let a = access();
    let f = service(MemoryFlagStore::new());
    run(async {
        f.set_state(&a, JIM, "sponsor", State::On, "go", NOW)
            .await
            .unwrap();
        f.set_state(&a, JIM, "sponsor", State::Off, "stop", NOW + 1)
            .await
            .unwrap();
        let mut row = f.store().history().await.unwrap()[0].clone();
        row.after = Some("off".to_owned());
        f.store().tamper_with_history(row);
        assert_eq!(f.verify_history().await.unwrap().unwrap_err().id, 1);
    });
}

#[test]
fn the_api_answers_json_for_one_person() {
    let a = access();
    let f = service(MemoryFlagStore::new());
    run(async {
        assert_eq!(
            api::body(&f.resolve(None, NOW).await),
            r#"{"flags":{"sponsor":"off","theme":"classic"},"persona":null}"#
        );
        f.start_persona(&a, JIM, "guardian", NOW).await.unwrap();
        assert_eq!(
            api::body(&f.resolve(Some(JIM), NOW).await),
            format!(
                r#"{{"flags":{{"sponsor":"off","theme":"bright"}},"persona":{{"key":"guardian","name":"Guardian \"G\"","sample":"sample_family","expires_at":{}}}}}"#,
                NOW + PERSONA_SECS
            )
        );
    });
    assert!(api::HEADERS.contains(&("cache-control", "private, no-store")));
}

#[test]
fn a_tenant_is_a_plain_identifier() {
    for bad in ["", "Blue", "a; DROP TABLE x"] {
        assert!(Sql::new(bad).is_err(), "{bad}");
    }
}

/// The D1 store's statements on SQLite, which D1 runs.
struct SqliteFlagStore {
    db: Connection,
    sql: Sql,
}

impl SqliteFlagStore {
    fn new() -> Self {
        let db = Connection::open_in_memory().unwrap();
        let sql = Sql::new("blue_eel").unwrap();
        db.execute_batch(&sql.migration()).unwrap();
        db.execute_batch(&sql.migration()).unwrap(); // Twice is fine.
        Self { db, sql }
    }

    fn rows<T>(
        &self,
        (query, values): Statement,
        row: impl Fn(&rusqlite::Row<'_>) -> rusqlite::Result<T>,
    ) -> Result<Vec<T>, StoreError> {
        let mut statement = self.db.prepare(&query).map_err(err)?;
        let rows = statement
            .query_map(params_from_iter(values.iter().map(sqlite)), row)
            .map_err(err)?;
        rows.collect::<Result<_, _>>().map_err(err)
    }

    fn run(&self, (query, values): Statement) -> Result<(), StoreError> {
        self.db
            .execute(&query, params_from_iter(values.iter().map(sqlite)))
            .map_err(err)?;
        Ok(())
    }
}

#[allow(clippy::unused_async_trait_impl)] // rusqlite never waits; the trait is async for D1.
impl FlagStore for SqliteFlagStore {
    async fn states(&self) -> Result<Vec<StateRow>, StoreError> {
        self.rows((self.sql.states(), vec![]), |row| {
            Ok(StateRow {
                flag: row.get(0)?,
                state: row.get(1)?,
                set_by: row.get(2)?,
                set_at: int(row, 3)?,
            })
        })
    }

    async fn user_settings(&self, sub: &str) -> Result<Vec<UserSetting>, StoreError> {
        self.rows((self.sql.user_settings(), vec![sub.into()]), setting)
    }

    async fn all_user_settings(&self) -> Result<Vec<UserSetting>, StoreError> {
        self.rows((self.sql.all_user_settings(), vec![]), setting)
    }

    async fn last_entry(&self) -> Result<Option<HistoryEntry>, StoreError> {
        Ok(self.rows((self.sql.last_entry(), vec![]), entry)?.pop())
    }

    async fn history(&self) -> Result<Vec<HistoryEntry>, StoreError> {
        self.rows((self.sql.history(), vec![]), entry)
    }

    async fn history_start(&self) -> Result<HistoryStart, StoreError> {
        let Some(query) = self.sql.history_start() else {
            return Ok(HistoryStart::default());
        };
        let start = self
            .rows((query, vec![]), crate::access::tests::start)?
            .pop();
        Ok(start.unwrap_or_default())
    }

    async fn commit(&self, change: &Change, entry: &HistoryEntry) -> Result<(), StoreError> {
        // As D1 runs a batch: one transaction, all or nothing.
        self.db.execute_batch("BEGIN").map_err(err)?;
        for statement in self.sql.commit(change, entry) {
            if let Err(e) = self.run(statement) {
                self.db.execute_batch("ROLLBACK").map_err(err)?;
                return Err(e);
            }
        }
        self.db.execute_batch("COMMIT").map_err(err)
    }
}

fn sqlite(value: &Value) -> rusqlite::types::Value {
    match value {
        Value::Text(t) => rusqlite::types::Value::Text(t.clone()),
        Value::Int(n) => rusqlite::types::Value::Integer(i64::try_from(*n).unwrap()),
        Value::Null => rusqlite::types::Value::Null,
    }
}

#[allow(clippy::needless_pass_by_value)]
fn err(e: rusqlite::Error) -> StoreError {
    StoreError(e.to_string())
}

fn int(row: &rusqlite::Row<'_>, i: usize) -> rusqlite::Result<u64> {
    let n: i64 = row.get(i)?;
    u64::try_from(n).map_err(|_| rusqlite::Error::IntegralValueOutOfRange(i, n))
}

fn setting(row: &rusqlite::Row<'_>) -> rusqlite::Result<UserSetting> {
    let expires_at: Option<i64> = row.get(3)?;
    Ok(UserSetting {
        sub: row.get(0)?,
        flag: row.get(1)?,
        choice: row.get(2)?,
        expires_at: expires_at.map(|n| u64::try_from(n).unwrap_or(0)),
        set_by: row.get(4)?,
        set_at: int(row, 5)?,
        why: row.get(6)?,
    })
}

fn entry(row: &rusqlite::Row<'_>) -> rusqlite::Result<HistoryEntry> {
    Ok(HistoryEntry {
        id: int(row, 0)?,
        at: int(row, 1)?,
        actor_sub: row.get(2)?,
        sub: row.get(3)?,
        flag: row.get(4)?,
        before: row.get(5)?,
        after: row.get(6)?,
        why: row.get(7)?,
        prev_hash: row.get(8)?,
        hash: row.get(9)?,
    })
}

#[test]
fn a_tester_may_only_turn_personas_on_for_themselves() {
    let a = access();
    let f = service(MemoryFlagStore::new());
    run(async {
        a.appoint(JIM, BOB, crate::levels::TESTER, "", "tries personas", NOW)
            .await
            .unwrap();
        assert!(a.is_tester(BOB).await && !a.is_tester(ANN).await);
        assert!(a.may_use_personas(BOB).await && a.may_use_personas(JIM).await);
        assert!(!a.may_use_personas(ANN).await, "a reviewer isn't a tester");
        for permission in ["appoint", "tune", "review"] {
            assert!(
                !a.check(BOB, permission).await.unwrap(),
                "the tester level gives no {permission}"
            );
        }
        assert_eq!(
            f.set_state(&a, BOB, "sponsor", State::On, "mine", NOW)
                .await,
            Err(FlagError::Forbidden),
            "a tester can't set flags"
        );
        assert_eq!(
            f.user_settings(&a, BOB).await,
            Err(FlagError::Forbidden),
            "or read anyone's"
        );
        f.start_persona(&a, BOB, "guardian", NOW).await.unwrap();
        let r = f.resolve(Some(BOB), NOW).await;
        assert_eq!(r.persona().unwrap().key, "guardian");
        assert!(
            !f.check(&a, BOB, "review", &r).await.unwrap(),
            "viewing as a reviewer adds nothing to a tester"
        );
        assert!(f.resolve(Some(ANN), NOW).await.persona().is_none());
        assert!(f.stop_persona(BOB, NOW + 1).await.unwrap().is_some());
    });
}

#[test]
fn a_people_only_flag_is_on_for_chosen_people_and_never_for_everyone() {
    const FLAG: &str = r#"
[[flag]]
key = "bar"
description = "A bar."
people_only = "sponsorship is live"
"#;
    let flags = Flags::parse(FLAG).unwrap();
    let service = FlagService::new(flags.clone(), Personas::default(), MemoryFlagStore::new());
    let a = access();
    let refused = run(service.set_state(&a, JIM, "bar", State::On, "try", NOW));
    assert_eq!(
        refused.unwrap_err().to_string(),
        "`bar` can't be on for everyone until sponsorship is live; you can turn it on for chosen people"
    );
    run(service.set_for(
        &a,
        "auth0|jim",
        "auth0|jim",
        "bar",
        "on",
        "preview",
        None,
        NOW,
    ))
    .unwrap();
    assert!(run(service.resolve(Some("auth0|jim"), NOW)).is_on("bar"));
    assert!(!run(service.resolve(Some("auth0|ann"), NOW)).is_on("bar"));
    assert!(!run(service.resolve(None, NOW)).is_on("bar"));
    // A row left from before the flag was held back turns nothing on.
    let on = [StateRow {
        flag: "bar".into(),
        state: "on".into(),
        set_by: "auth0|jim".into(),
        set_at: NOW,
    }];
    assert!(!Resolved::resolve(&flags, &Personas::default(), Some(&on), None, NOW).is_on("bar"));

    let empty = FLAG.replace("sponsorship is live", " ");
    let error = Flags::parse(&empty).unwrap_err().to_string();
    assert!(error.contains("PER-001"), "{error}");
}

/// As the access history's
/// (`a_history_that_ends_goes_on_from_its_start`), on the flags tables.
#[test]
fn a_flags_history_that_ends_goes_on_from_its_start() {
    // 1970-01-12: three years ago whenever this runs.
    const OLD: u64 = 1_000_000;
    const TABLE: &str = "blue_eel_flag_history";
    let mut store = SqliteFlagStore::new();
    store.sql = store.sql.ending();
    let sql = store.sql.end_migration();
    store.db.execute_batch(&sql).unwrap();
    store.db.execute_batch(&sql).unwrap(); // Twice is fine.
    let (a, f) = (access(), service(store));
    let db = &f.store().db;
    run(async {
        for state in [State::On, State::Off] {
            f.set_state(&a, JIM, "sponsor", state, "why", OLD)
                .await
                .unwrap();
        }
    });
    let all = run(f.history(&a, JIM)).unwrap();
    assert!(db.execute(&format!("DELETE FROM {TABLE}"), []).is_err());
    end_up_to(db, FLAGS_LOG, TABLE, 1).unwrap();
    assert_eq!(run(f.history(&a, JIM)).unwrap(), all[1..]);
    assert_eq!(run(f.verify_history()).unwrap(), Ok(()));
    assert!(verify(&HistoryStart::default(), &all[1..]).is_err());

    end_up_to(db, FLAGS_LOG, TABLE, 2).unwrap();
    let next = run(f.set_state(&a, JIM, "sponsor", State::On, "why", NOW)).unwrap();
    assert_eq!((next.id, &next.prev_hash), (3, &all[1].hash));
    assert_eq!(run(f.verify_history()).unwrap(), Ok(()));
}
