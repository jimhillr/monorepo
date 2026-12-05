//! Pure GitHub webhook event parsing and filtering.

use serde_json::Value;

/// What a verified GitHub webhook event asks the reviewer to do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WebhookTarget {
    /// GitHub's `ping` delivery when configuring the webhook.
    Ping,
    /// Ignore this event or action (no GitHub API calls needed).
    Ignore(String),
    /// Evaluate these specific pull request numbers.
    PullRequests(Vec<u64>),
    /// `check_suite` or `check_run` completed with an empty `pull_requests`
    /// array: look up open PRs matching `head_sha`.
    HeadSha(String),
}

const PR_ACTIONS: &[&str] = &[
    "opened",
    "synchronize",
    "ready_for_review",
    "reopened",
    "unlabeled",
];

/// Determines whether a GitHub webhook event should trigger PR evaluation.
pub fn parse_event(event: &str, payload: &Value) -> WebhookTarget {
    match event {
        "ping" => WebhookTarget::Ping,
        "pull_request" => parse_pull_request(payload),
        "check_suite" => parse_check_event(payload, "check_suite"),
        "check_run" => parse_check_event(payload, "check_run"),
        other => WebhookTarget::Ignore(format!("unsupported event '{other}'")),
    }
}

fn parse_pull_request(payload: &Value) -> WebhookTarget {
    let action = payload.get("action").and_then(Value::as_str).unwrap_or("");
    if !PR_ACTIONS.contains(&action) {
        return WebhookTarget::Ignore(format!("pull_request action '{action}' is not actionable"));
    }
    let Some(number) = payload
        .pointer("/pull_request/number")
        .or_else(|| payload.get("number"))
        .and_then(Value::as_u64)
    else {
        return WebhookTarget::Ignore("pull_request payload missing PR number".into());
    };
    if payload
        .pointer("/pull_request/draft")
        .and_then(Value::as_bool)
        == Some(true)
    {
        return WebhookTarget::Ignore(format!("PR #{number} is a draft"));
    }
    WebhookTarget::PullRequests(vec![number])
}

fn parse_check_event(payload: &Value, key: &str) -> WebhookTarget {
    let action = payload.get("action").and_then(Value::as_str).unwrap_or("");
    if action != "completed" {
        return WebhookTarget::Ignore(format!("{key} action '{action}' is not 'completed'"));
    }
    let Some(obj) = payload.get(key) else {
        return WebhookTarget::Ignore(format!("payload missing '{key}' object"));
    };
    let conclusion = obj.get("conclusion").and_then(Value::as_str).unwrap_or("");
    if !matches!(conclusion, "success" | "neutral" | "skipped") {
        return WebhookTarget::Ignore(format!("{key} concluded '{conclusion}'"));
    }
    let mut numbers: Vec<u64> = obj
        .get("pull_requests")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .filter_map(|pr| pr.get("number").and_then(Value::as_u64))
                .collect()
        })
        .unwrap_or_default();
    numbers.sort_unstable();
    numbers.dedup();
    if !numbers.is_empty() {
        return WebhookTarget::PullRequests(numbers);
    }
    match obj.get("head_sha").and_then(Value::as_str) {
        Some(sha) if !sha.is_empty() => WebhookTarget::HeadSha(sha.to_string()),
        _ => WebhookTarget::Ignore(format!("{key} has neither pull_requests nor head_sha")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn handles_ping_and_unknown_events() {
        assert_eq!(parse_event("ping", &json!({})), WebhookTarget::Ping);
        assert!(matches!(
            parse_event("push", &json!({})),
            WebhookTarget::Ignore(_)
        ));
    }

    #[test]
    fn filters_pull_request_actions_and_drafts() {
        for action in PR_ACTIONS {
            let p = json!({"action": action, "pull_request": {"number": 42, "draft": false}});
            assert_eq!(
                parse_event("pull_request", &p),
                WebhookTarget::PullRequests(vec![42])
            );
        }
        let draft = json!({"action": "opened", "pull_request": {"number": 42, "draft": true}});
        assert!(matches!(
            parse_event("pull_request", &draft),
            WebhookTarget::Ignore(_)
        ));
        let closed = json!({"action": "closed", "pull_request": {"number": 42, "draft": false}});
        assert!(matches!(
            parse_event("pull_request", &closed),
            WebhookTarget::Ignore(_)
        ));
    }

    #[test]
    fn handles_check_suite_and_check_run_with_pr_list_or_sha_fallback() {
        let suite_with_pr = json!({
            "action": "completed",
            "check_suite": {
                "conclusion": "success",
                "head_sha": "abc123",
                "pull_requests": [{"number": 10}, {"number": 10}, {"number": 7}]
            }
        });
        assert_eq!(
            parse_event("check_suite", &suite_with_pr),
            WebhookTarget::PullRequests(vec![7, 10])
        );

        let run_sha_only = json!({
            "action": "completed",
            "check_run": {
                "conclusion": "success",
                "head_sha": "deadbeef",
                "pull_requests": []
            }
        });
        assert_eq!(
            parse_event("check_run", &run_sha_only),
            WebhookTarget::HeadSha("deadbeef".into())
        );

        let failed_run = json!({
            "action": "completed",
            "check_run": {
                "conclusion": "failure",
                "head_sha": "deadbeef",
                "pull_requests": [{"number": 9}]
            }
        });
        assert!(matches!(
            parse_event("check_run", &failed_run),
            WebhookTarget::Ignore(_)
        ));
    }
}
