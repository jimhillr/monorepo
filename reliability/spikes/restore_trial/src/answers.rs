//! Reading what wrangler prints, and writing what the run's page shows.

use serde_json::Value;

/// The `at` column of the rows the last statement of
/// `wrangler d1 execute --json` returned.
pub fn times(json: &str) -> Option<Vec<u64>> {
    let answers: Value = serde_json::from_str(json).ok()?;
    let rows = answers.as_array()?.last()?["results"].as_array()?;
    rows.iter().map(|row| row["at"].as_u64()).collect()
}

/// One text field of a JSON object.
pub fn field(json: &str, key: &str) -> Option<String> {
    let v: Value = serde_json::from_str(json).ok()?;
    v[key].as_str().map(str::to_string)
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
    fn reads_the_times_of_rows() {
        let two = r#"[{"results":[{"at":5},{"at":9}],"success":true}]"#;
        assert_eq!(times(two), Some(vec![5, 9]));
        assert_eq!(times(r#"[{"results":[]}]"#), Some(vec![]));
        for bad in [r#"[{"results":[{"n":1}]}]"#, "[]", "{}", "oops"] {
            assert_eq!(times(bad), None, "{bad}");
        }
    }

    #[test]
    fn reads_bookmarks() {
        let restored = r#"{"bookmark":"b2","previous_bookmark":"b1"}"#;
        assert_eq!(field(restored, "previous_bookmark").as_deref(), Some("b1"));
        assert_eq!(field(restored, "nope"), None);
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
