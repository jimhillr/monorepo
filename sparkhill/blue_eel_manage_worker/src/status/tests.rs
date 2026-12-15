//! The status answers, from made-up checks and deploy facts.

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

fn get(path: &str, query: &str) -> Ask {
    ask("GET", path, query).expect("a status path")
}

const NOW: &str = "2026-12-15T15:30:00Z";

#[test]
fn only_the_status_paths_are_status_requests() {
    for path in PATHS {
        assert!(ask("GET", path, "").is_some(), "{path}");
        assert!(ask("HEAD", path, "").is_some(), "{path}");
    }
    assert_eq!(get("/readyz/d1:read", "").only.as_deref(), Some("d1:read"));
    for path in [
        "/",
        "/api/me",
        "/livezz",
        "/healthz/d1:read",
        "/infoz/x",
        "/readyz/a/b",
        "/version.json",
    ] {
        assert_eq!(ask("GET", path, ""), None, "{path}");
    }
    let post = ask("POST", "/readyz", "").expect("a status path");
    assert_eq!(answer(&post, &checks(true), &deployed(), NOW).status, 405);
}

#[test]
fn livez_answers_ok_even_when_a_dependency_fails() {
    let live = answer(&get("/livez", ""), &checks(false), &deployed(), NOW);
    assert_eq!((live.status, live.body.as_str()), (200, "ok\n"));
    assert_eq!(live.cache, "no-store");
}

#[test]
fn readyz_fails_and_names_the_failing_check() {
    let ready = answer(&get("/readyz", ""), &checks(false), &deployed(), NOW);
    assert_eq!(ready.status, 503);
    assert!(ready.body.contains("[-]d1:read failed"));
    assert!(ready.body.contains("[+]config:auth0 ok"));
    let good = answer(&get("/readyz", ""), &checks(true), &deployed(), NOW);
    assert_eq!((good.status, good.body.as_str()), (200, "ok\n"));
    let verbose = answer(&get("/readyz", "verbose"), &checks(true), &deployed(), NOW);
    assert!(verbose.body.contains("[+]d1:read ok"));
}

#[test]
fn one_check_can_be_asked_for_by_name() {
    let one = |path: &str, ok: bool| answer(&get(path, ""), &checks(ok), &deployed(), NOW).status;
    assert_eq!(one("/readyz/d1:read", true), 200);
    assert_eq!(one("/readyz/d1:read", false), 503);
    assert_eq!(one("/readyz/nothing", true), 404);
    assert_eq!(one("/livez/ping", false), 200);
}

#[test]
fn startupz_counts_only_the_config() {
    let started = answer(&get("/startupz", ""), &checks(false), &deployed(), NOW);
    assert_eq!(started.status, 200);
    let mut bad = checks(true);
    bad[0].ok = false;
    let failed = answer(&get("/startupz", ""), &bad, &deployed(), NOW);
    assert_eq!(failed.status, 503);
}

#[test]
fn healthz_is_the_health_check_format_without_versions() {
    let health = answer(&get("/healthz", ""), &checks(false), &deployed(), NOW);
    assert_eq!(health.status, 503);
    assert_eq!(health.content_type, "application/health+json");
    let body: Value = serde_json::from_str(&health.body).expect("json");
    assert_eq!(body["status"], "fail");
    assert_eq!(body["serviceId"], SERVICE_ID);
    assert_eq!(body["checks"]["d1:read"][0]["status"], "fail");
    assert_eq!(body["checks"]["config:auth0"][0]["componentType"], "config");
    assert!(body.get("version").is_none() && !health.body.contains("0123456789abcdef"));
    let fine = answer(&get("/healthz", ""), &checks(true), &deployed(), NOW);
    assert_eq!(fine.status, 200);
}

#[test]
fn infoz_names_the_deployed_commit_and_may_be_cached() {
    let info = answer(&get("/infoz", ""), &checks(false), &deployed(), NOW);
    assert_eq!(info.status, 200);
    assert_eq!(info.cache, "public, max-age=300");
    let body: Value = serde_json::from_str(&info.body).expect("json");
    assert_eq!(body["commit"], deployed().commit);
    assert_eq!(body["plane"], "product");
    let local = answer(&get("/infoz", ""), &checks(true), &Deploy::default(), NOW);
    assert_eq!(local.status, 404);
}
