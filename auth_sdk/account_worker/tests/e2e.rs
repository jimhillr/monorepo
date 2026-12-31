//! The persona flow of decision 0008 against the real Workers: sign up,
//! delete, sign in and undo, delete again and erase now. The account
//! service and a stand-in product run under `wrangler dev`, joined by
//! service bindings, each with its own local D1; a test tenant signs the
//! tokens and a stand-in takes the Management API calls.
//!
//! Ignored by plain `cargo test` because it needs worker-build, wrangler
//! and openssl; `mise run ci` runs it with `-- --ignored`.
#![allow(clippy::unwrap_used)]

mod support;

use std::path::Path;

use auth_sdk_token_check::test_identities::{Account, Response, TestTenant, request};
use serde_json::{Value, json};
use support::Result;
use support::management::{CLIENT_SECRET, Management};
use support::workers::Worker;

const AUDIENCE: &str = "https://stand-in.example/api";
const CLIENT: &str = "stand-in-client";
const DELETION: &str = "/api/account/deletion";

/// The deployed configuration, pointed at this machine.
#[expect(
    clippy::disallowed_methods,
    reason = "reads the deployed configuration"
)]
fn account_config(tenant: &TestTenant, management: &Management) -> String {
    let products = json!([{
        "name": "stand_in", "binding": "STAND_IN", "audience": AUDIENCE, "clients": [CLIENT],
    }]);
    let deployed = std::fs::read_to_string("wrangler.toml").unwrap();
    let mut config = String::new();
    let mut in_build = false;
    for line in deployed.lines() {
        if line.starts_with('[') {
            in_build = line == "[build]";
        }
        let line = match line.split_once(" = ").map(|(key, _)| key) {
            _ if in_build => continue,
            Some("AUTH0_ISSUER") => format!("AUTH0_ISSUER = \"{}\"", tenant.issuer()),
            Some("AUTH0_ACCOUNT_DOMAIN") => format!(
                "AUTH0_ACCOUNT_DOMAIN = \"{}\"\nAUTH0_ACCOUNT_CLIENT_ID = \"id\"\n\
                 AUTH0_ACCOUNT_CLIENT_SECRET = \"{CLIENT_SECRET}\"",
                management.url
            ),
            Some("PRODUCTS") => format!("PRODUCTS = '{products}'"),
            _ => line.to_owned(),
        };
        config.push_str(&line);
        config.push('\n');
    }
    config + "[[services]]\nbinding = \"STAND_IN\"\nservice = \"stand-in\"\n"
}

fn stand_in_config(tenant: &TestTenant) -> String {
    format!(
        r#"
name = "stand-in"
main = "build/worker/shim.mjs"
compatibility_date = "2026-11-01"
[vars]
AUTH0_ISSUER = "{}"
AUTH0_AUDIENCE = "{AUDIENCE}"
[[d1_databases]]
binding = "DB"
database_name = "stand-in"
database_id = "00000000-0000-0000-0000-000000000000"
[[services]]
binding = "ACCOUNT"
service = "jhr-sv-p1-aa57ecnj"
"#,
        tenant.issuer()
    )
}

/// One signed-in person using the stand-in product.
struct Person<'a> {
    tenant: &'a TestTenant,
    product: &'a Worker,
    account: Account,
}

impl Person<'_> {
    fn send(&self, method: &str, path: &str, body: &str) -> Response {
        let token = self.tenant.token(&self.account).unwrap();
        let headers = [("Authorization".to_owned(), format!("Bearer {token}"))];
        let url = format!("{}{path}", self.product.url);
        request(method, &url, &headers, body).unwrap()
    }

    /// The ID token of a sign-in `ago` seconds ago.
    fn id_token(&self, ago: u64) -> String {
        let mut claims = self.account.claims(self.tenant.issuer(), now());
        claims["aud"] = CLIENT.into();
        claims["auth_time"] = (now() - ago).into();
        self.tenant.key().sign(&claims).unwrap()
    }

    fn ask(&self, action: &str, signed_in: u64) -> (u16, Value) {
        let body = json!({"action": action, "id_token": self.id_token(signed_in)});
        let answer = self.send("POST", DELETION, &body.to_string());
        let said = serde_json::from_str(&answer.body);
        let said = said.unwrap_or_else(|_| panic!("{}: {}", answer.status, answer.body));
        (answer.status, said)
    }
}

fn now() -> u64 {
    let since = std::time::UNIX_EPOCH.elapsed();
    since.unwrap().as_secs()
}

#[test]
#[ignore = "needs worker-build, wrangler and openssl"]
#[expect(
    clippy::disallowed_methods,
    reason = "keeps both Workers in a temporary folder and removes it"
)]
fn auth_009_a_person_deletes_undoes_and_erases() -> Result<()> {
    let dir = std::env::temp_dir().join(format!("account-e2e-{}", std::process::id()));
    std::fs::create_dir_all(&dir)?;
    let tenant = TestTenant::start(&dir, 0)?;
    let management = Management::start()?;
    let registry = dir.join("registry");
    let account = Worker::start(
        dir.join("account"),
        &registry,
        &[],
        &account_config(&tenant, &management),
        Path::new("migrations"),
    )?;
    let product = Worker::start(
        dir.join("stand-in"),
        &registry,
        &["stand-in"],
        &stand_in_config(&tenant),
        Path::new("tests/stand_in/migrations"),
    )?;
    let flow = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        persona_flow(&tenant, &management, &account, &product);
    }));
    if let Err(failure) = flow {
        eprintln!("account:\n{}\nstand-in:\n{}", account.log(), product.log());
        std::panic::resume_unwind(failure);
    }
    drop((account, product));
    std::fs::remove_dir_all(&dir)?;
    Ok(())
}

/// A product looks up Cleo, who confirmed her email.
fn lookups(cleo: &Person, bob: &Person, account: &Worker) {
    let ask = |path: &str, body: &str| {
        let answer = cleo.send("POST", path, body);
        (answer.status, answer.body)
    };
    let found = |body: &str| (200, body.to_owned());
    assert_eq!(ask("/email", "test|cleo"), found("cleo@test.invalid"));
    assert_eq!(ask("/account", " Cleo@test.invalid"), found("test|cleo"));
    assert_eq!(ask("/account", "nobody@test.invalid"), found("nothing"));

    // Bob is found until he deletes his account.
    assert_eq!(ask("/email", "test|bob"), found("bob@test.invalid"));
    assert_eq!(bob.ask("delete", 60).0, 200);
    assert_eq!(ask("/email", "test|bob"), found("nothing"));
    assert_eq!(bob.ask("keep", 60).0, 200);

    // Not over the service binding: no answer, even for a real product.
    let url = format!("{}/v1/stand_in/email", account.url);
    let body = r#"{"sub":"test|cleo","why":"check"}"#;
    assert_eq!(request("POST", &url, &[], body).unwrap().status, 404);

    // The log counts, and never says who.
    let log = account.log();
    assert!(
        log.contains("account lookup: stand_in notice: 3 today"),
        "{log}"
    );
    assert!(
        !log.contains("cleo") && !log.contains("test.invalid"),
        "{log}"
    );
}

fn persona_flow(tenant: &TestTenant, management: &Management, account: &Worker, product: &Worker) {
    let person = |name: &str| Person {
        tenant,
        product,
        account: Account::new(name, AUDIENCE).unwrap(),
    };
    let (ada, bob) = (person("ada"), person("bob"));

    // Sign up, and keep something.
    assert_eq!(ada.send("POST", "/notes", "hers").status, 200);
    assert_eq!(bob.send("POST", "/notes", "his").status, 200);
    let read = ada.send("GET", DELETION, "");
    assert_eq!(
        (read.status, read.body.as_str()),
        (200, r#"{"state":"open"}"#)
    );

    // A sign-in from over an hour ago has to be made again.
    let (status, said) = ada.ask("delete", 2 * 3600);
    assert_eq!((status, &said["sign_in_again"]), (401, &json!(true)));
    // Somebody else's sign-in is no use.
    let body = json!({"action": "delete", "id_token": bob.id_token(0)});
    assert_eq!(ada.send("POST", DELETION, &body.to_string()).status, 401);
    assert_eq!(ada.send("GET", "/notes", "").status, 200);

    // Delete: hidden and refused at once, and nobody else is touched.
    let (status, said) = ada.ask("delete", 60);
    assert_eq!((status, &said["state"]), (200, &json!("deleted")), "{said}");
    assert_eq!(ada.send("GET", "/notes", "").status, 403);
    assert_eq!(bob.send("GET", "/notes", "").body, "his");
    assert_eq!(management.calls(), Vec::<String>::new());

    // Sign in and undo: any sign-in will do.
    assert_eq!(ada.ask("keep", 9 * 3600).1["state"], "open");
    assert_eq!(ada.send("GET", "/notes", "").body, "hers,his");

    // Delete again, and erase now: blocked at once, too late to undo.
    assert_eq!(ada.ask("delete", 60).0, 200);
    assert_eq!(ada.ask("erase_now", 60).1["state"], "erasing");
    assert_eq!(management.calls(), ["PATCH /api/v2/users/test%7Cada"]);
    assert_eq!(ada.ask("keep", 60).0, 409);

    // A forged "it changed" from the internet does nothing.
    let forged = r#"{"sub":"test|bob"}"#;
    assert_ne!(
        bob.send("POST", &format!("{DELETION}/changed"), forged)
            .status,
        200
    );
    assert_eq!(bob.send("GET", "/notes", "").body, "his");

    // Two hours on, the cron erases her rows and then her sign-in.
    account
        .sql("UPDATE accounts SET blocked_at = blocked_at - 7200000, next_at = 0")
        .unwrap();
    let cron = format!("{}/__scheduled?cron=17+*+*+*+*", account.url);
    assert_eq!(request("GET", &cron, &[], "").unwrap().status, 200);
    let calls = management.calls();
    assert_eq!(calls[1..], ["DELETE /api/v2/users/test%7Cada"]);
    assert_eq!(ada.send("GET", "/notes", "").body, "his");

    lookups(&person("cleo"), &bob, account);

    // Pane hears of an account that waits more than a day, and on what,
    // but never whose it is.
    let stuck = || {
        let url = format!("{}/v1/stuck", account.url);
        request("GET", &url, &[], "").unwrap().body
    };
    assert_eq!(stuck(), r#"{"accounts":0,"or_more":false,"waiting_on":[]}"#);
    assert_eq!(bob.ask("erase_now", 60).0, 200);
    account
        .sql("UPDATE accounts SET rev = rev - 86400000, blocked_at = NULL, next_at = 0 WHERE phase = 'blocked'")
        .unwrap();
    assert_eq!(
        stuck(),
        r#"{"accounts":1,"or_more":false,"waiting_on":[{"name":"auth0","accounts":1},{"name":"stand_in","accounts":1}]}"#
    );
}
