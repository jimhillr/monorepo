//! Deletes a closed pull request's GitHub Actions caches from the
//! `forge/merger` Cloudflare Worker webhook (forge decision 0009, private
//! GitHub Phase 1).
//!
//! Replaces `.github/workflows/pull-request-closed-cleanup.yml` (~1,590 billed
//! Actions minutes/month) with pure Rust. Safety rule: only caches whose `ref`
//! is literally `refs/pull/<number>/merge` are deleted, so `main`'s caches and
//! other PRs' caches are never touched.

use serde_json::Value;

/// A closed pull request webhook event.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClosedEvent {
    pub number: u64,
    pub git_ref: String,
}

/// Returns `Some(ClosedEvent)` when `event` is a `pull_request` `closed`
/// webhook with a valid PR number.
#[must_use]
pub fn parse_event(event: &str, payload: &Value) -> Option<ClosedEvent> {
    if event != "pull_request" {
        return None;
    }
    if payload.pointer("/action").and_then(Value::as_str) != Some("closed") {
        return None;
    }
    let number = payload
        .pointer("/pull_request/number")
        .and_then(Value::as_u64)?;
    (number > 0).then(|| ClosedEvent {
        number,
        git_ref: format!("refs/pull/{number}/merge"),
    })
}

/// Extracts cache IDs from `GET /repos/{owner}/{repo}/actions/caches` whose
/// `ref` matches `expected_ref` exactly.
#[must_use]
pub fn matching_cache_ids(body: &Value, expected_ref: &str) -> Vec<u64> {
    body.get("actions_caches")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .filter(|c| c.get("ref").and_then(Value::as_str) == Some(expected_ref))
                .filter_map(|c| c.get("id").and_then(Value::as_u64))
                .collect()
        })
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn parses_closed_pr_event_only() {
        assert_eq!(
            parse_event(
                "pull_request",
                &json!({"action": "closed", "pull_request": {"number": 42}})
            ),
            Some(ClosedEvent {
                number: 42,
                git_ref: "refs/pull/42/merge".to_string(),
            })
        );
        assert_eq!(
            parse_event(
                "pull_request",
                &json!({"action": "opened", "pull_request": {"number": 42}})
            ),
            None
        );
        assert_eq!(
            parse_event(
                "push",
                &json!({"action": "closed", "pull_request": {"number": 42}})
            ),
            None
        );
    }

    #[test]
    fn filters_strictly_by_exact_pr_ref() {
        let body = json!({
            "actions_caches": [
                {"id": 10, "ref": "refs/pull/42/merge"},
                {"id": 11, "ref": "refs/heads/main"},
                {"id": 12, "ref": "refs/pull/420/merge"},
                {"id": 13, "ref": "refs/pull/42/merge"}
            ]
        });
        assert_eq!(
            matching_cache_ids(&body, "refs/pull/42/merge"),
            vec![10, 13]
        );
    }
}
