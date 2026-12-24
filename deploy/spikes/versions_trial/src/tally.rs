//! Counting which version answered.

use std::fmt;

use serde_json::Value;

/// Answers by version. `other` is anything that was neither: an error, a
/// 404, a page that isn't ours.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Tally {
    pub a: u32,
    pub b: u32,
    pub other: u32,
}

impl Tally {
    pub fn add(&mut self, version: Option<&str>) {
        match version {
            Some("a") => self.a += 1,
            Some("b") => self.b += 1,
            _ => self.other += 1,
        }
    }

    pub fn of<'a>(versions: impl IntoIterator<Item = Option<&'a str>>) -> Self {
        let mut tally = Self::default();
        for v in versions {
            tally.add(v);
        }
        tally
    }
}

impl fmt::Display for Tally {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "a {}, b {}, other {}", self.a, self.b, self.other)
    }
}

/// Which version a `/version.json` or `/items` body came from.
pub fn answered(body: &str) -> Option<String> {
    let v: Value = serde_json::from_str(body).ok()?;
    v["trial"].as_str().map(str::to_string)
}

/// Which version a page came from, by the script it asks for.
pub fn page_version(html: &str) -> Option<&'static str> {
    ["a", "b"]
        .into_iter()
        .find(|v| html.contains(&format!("/app-{v}.js")))
}

/// One cron run, as `/crons` lists it.
#[derive(Debug, Clone, PartialEq, Eq, serde::Deserialize)]
pub struct CronRun {
    pub id: u64,
    pub version: String,
    pub cron: String,
    pub at: String,
}

/// Cron runs after `after`, by version, and every schedule seen.
pub fn crons(runs: &[CronRun], after: u64) -> (Tally, Vec<String>) {
    let new: Vec<&CronRun> = runs.iter().filter(|r| r.id > after).collect();
    let tally = Tally::of(new.iter().map(|r| Some(r.version.as_str())));
    let mut seen: Vec<String> = new.iter().map(|r| r.cron.clone()).collect();
    seen.sort();
    seen.dedup();
    (tally, seen)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_by_version() {
        let t = Tally::of([Some("a"), Some("b"), Some("a"), None, Some("c")]);
        assert_eq!(
            t,
            Tally {
                a: 2,
                b: 1,
                other: 2
            }
        );
        assert_eq!(t.to_string(), "a 2, b 1, other 2");
    }

    #[test]
    fn reads_who_answered() {
        assert_eq!(answered("{\"trial\":\"b\"}").as_deref(), Some("b"));
        assert_eq!(answered("<html>"), None);
        assert_eq!(
            page_version(include_str!("../site_a/index.html")),
            Some("a")
        );
        assert_eq!(
            page_version(include_str!("../site_b/index.html")),
            Some("b")
        );
        assert_eq!(page_version("not found"), None);
    }

    #[test]
    fn counts_only_cron_runs_after_the_split() {
        let run = |id, version: &str, cron: &str| CronRun {
            id,
            version: version.into(),
            cron: cron.into(),
            at: String::new(),
        };
        let runs = [
            run(1, "a", "* * * * *"),
            run(2, "a", "* * * * *"),
            run(3, "b", "* * * * *"),
        ];
        let (tally, seen) = crons(&runs, 1);
        assert_eq!(
            tally,
            Tally {
                a: 1,
                b: 1,
                other: 0
            }
        );
        assert_eq!(seen, ["* * * * *"]);
    }
}
