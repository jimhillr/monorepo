//! `GET /api/github/folders/<n>,<n>`: which top-level folders each pull
//! request changes, for the filter bar on Approve and Acknowledge (pane
//! decision 0007, item 8).
//!
//! One GraphQL read covers every pull request asked for, where the REST API
//! needs one call each (forge decision 0019). Pure: builds each request and
//! reads its answer; `lib.rs` sends it with pane's read-only token.

use pane_model::touched::{Touched, Touches, folder};
use serde_json::{Value, json};

/// Files GitHub lists for a pull request in one read, its maximum.
const FILES: usize = 100;

/// The most reads for one answer. A pull request with more files than that
/// (500) is marked `more`, and pane shows it whatever the filter is.
pub const MAX_READS: usize = 5;

/// The status pane answers with when GitHub refuses for the reason `why`:
/// GraphQL says a limit is used up in a `200`.
#[must_use]
pub fn refused_status(why: &str) -> u16 {
    if why.to_ascii_lowercase().contains("rate limit") {
        429
    } else {
        502
    }
}

/// Reads the folders of some pull requests, a page of files at a time.
pub struct Reader {
    owner: String,
    name: String,
    /// Pull requests with files left to read, and where to go on from.
    left: Vec<(u64, Option<String>)>,
    found: Touches,
}

impl Reader {
    /// A reader for `numbers` in `repo` (`owner/name`), or `None` when that
    /// isn't a repository's name.
    #[must_use]
    pub fn new(repo: &str, numbers: &[u64]) -> Option<Self> {
        let safe = |s: &str| {
            !s.is_empty()
                && s.bytes()
                    .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'))
        };
        let (owner, name) = repo.split_once('/').filter(|(o, n)| safe(o) && safe(n))?;
        Some(Self {
            owner: owner.to_owned(),
            name: name.to_owned(),
            left: numbers.iter().map(|n| (*n, None)).collect(),
            found: Touches::new(),
        })
    }

    /// The next GraphQL request body, or `None` when every file is read.
    #[must_use]
    pub fn next_query(&self) -> Option<Value> {
        if self.left.is_empty() {
            return None;
        }
        let pulls: Vec<String> = self
            .left
            .iter()
            .map(|(number, after)| {
                // A JSON string is a valid GraphQL string.
                let after = after
                    .as_ref()
                    .map(|cursor| format!(", after: {}", json!(cursor)))
                    .unwrap_or_default();
                format!(
                    "p{number}: pullRequest(number: {number}) {{ files(first: {FILES}{after}) \
                     {{ nodes {{ path }} pageInfo {{ hasNextPage endCursor }} }} }}"
                )
            })
            .collect();
        Some(json!({
            "query": format!(
                "query {{ repository(owner: \"{}\", name: \"{}\") {{ {} }} }}",
                self.owner,
                self.name,
                pulls.join(" ")
            )
        }))
    }

    /// Takes in GitHub's answer to [`Reader::next_query`]. A pull request
    /// GitHub sends nothing for is marked `more`: pane then can't place it.
    ///
    /// # Errors
    ///
    /// GitHub's reason, when the answer has no repository (a limit, say).
    pub fn read(&mut self, answer: &Value) -> Result<(), String> {
        let Some(repo) = answer.pointer("/data/repository").filter(|r| r.is_object()) else {
            return Err(answer
                .pointer("/errors/0/message")
                .and_then(Value::as_str)
                .unwrap_or("GitHub's answer has no repository")
                .to_owned());
        };
        for (number, _) in std::mem::take(&mut self.left) {
            let touched = self.found.entry(number).or_default();
            let files = &repo[format!("p{number}")]["files"];
            let Some(nodes) = files["nodes"].as_array() else {
                touched.more = true;
                continue;
            };
            let paths = nodes.iter().filter_map(|n| n["path"].as_str());
            touched.folders.extend(paths.map(|p| folder(p).to_owned()));
            if files["pageInfo"]["hasNextPage"].as_bool() == Some(true) {
                match files["pageInfo"]["endCursor"].as_str() {
                    Some(cursor) => self.left.push((number, Some(cursor.to_owned()))),
                    None => touched.more = true,
                }
            }
        }
        Ok(())
    }

    /// What was found, with `more` on each pull request not read to its end.
    #[must_use]
    pub fn finish(mut self) -> Touches {
        for (number, _) in self.left {
            self.found
                .entry(number)
                .or_insert_with(Touched::unknown)
                .more = true;
        }
        self.found
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    fn files(paths: &[&str], next: Option<&str>) -> Value {
        let nodes: Vec<Value> = paths.iter().map(|p| json!({ "path": p })).collect();
        json!({ "files": {
            "nodes": nodes,
            "pageInfo": { "hasNextPage": next.is_some(), "endCursor": next },
        }})
    }

    fn query(reader: &Reader) -> String {
        reader
            .next_query()
            .and_then(|q| q["query"].as_str().map(str::to_owned))
            .unwrap_or_default()
    }

    #[test]
    fn reads_every_pull_request_in_one_query() -> TestResult {
        let mut reader = Reader::new("jimhillr/monorepo", &[7, 8]).ok_or("repo")?;
        let q = query(&reader);
        assert!(q.starts_with(r#"query { repository(owner: "jimhillr", name: "monorepo") { p7: "#));
        assert!(q.contains("p8: pullRequest(number: 8) { files(first: 100) {"));

        reader.read(&json!({ "data": { "repository": {
            "p7": files(&["pane/web/src/main.rs", "pane/README.md", "AGENTS.md"], None),
            "p8": null,
        }}}))?;
        assert_eq!(reader.next_query(), None);
        let found = reader.finish();
        assert_eq!(found[&7].folders, ["".to_owned(), "pane".to_owned()].into());
        assert!(!found[&7].more);
        // GitHub sent nothing for 8, so pane can't say what it changes.
        assert_eq!(found[&8], Touched::unknown());
        Ok(())
    }

    #[test]
    fn goes_on_only_where_files_are_left() -> TestResult {
        let mut reader = Reader::new("o/r", &[7, 8]).ok_or("repo")?;
        reader.read(&json!({ "data": { "repository": {
            "p7": files(&["pane/a"], None),
            "p8": files(&["forge/a"], Some("Mg==")),
        }}}))?;
        let q = query(&reader);
        assert!(!q.contains("p7:"));
        assert!(q.contains(r#"files(first: 100, after: "Mg==")"#));
        reader.read(&json!({ "data": { "repository": {
            "p8": files(&["chores/a"], Some("Mw==")),
        }}}))?;
        // Stopped before the end: what it found, and that there is more.
        let found = reader.finish();
        assert_eq!(
            found[&8].folders,
            ["chores".to_owned(), "forge".to_owned()].into()
        );
        assert!(found[&8].more);
        assert!(!found[&7].more);
        Ok(())
    }

    #[test]
    fn a_refusal_gives_githubs_reason() -> TestResult {
        let mut reader = Reader::new("o/r", &[7]).ok_or("repo")?;
        let limited =
            json!({ "errors": [{ "type": "RATE_LIMITED", "message": "API rate limit exceeded" }] });
        assert_eq!(
            reader.read(&limited),
            Err("API rate limit exceeded".to_owned())
        );
        assert_eq!(refused_status("API rate limit exceeded"), 429);
        assert_eq!(refused_status("Something went wrong"), 502);
        assert!(reader.read(&json!({})).is_err());
        assert!(Reader::new("not-a-repo", &[7]).is_none());
        assert!(Reader::new("o/r\") { x }", &[7]).is_none());
        Ok(())
    }
}
