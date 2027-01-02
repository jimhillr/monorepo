use forge_oidc::{Job, Jwt};
use serde_json::{Value, json};

use crate::bundle::{AUDIENCE, MAX_BYTES, Refused, hex, pin, read};

const COMMIT: &str = "0123456789abcdef0123456789abcdef01234567";

fn sha() -> String {
    "0f".repeat(32)
}

fn at(path: &str) -> Result<crate::bundle::Bundle, Refused> {
    read(path, Some(&sha()), Some("10"))
}

#[test]
fn a_bundle_is_kept_by_project_and_commit() {
    let bundle = at(&format!("/bundles/{COMMIT}/operate/events")).unwrap();
    assert_eq!(bundle.key(), format!("operate/events/{COMMIT}.tar.gz"));
    assert_eq!(hex(&bundle.sha256), sha());
}

#[test]
fn a_path_that_names_no_commit_or_project_is_refused() {
    for path in [
        "/bundles/".to_owned(),
        "/bundles/main/operate/events".into(),
        format!("/bundles/{COMMIT}"),
        format!("/bundles/{COMMIT}/"),
        format!("/bundles/{COMMIT}/../secrets"),
        format!("/bundles/{COMMIT}//operate"),
        format!("/bundles/{COMMIT}/operate/"),
        format!("/bundles/{COMMIT}/operate%2Fevents"),
    ] {
        assert!(
            matches!(at(&path), Err(Refused::Unreadable(_))),
            "{path} was taken"
        );
    }
}

#[test]
fn the_hash_and_the_length_must_be_real() {
    let path = format!("/bundles/{COMMIT}/pane");
    let good = sha();
    for bad in [None, Some(""), Some("abc"), Some(&*good.to_uppercase())] {
        assert!(read(&path, bad, Some("10")).is_err(), "{bad:?}");
    }
    let not_ascii = "é".repeat(32);
    assert!(read(&path, Some(&not_ascii), Some("10")).is_err());
    for bad in [None, Some("0"), Some("-1"), Some("lots")] {
        assert!(read(&path, Some(&good), bad).is_err(), "{bad:?}");
    }
    let most = MAX_BYTES.to_string();
    assert!(read(&path, Some(&good), Some(&most)).is_ok());
    let more = (MAX_BYTES + 1).to_string();
    assert_eq!(
        read(&path, Some(&good), Some(&more)),
        Err(Refused::TooLarge)
    );
}

/// What GitHub says about Push Main's job for a landing.
fn claims() -> Value {
    json!({
        "iss": "https://token.actions.githubusercontent.com", "aud": AUDIENCE,
        "iat": 1000, "exp": 1300, "repository": "jimhillr/monorepo",
        "ref": "refs/heads/main", "event_name": "push", "sha": COMMIT,
        "job_workflow_ref": "jimhillr/monorepo/.github/workflows/push-main.yml@refs/heads/main",
    })
}

fn job(claims: Value) -> Result<Job, String> {
    let jwt = Jwt {
        key_id: "k".into(),
        claims,
        signed: String::new(),
        signature: Vec::new(),
    };
    forge_oidc::check(&jwt, &pin(), AUDIENCE, 1100)
}

#[test]
fn only_push_main_on_main_may_hand_one_over() {
    assert!(job(claims()).is_ok());
    let file = "jimhillr/monorepo/.github/workflows";
    for (claim, value) in [
        ("repository", "someone/monorepo".to_owned()),
        ("ref", "refs/heads/claude/x".into()),
        ("event_name", "pull_request".into()),
        ("event_name", "workflow_dispatch".into()),
        ("aud", "jimhillr-pane".into()),
        // The job that builds the bundle is one of mise-projects.yml's.
        (
            "job_workflow_ref",
            format!("{file}/mise-projects.yml@refs/heads/main"),
        ),
        (
            "job_workflow_ref",
            format!("{file}/push-main.yml@refs/heads/claude/x"),
        ),
    ] {
        let mut changed = claims();
        changed[claim] = json!(value);
        assert!(job(changed).is_err(), "{claim} {value}");
    }
}

#[test]
fn a_job_hands_over_only_its_own_commits_bundle() {
    let bundle = at(&format!("/bundles/{COMMIT}/pane")).unwrap();
    assert_eq!(bundle.is_from(&job(claims()).unwrap()), Ok(()));
    let mut other = claims();
    other["sha"] = json!("f".repeat(40));
    assert_eq!(
        bundle.is_from(&job(other).unwrap()),
        Err(Refused::OtherCommit)
    );
}
