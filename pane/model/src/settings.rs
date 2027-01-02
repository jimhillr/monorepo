//! Settings made by hand in a vendor's dashboard that a person looks at
//! again on a schedule: `standards/settings.toml` with the answers in
//! `standards/settings-checks.jsonl` ("Human checks" in
//! `standards/docs/evals.md`). Neither file holds a secret's value.

use serde::{Deserialize, Serialize};

/// The manifest, from the repo root.
pub const SOURCE: &str = "standards/settings.toml";
/// The answers, from the repo root. The file starts with the first answer.
pub const ANSWERS: &str = "standards/settings-checks.jsonl";

/// One setting, and when to look at it again. The snapshot works out the
/// day and the page compares it with today, because a check can come due
/// between two deploys.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Setting {
    /// What an answer names, such as `claude-connectors`.
    pub id: String,
    /// Who hosts it.
    pub vendor: String,
    /// The dashboard page, as a click path or an address.
    pub place: String,
    /// What it must be.
    pub expect: String,
    /// What breaks without it.
    pub why: String,
    /// How often to look, in days.
    pub every_days: u32,
    /// The latest answer, if there is one.
    #[serde(default)]
    pub last: Option<Answer>,
    /// The day to look again, `YYYY-MM-DD`. `None` is now: nobody ever
    /// looked, or the last answer was that something is wrong.
    #[serde(default)]
    pub due: Option<String>,
}

/// An answer to a check.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Answer {
    /// The day, `YYYY-MM-DD`.
    pub on: String,
    pub ok: bool,
    /// The words that came with it.
    #[serde(default)]
    pub note: Option<String>,
}

impl Setting {
    /// Whether to look at it on `today` (`YYYY-MM-DD`).
    #[must_use]
    pub fn is_due(&self, today: &str) -> bool {
        self.due.as_deref().is_none_or(|day| day <= today)
    }

    /// Whether the last look found something wrong.
    #[must_use]
    pub fn is_wrong(&self) -> bool {
        self.last.as_ref().is_some_and(|answer| !answer.ok)
    }

    /// When somebody last looked, and what they found.
    #[must_use]
    pub fn last_label(&self) -> String {
        match &self.last {
            None => "Never checked".into(),
            Some(Answer { on, ok: true, .. }) => format!("Last ok {on}"),
            Some(Answer { on, note, .. }) => {
                format!("Not ok {on}: {}", note.as_deref().unwrap_or("no note"))
            }
        }
    }
}

/// The settings to look at on `today`: what was wrong first, then in the
/// manifest's order.
#[must_use]
pub fn due<'a>(settings: &'a [Setting], today: &str) -> Vec<&'a Setting> {
    let mut due: Vec<_> = settings.iter().filter(|s| s.is_due(today)).collect();
    due.sort_by_key(|s| !s.is_wrong());
    due
}

#[cfg(test)]
mod tests {
    use super::*;

    fn setting(id: &str, due: Option<&str>, ok: Option<bool>) -> Setting {
        Setting {
            id: id.into(),
            due: due.map(str::to_owned),
            last: ok.map(|ok| Answer {
                on: "2026-12-01".into(),
                ok,
                note: (!ok).then(|| "signed out".into()),
            }),
            ..Setting::default()
        }
    }

    #[test]
    fn a_setting_is_due_on_its_day_and_what_is_wrong_comes_first() {
        let settings = [
            setting("never", None, None),
            setting("today", Some("2026-12-31"), Some(true)),
            setting("tomorrow", Some("2027-01-01"), Some(true)),
            setting("wrong", None, Some(false)),
        ];
        let ids = |today| -> Vec<_> {
            let due = due(&settings, today);
            due.into_iter().map(|s| s.id.as_str()).collect()
        };
        assert_eq!(ids("2026-12-30"), ["wrong", "never"]);
        assert_eq!(ids("2026-12-31"), ["wrong", "never", "today"]);
        assert_eq!(ids("2027-01-01"), ["wrong", "never", "today", "tomorrow"]);
    }

    #[test]
    fn the_last_look_says_what_it_found() {
        let label = |ok| setting("x", None, ok).last_label();
        assert_eq!(label(None), "Never checked");
        assert_eq!(label(Some(true)), "Last ok 2026-12-01");
        assert_eq!(label(Some(false)), "Not ok 2026-12-01: signed out");
    }
}
