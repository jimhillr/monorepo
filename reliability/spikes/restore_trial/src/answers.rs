//! Reading what wrangler prints, and writing what the run's page shows.

use serde_json::Value;

/// The rows each statement of `wrangler d1 execute --json` returned, as one
/// text, so two databases can be compared.
pub fn rows(json: &str) -> Option<String> {
    let answers: Value = serde_json::from_str(json).ok()?;
    let rows: Vec<&Value> = answers
        .as_array()?
        .iter()
        .map(|a| {
            a.get("results")
                .filter(|r| r.as_array().is_some_and(|r| !r.is_empty()))
        })
        .collect::<Option<_>>()?;
    serde_json::to_string(&rows).ok()
}

/// One text field of a JSON object.
pub fn field(json: &str, key: &str) -> Option<String> {
    let v: Value = serde_json::from_str(json).ok()?;
    v[key].as_str().map(str::to_string)
}

/// The size in `wrangler d1 info --json`, in MB.
pub fn megabytes(json: &str) -> Option<u64> {
    let v: Value = serde_json::from_str(json).ok()?;
    v["database_size"].as_u64().map(|b| b / 1_000_000)
}

/// A message as one GitHub Actions notice, which shows on the run's page.
pub fn notice(title: &str, body: &str) -> String {
    let body = body
        .replace('%', "%25")
        .replace('\r', "%0D")
        .replace('\n', "%0A");
    format!("::notice title={title}::{body}")
}

/// The part of a failed command's output that says why.
pub fn tail(text: &str) -> String {
    let lines: Vec<&str> = text
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.contains("wrangler/logs") && !l.contains("http"))
        .collect();
    lines[lines.len().saturating_sub(6)..].join(" / ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rows_leave_out_timings() {
        let a = r#"[{"results":[{"n":1}],"success":true,"meta":{"duration":5}}]"#;
        let b = r#"[{"results":[{"n":1}],"success":true,"meta":{"duration":9}}]"#;
        let c = r#"[{"results":[{"n":2}],"success":true,"meta":{"duration":5}}]"#;
        assert_eq!(rows(a), rows(b));
        assert!(rows(a).is_some());
        assert_ne!(rows(a), rows(c));
    }

    #[test]
    fn an_answer_with_nothing_in_it_is_not_a_match() {
        for empty in [r#"[{"results":[]}]"#, r#"[{"success":true}]"#, "{}", "oops"] {
            assert_eq!(rows(empty), None, "{empty}");
        }
    }

    #[test]
    fn reads_bookmarks_and_sizes() {
        let restored = r#"{"bookmark":"b2","previous_bookmark":"b1"}"#;
        assert_eq!(field(restored, "previous_bookmark").as_deref(), Some("b1"));
        assert_eq!(field(restored, "nope"), None);
        assert_eq!(megabytes(r#"{"database_size":12000000}"#), Some(12));
    }

    #[test]
    fn notices_stay_on_one_line() {
        assert_eq!(notice("t", "10%\nb"), "::notice title=t::10%25%0Ab");
    }

    #[test]
    fn tails_drop_links() {
        // wrangler prints an export's download link, good for an hour.
        assert_eq!(tail("a\n\nsee https://x/signed\nb"), "a / b");
    }
}
