//! The routes' checks, and the whole flow run against SQLite, as D1 would
//! run it.

use product_db::{Statement, Value, check_statement};
use rusqlite::types::Value as Sql;
use rusqlite::{Connection, params_from_iter};

use super::*;

pub(super) const CONFIG: AgentConfig = AgentConfig {
    product: "blue-eel",
    kinds: &["form", "support"],
    since_days: 90,
    roles: &[("expert", 1), ("user", 9)],
    approve_path: "/manage/agent-access",
    limiter: "FEEDBACK_LIMITER",
};
pub(super) const ORIGIN: &str = "https://blue-eel.jimhillr.com";
const ASK: &str = r#"{"product":"blue-eel","reason":"Weekly triage"}"#;
const CODE: &str = "K7QM-2XWD";
pub(super) const NOW: i64 = 1_766_433_600_000;
pub(super) const MINUTE: i64 = 60 * 1000;

fn poll_secret() -> String {
    "0f".repeat(16)
}

pub(super) fn token() -> String {
    "a1".repeat(16)
}

fn from_agent(name: &str) -> Option<String> {
    (name == "content-type").then(|| "application/json".into())
}

fn status<T>(outcome: &Access<T>) -> u16 {
    match outcome {
        Access::Refuse { status, .. } => *status,
        Access::Drop | Access::Act(_) => 202,
    }
}

/// The product's database with one request in it.
pub(super) struct Db(pub(super) Connection);

impl Db {
    fn asked() -> Self {
        let db = Connection::open_in_memory().unwrap();
        db.execute_batch(&migration().unwrap()).unwrap();
        let ask = AccessAsk::parse(ASK).unwrap();
        let db = Self(db);
        db.write(ask_insert(
            &CONFIG,
            &ask,
            CODE,
            &hash_secret(&poll_secret()),
            NOW,
        ));
        db
    }

    pub(super) fn approved() -> Self {
        let db = Self::asked();
        db.write(decide(CODE, Decision::Approved, NOW + MINUTE));
        db.write(grant(&db.request(), NOW + MINUTE));
        db
    }

    pub(super) fn write(&self, write: impl Into<Write>) {
        let statement = match write.into() {
            Write::Insert(q) => Statement::insert(&q),
            Write::Update(q) => Statement::update(&q),
            Write::Delete(q) => Statement::delete(&q),
        }
        .unwrap();
        check_statement(&statement).unwrap();
        self.0
            .execute(statement.sql(), params_from_iter(values(&statement)))
            .unwrap();
    }

    pub(super) fn read<T: serde::de::DeserializeOwned>(&self, select: &Select) -> Vec<T> {
        let statement = Statement::select(select).unwrap();
        check_statement(&statement).unwrap();
        let mut prepared = self.0.prepare(statement.sql()).unwrap();
        let names: Vec<String> = prepared.column_names().map(str::to_owned).collect();
        prepared
            .query_map(params_from_iter(values(&statement)), |row| {
                let mut object = serde_json::Map::new();
                for (i, name) in names.iter().enumerate() {
                    let value = match row.get::<_, Sql>(i)? {
                        Sql::Text(text) => text.into(),
                        Sql::Integer(n) => n.into(),
                        _ => serde_json::Value::Null,
                    };
                    object.insert(name.clone(), value);
                }
                Ok(serde_json::from_value(object.into()).unwrap())
            })
            .unwrap()
            .map(Result::unwrap)
            .collect()
    }

    fn request(&self) -> RequestRow {
        self.read(&find_request(CODE)).remove(0)
    }

    pub(super) fn granted(&self) -> Option<GrantRow> {
        self.read(&find_grant(CODE)).pop()
    }

    /// One poll, as the Worker runs it, making `token` if it may.
    pub(super) fn poll(&self, token: &str, now: i64) -> AccessState {
        match poll_step(&self.request(), self.granted().as_ref(), now) {
            PollStep::Answer(state) => state,
            PollStep::Collect => {
                self.write(collect(CODE, &hash_secret(token), now));
                collected(self.granted().as_ref(), token, now)
            }
        }
    }

    /// Whether `token` lets an agent read.
    fn reads(&self, token: &str, now: i64) -> bool {
        self.read::<GrantRow>(&find_token(token))
            .first()
            .is_some_and(|grant| grant.is_live(now))
    }

    fn live(&self, now: i64) -> usize {
        self.read::<serde_json::Value>(&live_grants(now)).len()
    }
}

fn values(statement: &Statement) -> Vec<Sql> {
    statement
        .values()
        .iter()
        .map(|value| match value {
            Value::Text(text) => Sql::Text(text.clone()),
            Value::Int(n) => Sql::Integer(*n),
            Value::Real(n) => Sql::Real(*n),
            Value::Null => Sql::Null,
        })
        .collect()
}

#[test]
fn an_agent_asks_for_this_product_with_json() {
    let ask = |method: &str, header: &dyn Fn(&str) -> Option<String>, body: &str| {
        check_ask(&CONFIG, method, ORIGIN, header, body.as_bytes())
    };
    let Access::Act(asked) = ask("POST", &from_agent, ASK) else {
        panic!("not kept");
    };
    assert_eq!(asked.reason, "Weekly triage");
    assert_eq!(status(&ask("GET", &from_agent, "")), 405);
    assert_eq!(status(&ask("POST", &|_| None, ASK)), 415);
    assert_eq!(status(&ask("POST", &from_agent, &" ".repeat(1025))), 413);
    let other = ASK.replace("blue-eel", "bear-down");
    assert_eq!(status(&ask("POST", &from_agent, &other)), 400);
    let other_site = |name: &str| match name {
        "origin" => Some("https://evil.example".into()),
        _ => from_agent(name),
    };
    assert_eq!(status(&ask("POST", &other_site, ASK)), 403);
    let synthetic = |name: &str| match name {
        "x-jimhillr-synthetic" => Some("1".into()),
        _ => from_agent(name),
    };
    assert_eq!(ask("POST", &synthetic, ASK), Access::Drop);
}

#[test]
fn a_poll_needs_a_code_and_a_secret() {
    let body = format!(r#"{{"code":"{CODE}","secret":"{}"}}"#, poll_secret());
    let poll = |body: &str| check_poll("POST", ORIGIN, from_agent, body.as_bytes());
    assert!(matches!(poll(&body), Access::Act(_)));
    assert_eq!(status(&poll(&format!(r#"{{"code":"{CODE}"}}"#))), 400);
    assert_eq!(status(&check_poll("GET", ORIGIN, from_agent, b"")), 405);
}

#[test]
fn a_request_keeps_what_the_admin_will_see_and_no_secret() {
    let db = Db::asked();
    let request = db.request();
    assert_eq!(request.reason, "Weekly triage");
    assert_eq!(kinds_of(&request.kinds), ["form", "support"]);
    assert_eq!(request.since, NOW - 90 * DAY_MS);
    assert_ne!(request.secret_hash, poll_secret());
    assert!(request.is_held_by(&poll_secret()));
    assert!(!request.is_held_by(&token()));
    let link = approve_link(&CONFIG, ORIGIN, CODE);
    assert_eq!(
        link,
        "https://blue-eel.jimhillr.com/manage/agent-access/K7QM-2XWD"
    );
}

#[test]
fn an_approved_agent_gets_one_token_for_one_hour() {
    let db = Db::asked();
    assert_eq!(db.poll(&token(), NOW), AccessState::Pending);
    assert!(db.granted().is_none());

    let db = Db::approved();
    assert_eq!(db.live(NOW + MINUTE), 1);
    let AccessState::Granted {
        token: given,
        expires_at,
    } = db.poll(&token(), NOW + 2 * MINUTE)
    else {
        panic!("no token");
    };
    assert_eq!(given, token());
    assert_eq!(expires_at, "2025-12-22T21:01:00Z");
    assert_ne!(db.granted().unwrap().token_hash, Some(token()));
    let end = NOW + MINUTE + GRANT_TTL_MS;
    assert!(db.reads(&token(), end - 1));
    assert!(!db.reads(&token(), end));
    assert!(!db.reads(&poll_secret(), end - 1));
    assert_eq!(db.live(end), 0);

    // The token is handed out once.
    let again = "b2".repeat(16);
    assert_eq!(db.poll(&again, NOW + 3 * MINUTE), AccessState::Expired);
    assert!(!db.reads(&again, NOW + 3 * MINUTE));
}

#[test]
fn two_polls_at_once_make_one_token() {
    let db = Db::approved();
    let (first, second) = (token(), "b2".repeat(16));
    let now = NOW + 2 * MINUTE;
    // Both read the grant before either collected it.
    db.write(collect(CODE, &hash_secret(&first), now));
    db.write(collect(CODE, &hash_secret(&second), now));
    let grant = db.granted();
    assert!(matches!(
        collected(grant.as_ref(), &first, now),
        AccessState::Granted { .. }
    ));
    assert_eq!(
        collected(grant.as_ref(), &second, now),
        AccessState::Expired
    );
}

#[test]
fn a_denied_or_late_request_never_gets_a_token() {
    let db = Db::asked();
    db.write(decide(CODE, Decision::Denied, NOW));
    // The first decision stands.
    db.write(decide(CODE, Decision::Approved, NOW));
    assert!(db.request().is(Decision::Denied));
    assert_eq!(db.poll(&token(), NOW), AccessState::Denied);

    let db = Db::asked();
    let late = NOW + CODE_TTL_MS;
    assert!(db.request().is_waiting(late - 1));
    assert!(!db.request().is_waiting(late));
    db.write(decide(CODE, Decision::Approved, late));
    assert!(!db.request().is(Decision::Approved));
    assert_eq!(db.poll(&token(), late), AccessState::Expired);
}

#[test]
fn revoking_ends_a_grant_at_once() {
    let db = Db::approved();
    let now = NOW + 2 * MINUTE;
    db.poll(&token(), now);
    assert!(db.reads(&token(), now));
    db.write(revoke(CODE, now));
    assert!(!db.reads(&token(), now));
    assert_eq!(db.live(now), 0);

    // Before the agent collected its token, too.
    let db = Db::approved();
    db.write(revoke(CODE, now));
    assert_eq!(db.poll(&token(), now), AccessState::Denied);
    // Approving again can't bring it back.
    db.write(grant(&db.request(), now));
    assert_eq!(db.live(now), 0);
}

#[test]
fn a_grant_unlocks_what_the_request_showed() {
    let db = Db::approved();
    let (request, grant) = (db.request(), db.granted().unwrap());
    assert_eq!(grant.kinds, request.kinds);
    assert_eq!(grant.since, request.since);
    assert_eq!(grant.reason, request.reason);
}

#[test]
fn only_our_bearer_tokens_are_looked_up() {
    let bearer_of = |value: &str| bearer(|name| (name == "authorization").then(|| value.into()));
    assert_eq!(bearer_of(&format!("Bearer {}", token())), Some(token()));
    assert_eq!(bearer_of(&format!("bearer {}", token())), Some(token()));
    for bad in ["", "Bearer", "Bearer nope", "Basic abc"] {
        assert_eq!(bearer_of(bad), None, "{bad}");
    }
    assert_eq!(bearer(|_| None), None);
}

#[test]
fn the_sweep_deletes_what_ended_a_day_ago() {
    let db = Db::approved();
    let rows = |db: &Db| {
        (
            db.read::<RequestRow>(&find_request(CODE)).len(),
            db.read::<GrantRow>(&find_grant(CODE)).len(),
        )
    };
    let sweep_at = |now: i64| sweep(now).into_iter().for_each(|write| db.write(write));
    sweep_at(NOW + ACCESS_KEPT_MS);
    assert_eq!(rows(&db), (1, 1));
    sweep_at(NOW + ACCESS_KEPT_MS + 1);
    assert_eq!(rows(&db), (0, 1));
    sweep_at(NOW + MINUTE + GRANT_TTL_MS + ACCESS_KEPT_MS + 1);
    assert_eq!(rows(&db), (0, 0));
}

#[test]
fn the_list_of_grants_never_reads_a_token_hash() {
    let sql = Statement::select(&live_grants(NOW)).unwrap();
    assert!(!sql.sql().contains("token_hash"), "{}", sql.sql());
}

#[test]
fn the_migration_makes_both_tables() {
    let sql = migration().unwrap();
    assert_eq!(sql, include_str!("../../migrations/0003_agent_access.sql"));
}
