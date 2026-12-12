//! GitHub webhooks to the gate (Jim, 2026-12-08: "an approved, green PR
//! lands within 60 seconds"). An approval or a finished `CI result` makes
//! the coordinator read GitHub at once instead of on its next odd minute;
//! the minute cron stays the backstop. Pure: [`crate::coord_glue`] reads
//! the request and runs the read.

use hmac::{Hmac, KeyInit, Mac};
use serde_json::Value;
use sha2::Sha256;

type HmacSha256 = Hmac<Sha256>;

/// The check every gated pull request needs green (pull-request-ci.yml).
pub const CI_RESULT: &str = "CI result";

/// Whether `header` (`X-Hub-Signature-256`) signs `body` with `secret`,
/// compared in constant time. An empty secret fails closed.
#[must_use]
pub fn verified(secret: &str, body: &[u8], header: Option<&str>) -> bool {
    if secret.is_empty() {
        return false;
    }
    let Some(hex) = header.and_then(|h| h.trim().strip_prefix("sha256=")) else {
        return false;
    };
    let Some(given) = unhex(hex) else {
        return false;
    };
    let Ok(mut mac) = HmacSha256::new_from_slice(secret.as_bytes()) else {
        return false;
    };
    mac.update(body);
    mac.verify_slice(&given).is_ok()
}

fn unhex(s: &str) -> Option<Vec<u8>> {
    if !s.len().is_multiple_of(2) {
        return None;
    }
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(s.get(i..i + 2)?, 16).ok())
        .collect()
}

/// Whether a webhook (`X-GitHub-Event` and its payload) can make a change
/// ready to land, so GitHub is worth reading now: an approving review, a
/// green `CI result`, a draft marked ready or a `merge-next` label. Every
/// other event waits for the cron.
#[must_use]
pub fn worth_a_read(event: &str, payload: &Value) -> bool {
    let s = |p: &str| payload.pointer(p).and_then(Value::as_str).unwrap_or("");
    match event {
        "pull_request_review" => {
            s("/action") == "submitted" && s("/review/state").eq_ignore_ascii_case("approved")
        }
        "check_run" => {
            s("/action") == "completed"
                && s("/check_run/name") == CI_RESULT
                && s("/check_run/conclusion") == "success"
        }
        "pull_request" => match s("/action") {
            "ready_for_review" => true,
            "labeled" => s("/label/name") == "merge-next",
            _ => false,
        },
        _ => false,
    }
}

/// Whether a webhook is some other check run passing (any name but
/// [`CI_RESULT`], ended `success`, `neutral` or `skipped`). The gate needs
/// every check's latest run green, so a re-run of one check (`plan
/// (auth0)`) or `Human review label`, which runs again on every review,
/// can be the last to pass. Such a run is worth a read only when its head
/// is one the coordinator holds as approved but not yet green
/// ([`crate::coord::State::wanted`]); the caller asks it, which costs no
/// GitHub calls (2026-12-12: #1470 waited 2 minutes for the cron).
#[must_use]
pub fn other_check_passed(event: &str, payload: &Value) -> bool {
    let s = |p: &str| payload.pointer(p).and_then(Value::as_str).unwrap_or("");
    event == "check_run"
        && s("/action") == "completed"
        && s("/check_run/name") != CI_RESULT
        && matches!(
            s("/check_run/conclusion"),
            "success" | "neutral" | "skipped"
        )
}

/// The head SHA of the pull request a webhook is about, so the read it
/// starts looks at that pull request first (2026-12-09: with many recently
/// updated pull requests the rotation left an approved one out, and it
/// waited for a later run).
#[must_use]
pub fn head_of(event: &str, payload: &Value) -> Option<String> {
    let pointer = match event {
        "pull_request_review" | "pull_request" => "/pull_request/head/sha",
        "check_run" => "/check_run/head_sha",
        _ => return None,
    };
    payload
        .pointer(pointer)
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_webhook_names_its_pull_requests_head() {
        let review = json!({"pull_request": {"head": {"sha": "h1"}}});
        assert_eq!(
            head_of("pull_request_review", &review).as_deref(),
            Some("h1")
        );
        assert_eq!(head_of("pull_request", &review).as_deref(), Some("h1"));
        let check = json!({"check_run": {"head_sha": "h2"}});
        assert_eq!(head_of("check_run", &check).as_deref(), Some("h2"));
        assert_eq!(head_of("push", &review), None);
        assert_eq!(head_of("check_run", &json!({})), None);
    }

    fn sign(secret: &str, body: &[u8]) -> String {
        let mut mac = HmacSha256::new_from_slice(secret.as_bytes()).unwrap();
        mac.update(body);
        let d = mac.finalize().into_bytes();
        let hex = d.iter().fold(String::new(), |mut s, b| {
            use std::fmt::Write;
            let _ = write!(s, "{b:02x}");
            s
        });
        format!("sha256={hex}")
    }

    #[test]
    fn only_a_matching_signature_is_verified() {
        let body = br#"{"action":"submitted"}"#;
        let good = sign("s3cret", body);
        assert!(verified("s3cret", body, Some(&good)));
        assert!(!verified("other", body, Some(&good)));
        assert!(!verified("s3cret", b"{}", Some(&good)));
        assert!(!verified("", body, Some(&good)));
        assert!(!verified("s3cret", body, None));
        assert!(!verified("s3cret", body, Some("sha1=abc")));
        assert!(!verified("s3cret", body, Some("sha256=zz")));
    }

    #[test]
    fn approvals_green_ci_and_ready_prs_are_worth_a_read() {
        let review = |state: &str| json!({"action": "submitted", "review": {"state": state}});
        assert!(worth_a_read("pull_request_review", &review("approved")));
        assert!(!worth_a_read("pull_request_review", &review("commented")));
        let run = |name: &str, c: &str| json!({"action": "completed", "check_run": {"name": name, "conclusion": c}});
        assert!(worth_a_read("check_run", &run(CI_RESULT, "success")));
        assert!(!worth_a_read("check_run", &run(CI_RESULT, "failure")));
        assert!(!worth_a_read("check_run", &run("Secret scan", "success")));
        assert!(worth_a_read(
            "pull_request",
            &json!({"action": "ready_for_review"})
        ));
        assert!(worth_a_read(
            "pull_request",
            &json!({"action": "labeled", "label": {"name": "merge-next"}})
        ));
        assert!(!worth_a_read(
            "pull_request",
            &json!({"action": "labeled", "label": {"name": "cost"}})
        ));
        assert!(!worth_a_read("push", &json!({})));
    }

    #[test]
    fn other_passing_checks_are_asked_about() {
        let run = |name: &str, c: &str| json!({"action": "completed", "check_run": {"name": name, "conclusion": c, "head_sha": "h1"}});
        assert!(other_check_passed(
            "check_run",
            &run("plan (auth0)", "success")
        ));
        assert!(other_check_passed(
            "check_run",
            &run("Human review label", "success")
        ));
        assert!(other_check_passed("check_run", &run("CodeQL", "neutral")));
        assert!(other_check_passed(
            "check_run",
            &run("Analyze (rust)", "skipped")
        ));
        assert!(!other_check_passed(
            "check_run",
            &run("plan (auth0)", "failure")
        ));
        assert!(!other_check_passed(
            "check_run",
            &run("Human review label", "cancelled")
        ));
        assert!(!other_check_passed("check_run", &run(CI_RESULT, "success")));
        let created =
            json!({"action": "created", "check_run": {"name": "x", "conclusion": "success"}});
        assert!(!other_check_passed("check_run", &created));
        assert!(!other_check_passed("check_suite", &run("x", "success")));
    }
}
