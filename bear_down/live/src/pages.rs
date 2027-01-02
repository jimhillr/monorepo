//! The Stats and Matchups pages, newer than the last deploy (BEAR-021,
//! BEAR-027, `docs/rooting-json.md`, "Between deploys"). The site writes
//! `/stats`, `/matchups` and a page for every team under each only when it
//! deploys, so a page could miss a week's games. So the `Oddsmaker` asks the
//! odds Container for every page of a [`Section`] at once: the stats each
//! morning in season, once nflverse has added the night's games, and the
//! matchups then and after each final it finds. It keeps the last good ones,
//! and `GET /api/stats/CHI` hands a page the one it shows
//! (`web/public/newer.js`).
//!
//! Plain Rust, so `cargo test` checks it natively; `glue/oddsmaker.rs`
//! connects it to the Workers runtime.

use std::collections::BTreeSet;

use bear_down_core::Team;
use serde::{Deserialize, Serialize};

use crate::injuries::only_words;
use crate::time;

/// Pages that come as a set: the section's own, and one for every team.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Section {
    Stats,
    Matchups,
}

impl Section {
    pub const ALL: [Self; 2] = [Self::Stats, Self::Matchups];

    /// Its name in every address and storage key.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Stats => "stats",
            Self::Matchups => "matchups",
        }
    }

    /// Where `team`'s page is kept, or the section's own: "stats/CHI".
    #[must_use]
    pub fn key(self, team: Option<Team>) -> String {
        let name = self.name();
        team.map_or_else(|| name.to_owned(), |team| format!("{name}/{}", team.abbr()))
    }

    /// Where its [`Tally`] is kept.
    #[must_use]
    pub fn tally_key(self) -> String {
        format!("{}_tally", self.name())
    }
}

/// The page `path` names: "/stats" or "/stats/CHI", after any "/api".
#[must_use]
pub fn at(path: &str) -> Option<(Section, Option<Team>)> {
    let path = path.strip_prefix('/')?;
    let (name, team) = match path.split_once('/') {
        Some((name, team)) => (name, Some(Team::from_abbr(team)?)),
        None => (path, None),
    };
    let section = Section::ALL.into_iter().find(|s| s.name() == name)?;
    Some((section, team))
}

/// What `bear_down compute serve` answers `POST /stats` and `POST
/// /matchups` (`cli/src/compute/pages.rs`, `Answer`).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Answer {
    /// When nflverse's files were read, RFC 3339 UTC.
    pub built_at: String,
    /// Every page, or none before the season's first stats.
    pub pages: Vec<Page>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Page {
    /// "CHI", or `None` for the section's own page.
    pub team: Option<String>,
    pub title: String,
    /// The HTML in the page's `<main>`.
    pub body: String,
}

/// One page as it is kept and as `GET /api/stats/CHI` answers it.
#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct Kept<'a> {
    pub built_at: &'a str,
    pub title: &'a str,
    pub body: &'a str,
}

impl Answer {
    /// Each page with the key it is kept under.
    pub fn kept(&self, section: Section) -> impl Iterator<Item = (String, Kept<'_>)> {
        self.pages.iter().map(move |page| {
            let team = page.team.as_deref().and_then(Team::from_abbr);
            let kept = Kept {
                built_at: &self.built_at,
                title: &page.title,
                body: &page.body,
            };
            (section.key(team), kept)
        })
    }
}

/// How a section's asks went, for the admin: no team and no number of
/// theirs.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tally {
    /// When the kept pages were read, RFC 3339 UTC.
    pub built_at: Option<String>,
    /// Asks since that gave none.
    pub failed_in_a_row: u32,
}

impl Tally {
    /// Counts one ask: `answer` is what came, if anything good.
    pub fn asked(&mut self, answer: Option<&Answer>) {
        match answer {
            Some(answer) => {
                self.failed_in_a_row = 0;
                if !answer.pages.is_empty() {
                    self.built_at = Some(answer.built_at.clone());
                }
            }
            None => self.failed_in_a_row += 1,
        }
    }
}

/// Reads the Container's answer, refusing one that isn't a section's pages:
/// one of each, or none at all.
///
/// # Errors
///
/// Why it was refused.
pub fn check(answer: &str) -> Result<Answer, &'static str> {
    let answer: Answer = serde_json::from_str(answer).map_err(|_| "not a section's pages")?;
    if time::parse(&answer.built_at).is_none() {
        return Err("the time isn't RFC 3339");
    }
    let mut seen = BTreeSet::new();
    for page in &answer.pages {
        let team = page.team.as_deref();
        if team.is_some_and(|team| Team::from_abbr(team).is_none()) {
            return Err("a page of no team");
        }
        if !seen.insert(team) {
            return Err("a page twice");
        }
        only_words(&page.body)?;
    }
    if !seen.is_empty() && seen.len() != 1 + Team::all().count() {
        return Err("a page is missing");
    }
    Ok(answer)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn answer() -> serde_json::Value {
        let page = |team: Option<&str>| {
            serde_json::json!({
                "team": team,
                "title": "2026 NFL stats",
                "body": "<h1>2026 NFL stats</h1>\n<p>Through week 16.</p>\n",
            })
        };
        let teams = Team::all().map(|team| page(Some(team.abbr())));
        let pages: Vec<_> = std::iter::once(page(None)).chain(teams).collect();
        serde_json::json!({"built_at": "2026-12-28T07:15:20Z", "pages": pages})
    }

    #[test]
    fn keeps_only_a_sections_pages() {
        let good = check(&answer().to_string()).unwrap_or_else(|e| panic!("{e}"));
        let keys: BTreeSet<_> = good.kept(Section::Stats).map(|(key, _)| key).collect();
        assert_eq!(keys.len(), 33);
        assert!(keys.contains("stats") && keys.contains("stats/CHI"));
        let (_, first) = good.kept(Section::Stats).next().expect("the league's");
        let first = serde_json::to_value(first).unwrap_or_default();
        assert_eq!(first["built_at"], "2026-12-28T07:15:20Z");
        assert_eq!(first["title"], "2026 NFL stats");

        assert!(check(r#"{"error":"nflverse didn't answer"}"#).is_err());
        let with = |path: &str, value: serde_json::Value| {
            let mut changed = answer();
            if let Some(field) = changed.pointer_mut(path) {
                *field = value;
            }
            check(&changed.to_string())
        };
        assert!(with("/built_at", "today".into()).is_err());
        let script = "<h1>x</h1><script src=/x.js></script>";
        assert!(with("/pages/5/body", script.into()).is_err());
        let link = "<h1>x</h1><a href=\"https://evil.example\">";
        assert!(with("/pages/5/body", link.into()).is_err());
        assert!(with("/pages/5/team", "XYZ".into()).is_err());
        assert!(with("/pages/5/team", serde_json::Value::Null).is_err());
        // All of them or none: one page alone would be newer than the rest.
        let one = answer()["pages"][0].clone();
        assert!(with("/pages", vec![one].into()).is_err());
        assert!(with("/pages", serde_json::json!([])).is_ok());
    }

    #[test]
    fn a_failed_ask_keeps_the_last_good_pages() {
        let good = check(&answer().to_string()).unwrap_or_else(|e| panic!("{e}"));
        let none_yet = Answer {
            pages: Vec::new(),
            ..good.clone()
        };
        let mut tally = Tally::default();
        tally.asked(Some(&none_yet));
        assert_eq!(tally, Tally::default());
        tally.asked(Some(&good));
        tally.asked(None);
        tally.asked(None);
        assert_eq!(tally.built_at.as_deref(), Some("2026-12-28T07:15:20Z"));
        assert_eq!(tally.failed_in_a_row, 2);
        tally.asked(Some(&none_yet));
        assert_eq!(tally.failed_in_a_row, 0);
    }

    #[test]
    fn finds_the_page_a_path_names() {
        assert_eq!(at("/stats"), Some((Section::Stats, None)));
        let bears = Some((Section::Matchups, Some(Team::BEARS)));
        assert_eq!(at("/matchups/CHI"), bears);
        for path in ["/stats/", "/stats/NOPE", "/stats/CHI/2026-15", "/final"] {
            assert_eq!(at(path), None, "{path}");
        }
    }
}
