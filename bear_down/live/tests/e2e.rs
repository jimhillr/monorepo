//! Signing in as Bear Down's admin, and a page's first scores without a site
//! pass, against the real Worker: it runs under
//! `wrangler dev` with a local D1 that has `migrations/` applied, and a
//! stand-in Auth0 tenant signs real RS256 tokens for its API, which the
//! Worker checks as it checks Auth0's. Nothing leaves this machine but the
//! Worker's own daily look, which asks this Worker for the site's guides.
//!
//! Ignored by plain `cargo test` because it needs worker-build, wrangler
//! and openssl; `mise run ci` runs it with `-- --ignored`.
#![allow(clippy::unwrap_used)]

#[expect(
    clippy::disallowed_methods,
    clippy::disallowed_types,
    reason = "builds the Worker and runs wrangler dev in the test's temporary folder"
)]
mod support;

use std::time::{Duration, Instant};

use auth_sdk_token_check::test_identities::{Account, Response, TestTenant, request};
use serde_json::{Value, json};
use support::{Folder, Result, Worker};

/// The API admins' tokens are for, as in wrangler.toml.
const AUDIENCE: &str = "https://api.bear-down.jimhillr.com/admin";
/// The account whose verified email is the owner's.
const OWNER: &str = "boss";

/// The Worker and the tenant it trusts.
struct Lab {
    worker: Worker,
    tenant: TestTenant,
    _folder: Folder,
}

impl Lab {
    /// With no admin yet, and the requests for access in `rows`.
    fn start(rows: &str) -> Result<Self> {
        let folder = Folder::new("bear-down-sign-in")?;
        let tenant = TestTenant::start(&folder.join("tenant")?, 0)?;
        let owner = Account::new(OWNER, AUDIENCE)?.email();
        let worker = Worker::start(&folder.join("worker")?, tenant.issuer(), &owner, rows)?;
        Ok(Self {
            worker,
            tenant,
            _folder: folder,
        })
    }

    fn token(&self, name: &str) -> Result<String> {
        Ok(self.tenant.token(&Account::new(name, AUDIENCE)?)?)
    }

    /// The owner on a new account: another user ID, the same email.
    fn owners_new_account(&self) -> Result<String> {
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?;
        let owner = Account::new(OWNER, AUDIENCE)?;
        let mut claims = owner.claims(self.tenant.issuer(), now.as_secs());
        claims["sub"] = "test|boss-again".into();
        Ok(self.tenant.key().sign(&claims)?)
    }

    fn call(&self, token: &str, method: &str, path: &str, body: &str) -> Result<Response> {
        let headers = [("Authorization".to_owned(), format!("Bearer {token}"))];
        let url = format!("{}{path}", self.worker.url);
        Ok(request(method, &url, &headers, body)?)
    }

    /// The answer to a call that must be let.
    fn json(&self, token: &str, method: &str, path: &str) -> Result<Value> {
        let reply = self.call(token, method, path, "")?;
        assert_eq!(
            reply.status,
            200,
            "{path}: {}\n{}",
            reply.body,
            self.worker.log()
        );
        Ok(serde_json::from_str(&reply.body)?)
    }

    fn appoints(&self, token: &str) -> Result<bool> {
        Ok(self.json(token, "GET", "/api/me")?["appoint"] == true)
    }
}

/// The admin's own routes, which refuse everyone else.
const ADMINS: [&str; 4] = ["/api/access", "/api/flags", "/api/traffic", "/api/problems"];

#[test]
#[ignore = "needs worker-build, wrangler and openssl; mise run ci runs it"]
fn only_the_owner_gets_in() -> Result<()> {
    let lab = Lab::start("")?;
    let (stranger, owner) = (lab.token("stranger")?, lab.token(OWNER)?);

    // Before there is an admin, signing in lets nobody else in.
    assert!(!lab.appoints(&stranger)?);
    for path in ADMINS {
        assert_eq!(lab.call(&stranger, "GET", path, "")?.status, 403, "{path}");
    }
    // Nor does a token for another API, or none we signed.
    let other = Account::new(OWNER, "https://jimhillr-blue-eel-manage.pages.dev/api")?;
    let other = lab.tenant.token(&other)?;
    for token in [other.as_str(), "x.y.z"] {
        assert_eq!(lab.call(token, "GET", "/api/me", "")?.status, 401);
    }
    // The owner's email alone doesn't do it: Auth0 has to call it verified,
    // and then puts it in the token.
    let unverified = Account::new(OWNER, AUDIENCE)?.without_email();
    assert!(!lab.appoints(&lab.tenant.token(&unverified)?)?);

    // The owner is the first admin just by signing in; nobody after them is.
    assert!(lab.appoints(&owner)?);
    for path in ADMINS {
        assert_eq!(lab.call(&owner, "GET", path, "")?.status, 200, "{path}");
    }
    assert!(!lab.appoints(&stranger)?);
    assert_eq!(lab.call(&stranger, "GET", "/api/access", "")?.status, 403);

    // With an admin there, the owner's new account is a stranger too, until
    // they press Become an admin. Nobody else can press it.
    let again = lab.owners_new_account()?;
    assert!(!lab.appoints(&again)?);
    let button = "/api/access/owner";
    let shown = |token: &str| -> Result<bool> {
        Ok(lab.json(token, "GET", button)?["may_become_admin"] == true)
    };
    assert!(!shown(&stranger)?);
    assert_eq!(lab.call(&stranger, "POST", button, "")?.status, 403);
    assert!(shown(&again)?);
    lab.json(&again, "POST", button)?;
    assert!(lab.appoints(&again)?);
    assert!(!lab.appoints(&stranger)?);
    Ok(())
}

#[test]
#[ignore = "needs worker-build, wrangler and openssl; mise run ci runs it"]
fn a_request_nobody_answers_is_deleted_after_30_days() -> Result<()> {
    let row = |sub: &str, days: u32| {
        format!(
            "INSERT INTO bear_down_access_requests (sub, name, email, requested_at) \
             VALUES ('test|{sub}', '{sub}', '{sub}@test.invalid', unixepoch() - {days} * 86400);"
        )
    };
    let lab = Lab::start(&(row("old", 31) + &row("new", 29)))?;
    // Any look at the Worker's version wakes the Recorder, whose first look
    // of the day sweeps.
    let owner = lab.token(OWNER)?;
    let deadline = Instant::now() + Duration::from_secs(60);
    let said = loop {
        request("GET", &format!("{}/version.json", lab.worker.url), &[], "")?;
        let said = lab.json(&owner, "GET", "/api/problems")?;
        if said["feedback_swept_on"] != json!(null) {
            break said;
        }
        assert!(Instant::now() < deadline, "no sweep\n{}", lab.worker.log());
        std::thread::sleep(Duration::from_secs(2));
    };
    // The owner's email is set here, and only its absence is ever said.
    let problems = said["problems"].to_string();
    assert!(!problems.contains("owner-not-set"), "{problems}");
    assert!(!said.to_string().contains(OWNER));
    // Everyone else hears live or degraded, and nothing about why.
    let info = request("GET", &format!("{}/infoz", lab.worker.url), &[], "")?;
    let info: Value = serde_json::from_str(&info.body)?;
    let keys: Vec<&String> = info.as_object().unwrap().keys().collect();
    assert_eq!(keys, ["format", "odds_inputs", "project", "status"]);
    let well = said["problems"] == json!([]);
    assert_eq!(info["status"], if well { "live" } else { "degraded" });
    // Read from the database, because the admin's page deletes old requests
    // itself.
    let left = lab
        .worker
        .sql("SELECT sub FROM bear_down_access_requests")?;
    assert!(left.contains("test|new"), "{left}");
    assert!(!left.contains("test|old"), "{left}");
    Ok(())
}

/// Cost decision 0007: our page's first look needs no pass, an address gets
/// only a few of those, and nothing else answers without one.
#[test]
#[ignore = "needs worker-build, wrangler and openssl; mise run ci runs it"]
fn an_address_gets_a_few_first_scores_without_a_pass() -> Result<()> {
    let lab = Lab::start("")?;
    let site = lab.worker.url.as_str();
    let first = |origin: &str, sent_by: &str, body: &str| -> Result<Response> {
        let headers = [
            ("Origin".to_owned(), origin.to_owned()),
            ("Sec-Fetch-Site".to_owned(), sent_by.to_owned()),
        ];
        Ok(request(
            "POST",
            &format!("{site}/v1/live/first"),
            &headers,
            body,
        )?)
    };
    let nothing = r#"{"passes":[],"unchecked":true}"#;
    let stale = r#"{"passes":["v1.eyJvbGQiOnRydWV9.b2xk"],"unchecked":true}"#;

    // Not our page, or a page from before it could ask for this.
    for (origin, sent_by, body) in [
        ("https://example.com", "same-site", nothing),
        (site, "cross-site", nothing),
        (site, "same-site", "{}"),
        (
            site,
            "same-site",
            r#"{"passes":["v1.eyJvbGQiOnRydWV9.b2xk"]}"#,
        ),
    ] {
        let reply = first(origin, sent_by, body)?;
        assert_eq!(reply.status, 403, "{origin} {sent_by} {body}");
    }

    for asked in 1..=12 {
        // A pass from another network is no worse than none.
        let body = if asked % 2 == 0 { stale } else { nothing };
        let reply = first(site, "same-site", body)?;
        assert_eq!(
            reply.status,
            200,
            "{asked}: {}\n{}",
            reply.body,
            lab.worker.log()
        );
        let said: Value = serde_json::from_str(&reply.body)?;
        assert_eq!(said["scores"]["format"], "bear-down-live/1");
        assert_eq!(said.get("pass"), None, "no pass without the check");
    }
    let past = first(site, "same-site", nothing)?;
    assert_eq!(past.status, 403);
    assert!(past.body.contains("site_only"), "{}", past.body);
    // Every other read still needs a pass.
    let read = format!("{site}/v1/live/scoreboard.json");
    assert_eq!(request("GET", &read, &[], "")?.status, 403);
    Ok(())
}
