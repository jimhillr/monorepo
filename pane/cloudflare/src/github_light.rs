//! The light that says whether pane itself can read GitHub: its Worker
//! mints the same read-only token the Approve page uses and reads one
//! commit with it. From 2026-12-18 to 2026-12-26 the App's key had never
//! been set, every `/api/github/*` route answered 503, and nothing noticed
//! until somebody opened Approve.
//!
//! The light's words are this module's own, never GitHub's text.

use crate::api::ApiResponse;
use pane_model::Health;
use pane_model::lights::Lookup;

/// The `service` of its row in `standards/repo-health.toml`.
pub const SERVICE: &str = "pane-reads-github";

/// How long an answer is kept, in seconds, so opening the Health page again
/// costs GitHub nothing.
pub const KEEP_FOR: u64 = 5 * 60;

/// How long GitHub has to answer, in seconds, so a slow one can't hold up
/// the other lights.
pub const ANSWER_WITHIN: u64 = 8;

/// The small thing pane reads: the newest commit on `main`.
#[must_use]
pub fn path(repo: &str) -> String {
    format!("/repos/{repo}/commits?sha=main&per_page=1")
}

/// Whether an answer from `at` still stands at `now`.
#[must_use]
pub fn is_fresh(at: u64, now: u64) -> bool {
    now.saturating_sub(at) < KEEP_FOR
}

/// How asking GitHub went.
pub enum Asked {
    /// Pane got no token, and its Worker would have answered this.
    NoToken(ApiResponse),
    /// The read's HTTP status.
    Read(u16),
    /// Nothing came back from the read.
    NoAnswer,
    /// Nothing came back within [`ANSWER_WITHIN`].
    Late,
}

/// The light for how it went.
#[must_use]
pub fn lookup(asked: &Asked) -> Lookup {
    let why = match asked {
        Asked::Read(200..=299) => {
            return Lookup::Answered {
                light: Health::Green,
                reason: "pane can read GitHub".into(),
            };
        }
        Asked::Read(status) => format!("GitHub refused the read (HTTP {status})"),
        Asked::NoToken(answer) => match answer.status {
            503 => "its GitHub App ID or key isn't set".into(),
            500 => "its GitHub App key can't be used".into(),
            _ => "GitHub gave it no token: the key may be revoked, or GitHub may be down".into(),
        },
        Asked::NoAnswer => "GitHub didn't answer".into(),
        Asked::Late => format!("GitHub didn't answer in {ANSWER_WITHIN} seconds"),
    };
    Lookup::Answered {
        light: Health::Red,
        reason: format!("pane can't read GitHub: {why}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn said(asked: &Asked) -> Option<(Health, String)> {
        match lookup(asked) {
            Lookup::Answered { light, reason } => Some((light, reason)),
            _ => None,
        }
    }

    #[test]
    fn a_read_that_works_is_green() {
        let green = (Health::Green, "pane can read GitHub".to_owned());
        assert_eq!(said(&Asked::Read(200)), Some(green));
    }

    #[test]
    fn a_missing_or_refused_key_is_red_and_says_why() {
        let no_token = |status| Asked::NoToken(ApiResponse::error(status, "x"));
        for (asked, why) in [
            (no_token(503), "its GitHub App ID or key isn't set"),
            (no_token(500), "its GitHub App key can't be used"),
            (no_token(502), "the key may be revoked"),
            (Asked::Read(401), "HTTP 401"),
            (Asked::NoAnswer, "didn't answer"),
            (Asked::Late, "didn't answer in 8 seconds"),
        ] {
            let (light, reason) = said(&asked).unwrap();
            assert_eq!(light, Health::Red, "{reason}");
            assert!(reason.contains(why), "{reason} should say {why}");
        }
    }

    #[test]
    fn what_github_wrote_is_never_repeated() {
        let answer = ApiResponse::error(502, "Bad credentials for ghs_abc");
        let (_, reason) = said(&Asked::NoToken(answer)).unwrap();
        assert!(!reason.contains("ghs_") && !reason.contains("credentials"));
    }

    #[test]
    fn an_answer_stands_for_five_minutes() {
        assert!(is_fresh(1_000, 1_000) && is_fresh(1_000, 1_299));
        assert!(!is_fresh(1_000, 1_300));
    }

    #[test]
    fn it_reads_one_commit() {
        let path = path("jimhillr/monorepo");
        assert_eq!(path, "/repos/jimhillr/monorepo/commits?sha=main&per_page=1");
    }

    /// The row in the repo's own list, so the light can't be renamed away.
    #[test]
    fn the_repo_health_list_has_its_row() {
        let list = include_str!("../../../standards/repo-health.toml");
        let health: pane_model::repo_health::RepoHealth = toml::from_str(list).unwrap();
        let mut rows = health.domain.iter().flat_map(|d| &d.row);
        let row = rows.find(|r| r.service.as_deref() == Some(SERVICE));
        assert_eq!(row.and_then(|r| r.project.as_deref()), Some("pane"));
    }
}
