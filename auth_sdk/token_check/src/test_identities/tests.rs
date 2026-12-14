//! The signer against the crate's own token rules, and the persona flow
#![allow(clippy::unwrap_used, clippy::expect_used)]
//! against a stand-in app. Needs `openssl`, as `mise run ci` has.

use std::collections::{BTreeMap, BTreeSet};
use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use serde_json::{Value, json};

use super::*;
use crate::token::{self, Policy, Rejection};

const AUDIENCE: &str = "https://manage.test.example/api";

fn dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("test-identities-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

fn policy(tenant: &TestTenant) -> Policy {
    Policy {
        issuer: tenant.issuer().to_owned(),
        audience: AUDIENCE.to_owned(),
        permission: None,
    }
}

/// What the Worker does: parse, check the signature against the served
/// JWKS, then the claims.
fn check(tenant: &TestTenant, token: &str) -> Result<crate::User, Rejection> {
    let jwks = request(
        "GET",
        &format!("{}.well-known/jwks.json", tenant.issuer()),
        &[],
        "",
    )
    .map_err(|_| Rejection::KeysUnavailable)?;
    assert_eq!(jwks.status, 200);
    let unverified = token::parse(token)?;
    token::find_key(&jwks.body, &unverified.kid)?;
    let ok = tenant
        .key()
        .verifies(token)
        .map_err(|_| Rejection::BadSignature)?;
    unverified
        .verified(ok)?
        .check(&policy(tenant), tenant::now())
}

#[test]
fn a_synthetic_token_passes_the_workers_own_check() {
    let dir = dir("check");
    let tenant = TestTenant::start(&dir, 0).unwrap();
    let account = Account::new("ada", AUDIENCE).unwrap();
    let token = tenant.token(&account).unwrap();
    let user = check(&tenant, &token).unwrap();
    assert_eq!(user.sub, "test|ada");
    assert_eq!(user.email.as_deref(), Some("ada@test.invalid"));
    assert!(token.split('.').next().is_some());
    // The key ID carries the marker the release check looks for.
    let parsed = token::parse(&token).unwrap();
    assert_eq!(parsed.kid, MARKER);

    // Another process signs for the same tenant through its folder.
    let again = TestTenant::open(&dir).unwrap();
    assert_eq!(again.issuer(), tenant.issuer());
    assert!(check(&tenant, &again.token(&account).unwrap()).is_ok());
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn the_check_still_refuses_what_it_should() {
    let dir = dir("refuse");
    let tenant = TestTenant::start(&dir, 0).unwrap();
    let expired = Account::new("old", AUDIENCE).unwrap().lifetime(0);
    assert_eq!(
        check(&tenant, &tenant.token(&expired).unwrap()).err(),
        Some(Rejection::Expired)
    );
    let elsewhere = Account::new("ada", "https://other.example/api").unwrap();
    assert_eq!(
        check(&tenant, &tenant.token(&elsewhere).unwrap()).err(),
        Some(Rejection::WrongAudience)
    );
    // A forged token under the same key ID fails the signature.
    let forger = TestTenant::start(&dir.join("forger"), 0).unwrap();
    let forged = forger
        .key()
        .sign(
            &Account::new("eve", AUDIENCE)
                .unwrap()
                .claims(tenant.issuer(), tenant::now()),
        )
        .unwrap();
    assert_eq!(check(&tenant, &forged).err(), Some(Rejection::BadSignature));
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn accounts_are_plainly_synthetic() {
    assert!(Account::new("Ada", AUDIENCE).is_err());
    assert!(Account::new("a b", AUDIENCE).is_err());
    assert!(Account::new("", AUDIENCE).is_err());
    let account = Account::new("owner", AUDIENCE)
        .unwrap()
        .with_permission("manage:x");
    assert_eq!(
        account.admin_grant("blue_eel"),
        "blue_eel:main#admin@user:test|owner"
    );
    let claims = account.claims("http://127.0.0.1:1/", 1000);
    assert_eq!(claims[SYNTHETIC_CLAIM], json!(true));
    assert_eq!(claims["permissions"], json!(["manage:x"]));
    let no_email = account.without_email().claims("http://127.0.0.1:1/", 1000);
    assert!(no_email.get(crate::EMAIL_CLAIM).is_none());
}

/// A stand-in app with the four routes the flow uses, checking tokens the
/// way a Worker would.
#[derive(Default)]
struct FakeApp {
    requests: BTreeSet<String>,
    testers: BTreeSet<String>,
    personas: BTreeMap<String, String>,
    synthetic_headers: usize,
    calls: usize,
}

/// One whole request: the head, then as many body bytes as it says.
fn read_request(stream: &mut std::net::TcpStream) -> String {
    let mut raw = Vec::new();
    let mut buf = [0u8; 4096];
    loop {
        let n = stream.read(&mut buf).unwrap_or(0);
        if n == 0 {
            break;
        }
        raw.extend_from_slice(&buf[..n]);
        let text = String::from_utf8_lossy(&raw);
        if let Some((head, body)) = text.split_once("\r\n\r\n") {
            let length = head
                .lines()
                .find_map(|l| {
                    l.to_ascii_lowercase()
                        .strip_prefix("content-length:")
                        .map(|v| v.trim().parse().unwrap_or(0))
                })
                .unwrap_or(0);
            if body.len() >= length {
                break;
            }
        }
    }
    String::from_utf8_lossy(&raw).into_owned()
}

fn serve_app(tenant: Arc<TestTenant>, admin: String, state: Arc<Mutex<FakeApp>>) -> String {
    let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let base = format!("http://127.0.0.1:{}", listener.local_addr().unwrap().port());
    std::thread::spawn(move || {
        for mut stream in listener.incoming().flatten() {
            let text = read_request(&mut stream);
            let (head, body) = text.split_once("\r\n\r\n").unwrap_or((&text, ""));
            let mut words = head.split_whitespace();
            let (method, path) = (words.next().unwrap_or(""), words.next().unwrap_or(""));
            let header = |name: &str| {
                head.lines().find_map(|l| {
                    let (k, v) = l.split_once(':')?;
                    k.eq_ignore_ascii_case(name).then(|| v.trim().to_owned())
                })
            };
            let mut app = state.lock().unwrap();
            app.calls += 1;
            if header("x-jimhillr-synthetic").as_deref() == Some("1") {
                app.synthetic_headers += 1;
            }
            let sub = token::bearer(header("authorization").as_deref())
                .ok()
                .and_then(|t| check(&tenant, t).ok())
                .map(|u| u.sub);
            let (status, reply) = match (sub, method, path) {
                (None, ..) => (401, json!({"error": "sign in first"})),
                (Some(s), "GET", "/api/access") if s == admin => {
                    let people: Vec<Value> = app
                        .testers
                        .iter()
                        .map(|t| json!({"sub": t, "relation": "tester"}))
                        .collect();
                    (200, json!({"people": people}))
                }
                (Some(s), "POST", "/api/access/request") => {
                    app.requests.insert(s);
                    (200, json!({"requested_at": 1}))
                }
                (Some(s), "POST", "/api/access") if s == admin => {
                    let action: Value = serde_json::from_str(body).unwrap_or(Value::Null);
                    let who = action["sub"].as_str().unwrap_or("").to_owned();
                    if action["action"] == "approve"
                        && action["relation"] == "tester"
                        && app.requests.remove(&who)
                    {
                        app.testers.insert(who);
                        (200, json!({"people": []}))
                    } else {
                        (400, json!({"error": "nobody asked"}))
                    }
                }
                (Some(s), "POST", "/api/personas") if app.testers.contains(&s) => {
                    let action: Value = serde_json::from_str(body).unwrap_or(Value::Null);
                    let key = action["persona"].as_str().unwrap_or("").to_owned();
                    if action["action"] == "start" && key == "new_fan" {
                        app.personas.insert(s, key);
                        (200, json!({}))
                    } else {
                        (400, json!({"error": "no such persona"}))
                    }
                }
                (Some(s), "GET", "/v1/flags") => match app.personas.get(&s) {
                    Some(key) => (
                        200,
                        json!({"flags": {"team_picker": "off"}, "persona": {"key": key, "name": "New fan", "sample": "no_team", "expires_at": 9}}),
                    ),
                    None => (
                        200,
                        json!({"flags": {"team_picker": "on"}, "persona": null}),
                    ),
                },
                _ => (403, json!({"error": "no"})),
            };
            drop(app);
            let body = reply.to_string();
            let _ = stream.write_all(
                format!(
                    "HTTP/1.1 {status} X\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                )
                .as_bytes(),
            );
        }
    });
    base
}

#[test]
fn as_persona_runs_the_testers_steps_and_checks_the_flags() {
    let dir = dir("persona");
    let tenant = Arc::new(TestTenant::start(&dir, 0).unwrap());
    let admin = Account::new("owner", AUDIENCE).unwrap();
    let state = Arc::new(Mutex::new(FakeApp::default()));
    let base = serve_app(tenant.clone(), admin.sub(), state.clone());
    let app = App {
        base: base.clone(),
        api: base,
        audience: AUDIENCE.to_owned(),
        admin,
    };

    let session = as_persona(&tenant, &app, "new_fan").unwrap();
    assert_eq!(session.account.sub(), "test|persona-new-fan");
    assert_eq!(session.choice("team_picker"), Some("off"));
    assert_eq!(session.sample(), Some("no_team"));
    assert!(
        session
            .headers()
            .iter()
            .any(|(k, v)| k == "x-jimhillr-synthetic" && v == "1")
    );
    {
        let app = state.lock().unwrap();
        assert!(app.testers.contains("test|persona-new-fan"));
        assert_eq!(
            app.synthetic_headers, app.calls,
            "every call is marked synthetic"
        );
    }

    // A second run against the same app skips the approval it already has.
    assert!(as_persona(&tenant, &app, "new_fan").is_ok());

    // A persona the app doesn't turn on fails, naming the step.
    let err = as_persona(&tenant, &app, "guardian").unwrap_err();
    assert!(err.0.contains("turn the persona on"), "{err}");
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn as_persona_never_calls_anything_but_loopback() {
    let dir = dir("loopback");
    let tenant = TestTenant::start(&dir, 0).unwrap();
    let app = App {
        base: "https://manage.blue-eel.jimhillr.com".to_owned(),
        api: "https://api.blue-eel.jimhillr.com".to_owned(),
        audience: AUDIENCE.to_owned(),
        admin: Account::new("owner", AUDIENCE).unwrap(),
    };
    let err = as_persona(&tenant, &app, "guardian").unwrap_err();
    assert!(err.0.contains("PERF-201"), "{err}");
    let _ = std::fs::remove_dir_all(dir);
}
