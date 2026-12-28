//! The status answers, from made-up checks and deploy facts.

use serde_json::Value;

use super::*;

fn checks(all_ok: bool) -> Vec<Check> {
    vec![
        Check {
            name: "config:auth0",
            component: "config",
            ok: true,
        },
        Check {
            name: "d1:read",
            component: "datastore",
            ok: all_ok,
        },
    ]
}

fn deployed() -> Deploy {
    Deploy {
        project: "sparkhill/blue_eel_manage_worker".into(),
        commit: "0123456789abcdef0123456789abcdef01234567".into(),
        time: "2026-12-15T15:00:00Z".into(),
        run: "https://example.com/runs/1".into(),
    }
}

fn get(path: &str) -> Ask {
    ask("GET", path).expect("a status path")
}

#[test]
fn only_the_status_paths_are_status_requests() {
    for path in PATHS {
        assert!(ask("GET", path).is_some(), "{path}");
        assert!(ask("HEAD", path).is_some(), "{path}");
    }
    for path in [
        "/",
        "/api/me",
        "/livezz",
        "/readyz/d1:read",
        "/healthz/d1:read",
        "/infoz/x",
        "/version.json",
    ] {
        assert_eq!(ask("GET", path), None, "{path}");
    }
    let post = ask("POST", "/readyz").expect("a status path");
    assert_eq!(answer(post, &checks(true), &deployed()).status, 405);
}

#[test]
fn livez_answers_live_even_when_a_dependency_fails() {
    let live = answer(get("/livez"), &checks(false), &deployed());
    assert_eq!((live.status, live.body.as_str()), (200, "live\n"));
    assert_eq!(live.cache, "no-store");
}

#[test]
fn readyz_says_live_or_degraded() {
    let ready = answer(get("/readyz"), &checks(false), &deployed());
    assert_eq!((ready.status, ready.body.as_str()), (503, "degraded\n"));
    let good = answer(get("/readyz"), &checks(true), &deployed());
    assert_eq!((good.status, good.body.as_str()), (200, "live\n"));
}

#[test]
fn no_answer_names_a_check_and_the_log_does() {
    let mut bad = checks(false);
    bad[0].ok = false;
    for path in PATHS {
        let body = answer(get(path), &bad, &deployed()).body;
        for check in &bad {
            assert!(!body.contains(check.name), "{path}: {body}");
        }
    }
    assert_eq!(failing(&bad), ["config:auth0", "d1:read"]);
    assert!(failing(&checks(true)).is_empty());
}

#[test]
fn startupz_counts_only_the_config() {
    let started = answer(get("/startupz"), &checks(false), &deployed());
    assert_eq!(started.status, 200);
    let mut bad = checks(true);
    bad[0].ok = false;
    assert_eq!(answer(get("/startupz"), &bad, &deployed()).status, 503);
}

#[test]
fn healthz_is_the_same_word_as_json() {
    for (ok, status, word) in [(true, 200, "live"), (false, 503, "degraded")] {
        let health = answer(get("/healthz"), &checks(ok), &deployed());
        assert_eq!(health.status, status);
        let body: Value = serde_json::from_str(&health.body).expect("json");
        assert_eq!(body["status"], word);
        assert_eq!(body["serviceId"], SERVICE_ID);
        assert!(body.get("checks").is_none() && body.get("version").is_none());
    }
}

#[test]
fn infoz_names_the_deployed_commit_and_may_be_cached() {
    let info = answer(get("/infoz"), &checks(false), &deployed());
    assert_eq!(info.status, 200);
    assert_eq!(info.cache, "public, max-age=300");
    let body: Value = serde_json::from_str(&info.body).expect("json");
    assert_eq!(body["commit"], deployed().commit);
    assert_eq!(body["plane"], "product");
    let local = answer(get("/infoz"), &checks(true), &Deploy::default());
    assert_eq!(local.status, 404);
}
