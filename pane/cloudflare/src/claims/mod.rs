//! The generic claims API at `/api/claims/<op>` (pane decision 0002). Anyone
//! who wants to stake a claim on a project registers as a holder, claims a
//! project and optionally one item in it (an issue file), and keeps the
//! claim by heartbeat; a lapsed lease frees it. Agents are one consumer
//! (`chores claims`), people in pane another, tools a third.
//!
//! Every request has passed Cloudflare Access first. A person (an Access
//! JWT with an email) holds as `person`; a service token (agents and tools)
//! holds as `agent` or `tool`, never as a person.
//!
//! Ops, each `POST` with a JSON [`rules::Ask`]: `register`, `heartbeat`,
//! `claim`, `release`, `leave`, and `list` (also `GET`).

#![allow(async_fn_in_trait)]

pub mod rules;

/// Where the claims API is served.
pub const PREFIX: &str = "/api/claims/";

use rules::{Ask, Refusal, refuse};
use serde_json::{Value, json};

/// The database the ops run on: D1 in the Worker, SQLite in the tests.
pub trait Db {
    /// Run a statement; the number of rows it changed.
    async fn run(&self, sql: &str, params: &[Value]) -> Result<i64, String>;
    /// Run a query; its rows as JSON objects.
    async fn rows(&self, sql: &str, params: &[Value]) -> Result<Vec<Value>, String>;
}

fn db_err(e: String) -> Refusal {
    refuse(500, format!("database: {e}"))
}

/// Ops that change nothing, so they skip the prune.
pub fn read_only(op: &str) -> bool {
    op == "list"
}

/// Apply one op at `now` (seconds). Lapsed holders are pruned first, so an
/// expired lease never blocks anyone.
pub async fn handle<D: Db>(db: &D, op: &str, ask: &Ask, now: i64) -> Result<Value, Refusal> {
    let t = json!(now);
    if !read_only(op) {
        db.run(rules::PRUNE_CLAIMS, std::slice::from_ref(&t))
            .await
            .map_err(db_err)?;
        db.run(rules::PRUNE_HOLDERS, std::slice::from_ref(&t))
            .await
            .map_err(db_err)?;
    }
    match op {
        "register" => register(db, ask, t).await,
        "heartbeat" => {
            let n = db
                .run(&rules::heartbeat_sql(), &[t, json!(ask.id)])
                .await
                .map_err(db_err)?;
            if n == 0 {
                return Err(refuse(
                    404,
                    format!("no live holder {}: register again", ask.id),
                ));
            }
            Ok(json!({ "id": ask.id, "last_seen": now }))
        }
        "claim" => claim(db, ask, t).await,
        "release" => {
            db.run(rules::RELEASE, &[json!(ask.id)])
                .await
                .map_err(db_err)?;
            Ok(json!({ "released": ask.id }))
        }
        "leave" => {
            db.run(rules::RELEASE, &[json!(ask.id)])
                .await
                .map_err(db_err)?;
            db.run(rules::LEAVE, &[json!(ask.id)])
                .await
                .map_err(db_err)?;
            Ok(json!({ "left": ask.id }))
        }
        "list" => {
            let holders = db.rows(&rules::list_sql(), &[t]).await.map_err(db_err)?;
            Ok(json!({ "holders": holders }))
        }
        _ => Err(refuse(404, "unknown op")),
    }
}

async fn register<D: Db>(db: &D, ask: &Ask, t: Value) -> Result<Value, Refusal> {
    let lease = rules::check_register(ask)?;
    let params = [
        t,
        json!(ask.kind),
        json!(ask.label.trim()),
        json!(ask.link.trim()),
        json!(lease),
        json!(rules::MAX_HOLDERS),
    ];
    let rows = db
        .rows(&rules::register_sql(), &params)
        .await
        .map_err(db_err)?;
    let Some(id) = rows.first().and_then(|r| r["id"].as_str()) else {
        return Err(refuse(
            429,
            format!("{} holders are live already", rules::MAX_HOLDERS),
        ));
    };
    Ok(json!({ "id": id, "kind": ask.kind, "lease_secs": lease }))
}

async fn claim<D: Db>(db: &D, ask: &Ask, t: Value) -> Result<Value, Refusal> {
    let cap = rules::check_claim(ask)?;
    let (project, item) = (ask.project.trim(), ask.item.trim());
    let params = [
        t.clone(),
        json!(ask.id),
        json!(project),
        json!(item),
        json!(cap),
    ];
    let n = db.run(&rules::claim_sql(), &params).await.map_err(db_err)?;
    if n == 0 {
        let rows = db
            .rows(&rules::why_refused_sql(), &params[..4])
            .await
            .map_err(db_err)?;
        let count = |k: &str| rows.first().and_then(|r| r[k].as_i64()).unwrap_or(0);
        return Err(rules::refusal(
            count("live"),
            count("item_taken"),
            count("on_project"),
            ask,
            cap,
        ));
    }
    // A claim is also a heartbeat.
    db.run(&rules::heartbeat_sql(), &[t, json!(ask.id)])
        .await
        .map_err(db_err)?;
    Ok(json!({ "id": ask.id, "project": project, "item": item, "max_holders": cap }))
}

/// Who passed Access: a person (email) or a service token (its name).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Caller {
    Person(String),
    Service(String),
}

impl Caller {
    /// Sort an Access actor label: emails are people, `service:` names are
    /// service tokens (see `access::validate_claims`), anything else is
    /// neither and gets no claims.
    pub fn from_actor(actor: &str) -> Option<Self> {
        if let Some(name) = actor.strip_prefix(crate::access::SERVICE_PREFIX) {
            return Some(Caller::Service(name.to_string()));
        }
        actor
            .contains('@')
            .then(|| Caller::Person(actor.to_string()))
    }
}

/// Fit a `register` ask to its caller: a person always holds as `person`
/// under their email; a service token holds only as `agent` or `tool`.
pub fn admit(caller: &Caller, mut ask: Ask) -> Result<Ask, Refusal> {
    match caller {
        Caller::Person(email) => {
            ask.kind = "person".into();
            if ask.label.trim().is_empty() {
                ask.label.clone_from(email);
            }
        }
        Caller::Service(_) => {
            if !matches!(ask.kind.as_str(), "agent" | "tool") {
                return Err(refuse(403, "a service token holds as agent or tool"));
            }
        }
    }
    Ok(ask)
}

/// The op in a `/api/claims/<op>` path, if it is one.
pub fn op_of(path: &str) -> Option<&str> {
    let op = path.strip_prefix("/api/claims/")?;
    (!op.is_empty() && !op.contains('/')).then_some(op)
}

/// Turn one `/api/claims/<op>` request into the op and its ask, checking
/// the caller, the method and the body. `list` may be `GET`; the rest are
/// `POST`.
pub fn prepare(
    actor: &str,
    method: &str,
    path: &str,
    body: &str,
) -> Result<(String, Ask), Refusal> {
    let caller = Caller::from_actor(actor)
        .ok_or_else(|| refuse(403, "claims need a person or a service token"))?;
    let op = op_of(path).ok_or_else(|| refuse(404, "no such claims op"))?;
    match (method, op) {
        ("GET", "list") | ("POST", _) => {}
        _ => return Err(refuse(405, "use POST (or GET for list)")),
    }
    let ask: Ask = if body.trim().is_empty() {
        Ask::default()
    } else {
        serde_json::from_str(body).map_err(|_| refuse(400, "body must be a JSON object"))?
    };
    let ask = if op == "register" {
        admit(&caller, ask)?
    } else {
        ask
    };
    Ok((op.to_string(), ask))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prepare_checks_method_and_body() {
        let p = |m: &str, path: &str, b: &str| prepare("service:a", m, path, b).map(|(op, _)| op);
        assert_eq!(p("GET", "/api/claims/list", ""), Ok("list".to_string()));
        assert_eq!(p("GET", "/api/claims/claim", "").map_err(|r| r.0), Err(405));
        assert_eq!(
            p("POST", "/api/claims/claim", "nope").map_err(|r| r.0),
            Err(400)
        );
        let reg = p(
            "POST",
            "/api/claims/register",
            r#"{"kind":"person","label":"x"}"#,
        );
        assert_eq!(reg.map_err(|r| r.0), Err(403));
        assert_eq!(
            prepare("someone", "GET", "/api/claims/list", "")
                .err()
                .map(|r| r.0),
            Some(403)
        );
    }

    #[test]
    fn people_hold_as_people() {
        let caller =
            Caller::from_actor("jim@example.com").unwrap_or(Caller::Service(String::new()));
        let ask = Ask {
            kind: "agent".into(),
            ..Ask::default()
        };
        let a = admit(&caller, ask).unwrap_or_default();
        assert_eq!(a.kind, "person");
        assert_eq!(a.label, "jim@example.com");
    }

    #[test]
    fn service_tokens_never_hold_as_people() {
        let caller = Caller::Service("jimhillr-agents".into());
        assert_eq!(
            Caller::from_actor("service:jimhillr-agents"),
            Some(caller.clone())
        );
        assert_eq!(Caller::from_actor("sub-only"), None);
        let ask = Ask {
            kind: "person".into(),
            ..Ask::default()
        };
        assert_eq!(admit(&caller, ask).err().map(|r| r.0), Some(403));
        let ask = Ask {
            kind: "agent".into(),
            ..Ask::default()
        };
        assert!(admit(&caller, ask).is_ok());
    }

    #[test]
    fn ops_come_from_the_path() {
        assert_eq!(op_of("/api/claims/claim"), Some("claim"));
        assert_eq!(op_of("/api/claims/"), None);
        assert_eq!(op_of("/api/claims/a/b"), None);
        assert_eq!(op_of("/api/health"), None);
    }
}
