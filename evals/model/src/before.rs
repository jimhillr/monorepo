//! What a `load` eval asks the local Worker for once, before its first step:
//! a short-lived token its requests then carry, such as a site pass
//! (PERF-102: from the Worker on the runner, never from Cloudflare).
//!
//! ```toml
//! before = { method = "POST", path = "/v1/pass", header = "Origin: ${PERF_URL}", body = '{"token":"perf"}', take = "pass" }
//! header = "Authorization: Bearer ${BEFORE}"
//! ```

use serde::{Deserialize, Serialize};

/// One request, and the answer's field the load's requests use.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Before {
    /// The route, joined to the local Worker's base URL.
    pub path: String,
    /// Default `GET`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub method: Option<String>,
    /// One `"name: value"` header, with `${NAME}` replaced as in the load's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub header: Option<String>,
    /// The request's body, with `${NAME}` replaced.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub body: Option<String>,
    /// The text field of the JSON answer that becomes `${BEFORE}` in the
    /// load's `header` and `body`.
    pub take: String,
}

/// What is wrong with a `before`.
pub fn check(before: &Before) -> Vec<String> {
    let mut problems = Vec::new();
    if !before.path.starts_with('/') {
        problems.push("before.path must start with /".into());
    }
    if let Some(method) = &before.method
        && !is_method(method)
    {
        problems.push(format!(
            "before.method `{method}` must be uppercase, like POST"
        ));
    }
    if let Some(header) = &before.header
        && !is_header(header)
    {
        problems.push(format!("before.header `{header}` must be \"name: value\""));
    }
    if before.take.is_empty() {
        problems.push("before.take must name a field of the JSON answer".into());
    }
    problems
}

/// An uppercase HTTP method.
pub(crate) fn is_method(method: &str) -> bool {
    !method.is_empty() && method.chars().all(|c| c.is_ascii_uppercase())
}

/// A `"name: value"` header.
pub(crate) fn is_header(header: &str) -> bool {
    header
        .split_once(':')
        .is_some_and(|(name, _)| !name.trim().is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_each_bad_field() {
        let good = Before {
            path: "/v1/pass".into(),
            method: Some("POST".into()),
            header: Some("Origin: ${PERF_URL}".into()),
            body: None,
            take: "pass".into(),
        };
        assert!(check(&good).is_empty());
        let bad = Before {
            path: "v1/pass".into(),
            method: Some("post".into()),
            header: Some("no colon".into()),
            body: None,
            take: String::new(),
        };
        let found = check(&bad).join("\n");
        for want in [
            "before.path must start",
            "before.method `post`",
            "before.header `no colon`",
            "before.take",
        ] {
            assert!(found.contains(want), "missing {want} in {found}");
        }
    }
}
