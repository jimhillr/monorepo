//! The real Worker under `wrangler dev`: the sign-in check, its own D1, the
//! title sources over `fetch`, the hourly refresh and the health paths. What
//! the API answers is checked on `SQLite` (`src/app/tests.rs`).
//!
//! Ignored by plain `cargo test` because it needs worker-build, wrangler and
//! openssl; `mise run ci` runs it.

mod support;

use auth_sdk_token_check::test_identities::{Account, request};
use support::Result;
use support::local::Local;

const AUDIENCE: &str = "https://cued.jimhillr.com/api";

struct Cued(Local);

impl Cued {
    fn token(&self, name: &str, audience: &str) -> Result<String> {
        Ok(self.0.tenant.token(&Account::new(name, audience)?)?)
    }

    fn ask(&self, method: &str, path: &str, token: Option<&str>, body: &str) -> (u16, String) {
        let mut headers = vec![("content-type".into(), "application/json".into())];
        headers.extend(token.map(|token| ("authorization".into(), format!("Bearer {token}"))));
        let url = format!("{}{path}", self.0.url);
        match request(method, &url, &headers, body) {
            Ok(answer) => (answer.status, answer.body),
            Err(error) => (0, format!("{error}\n{}", self.0.log())),
        }
    }
}

#[test]
#[ignore = "needs worker-build, wrangler and openssl; mise run ci runs it"]
#[expect(clippy::disallowed_methods, reason = "writes the stand-in web app")]
fn anyone_signed_in_has_their_own_cued_and_nobody_else_gets_in() -> Result<()> {
    let target = env!("CARGO_TARGET_TMPDIR");
    let web = format!("{target}/web");
    std::fs::create_dir_all(&web)?;
    std::fs::write(format!("{web}/index.html"), "<title>Cued</title>")?;
    let cued = Cued(Local::start(
        format!("{target}/cued").into(),
        web.as_ref(),
        0,
    )?);

    // Any jimhillr account, with no permission and no invitation.
    let ada = cued.token("ada", AUDIENCE)?;
    let bob = cued.token("bob", AUDIENCE)?;
    let list = |token: &str| cued.ask("GET", "/api/watchlist", Some(token), "");
    assert_eq!(list(&ada), (200, "[]".into()));

    // Nothing new is kept before they agree.
    let add = r#"{"id":"show-2913"}"#;
    assert_eq!(cued.ask("POST", "/api/watchlist", Some(&ada), add).0, 409);
    for who in [&ada, &bob] {
        let agreed = cued.ask("POST", "/api/agreement", Some(who), r#"{"version":1}"#);
        assert_eq!(agreed.0, 200, "{agreed:?}\n{}", cued.0.log());
    }
    let added = cued.ask("POST", "/api/watchlist", Some(&ada), add);
    assert_eq!(added.0, 200, "{added:?}\n{}", cued.0.log());
    let (status, hers) = list(&ada);
    assert_eq!(status, 200, "{hers}");
    assert!(hers.contains("Black Sails"), "{hers}");
    assert_eq!(list(&bob), (200, "[]".into()));

    let mark = r#"{"what":"season","show":2913,"season":1,"watched":true}"#;
    assert_eq!(cued.ask("POST", "/api/watched", Some(&ada), mark).0, 200);
    let (_, next) = cued.ask("GET", "/api/up-next", Some(&ada), "");
    assert!(next.contains(r#""season":2"#), "{next}");
    let (_, found) = cued.ask("GET", "/api/search?q=casino%20royale", Some(&ada), "");
    assert!(found.contains("film-2430466"), "{found}");

    let (_, download) = cued.ask("GET", "/api/export", Some(&ada), "");
    assert!(download.contains("Black Sails"), "{download}");

    two_people_pair_once(&cued, &ada, &bob);
    help_and_deletion_stay_shut(&cued, &ada);
    nobody_else_gets_in(&cued, &ada)?;
    health_and_files(&cued);
    a_burst_is_slowed(&cued)?;

    // The hourly refresh runs, with nothing due yet.
    let (status, _) = cued.ask(
        "GET",
        "/cdn-cgi/handler/scheduled?cron=41+*+*+*+*",
        None,
        "",
    );
    assert_eq!(status, 200);
    std::thread::sleep(std::time::Duration::from_secs(1));
    assert!(
        cued.0.log().contains("refresh: Refreshed"),
        "{}",
        cued.0.log()
    );

    // Nothing personal is ever logged.
    let log = cued.0.log();
    assert!(!log.contains(&ada) && !log.contains("auth0|"), "{log}");
    Ok(())
}

/// The link's secret comes from the runtime's own randomness, and D1's key
/// is what refuses a second partner.
fn two_people_pair_once(cued: &Cued, ada: &str, bob: &str) {
    let ask = |who, method, path, body: &str| cued.ask(method, path, Some(who), body);
    let link = || {
        let (status, link) = ask(ada, "POST", "/api/partner/invite", "");
        assert_eq!(status, 200, "{link}\n{}", cued.0.log());
        link
    };
    let first = link();
    let second = link();
    assert_ne!(first, second);
    // The answer has the `secret` that accepting asks for.
    assert_eq!(ask(bob, "POST", "/api/partner", &first).0, 409);
    let (status, body) = ask(bob, "POST", "/api/partner", &second);
    assert_eq!(status, 200, "{body}\n{}", cued.0.log());
    let (_, hers) = ask(bob, "GET", "/api/partner/lists", "");
    assert!(hers.contains("Black Sails"), "{hers}");
    assert_eq!(ask(bob, "DELETE", "/api/partner", "").0, 200);
    assert_eq!(ask(bob, "GET", "/api/partner/lists", "").0, 409);
}

/// Here there is no account service and no owner, so nobody reads the
/// inbox, and a forged word that an account changed does nothing.
fn help_and_deletion_stay_shut(cued: &Cued, ada: &str) {
    let forged = r#"{"sub":"auth0|ada"}"#;
    let path = "/api/account/deletion/changed";
    assert_eq!(cued.ask("POST", path, Some(ada), forged).0, 404);
    assert_eq!(cued.ask("GET", "/api/watchlist", Some(ada), "").0, 200);

    let feedback =
        r#"{"product":"cued","build":"test","page":"/help","topic":"sharing","note":"Nice"}"#;
    let (status, body) = cued.ask("POST", "/api/feedback", None, feedback);
    assert_eq!(status, 202, "{body}\n{}", cued.0.log());
    for path in ["/api/manage/feedback", "/api/manage/support"] {
        assert_eq!(cued.ask("GET", path, None, "").0, 401, "{path}");
        assert_eq!(cued.ask("GET", path, Some(ada), "").0, 403, "{path}");
    }
}

/// One account past its limit is told to wait, and nobody else is.
fn a_burst_is_slowed(cued: &Cued) -> Result<()> {
    let (eve, bob) = (cued.token("eve", AUDIENCE)?, cued.token("bob", AUDIENCE)?);
    let search = |who: &str| {
        let path = "/api/search?q=casino%20royale";
        cued.ask("GET", path, Some(who), "").0
    };
    let burst: Vec<u16> = (0..45).map(|_| search(&eve)).collect();
    assert!(burst.contains(&429), "{burst:?}");
    assert_eq!(burst[0], 200);
    assert_eq!(search(&bob), 200);
    Ok(())
}

fn nobody_else_gets_in(cued: &Cued, ada: &str) -> Result<()> {
    let elsewhere = cued.token("ada", "https://elsewhere.example/api")?;
    let forged = format!("{}x", &ada[..ada.len() - 4]);
    for (who, token) in [
        ("signed out", None),
        ("a token for another app", Some(elsewhere.as_str())),
        ("a changed signature", Some(forged.as_str())),
    ] {
        for path in [
            "/api/watchlist",
            "/api/titles/show-2913",
            "/api/partner",
            "/api/partner/lists",
            "/api/nothing",
        ] {
            let (status, body) = cued.ask("GET", path, token, "");
            assert_eq!(status, 401, "{who} at {path}: {body}");
        }
    }
    let long = "x".repeat(5000);
    assert_eq!(cued.ask("POST", "/api/watched", Some(ada), &long).0, 413);
    Ok(())
}

fn health_and_files(cued: &Cued) {
    for path in ["/livez", "/readyz", "/startupz", "/healthz", "/infoz"] {
        let (status, body) = cued.ask("GET", path, None, "");
        assert_eq!((status, body.contains("ok")), (200, true), "{path}: {body}");
    }
    for page in ["/", "/up-next", "/titles/show-2913"] {
        let (status, body) = cued.ask("GET", page, None, "");
        assert_eq!((status, body.contains("Cued")), (200, true), "{page}");
    }
}
