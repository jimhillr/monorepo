//! What the People and access page and the management Worker send each
//! other on [`PATH`]: `GET` answers an [`AccessPage`], `POST` takes an
//! [`Action`] and answers the page as it is after it. Errors are
//! [`ErrorBody`] with a 400, 403, 405 or 503.
//!
//! Everything a person reads is worded here, in plain words, so it is
//! tested without a browser.

use serde::{Deserialize, Serialize};

/// The one route the page calls, on the app's own origin.
pub const PATH: &str = "/api/access";

/// The page's heading.
pub const TITLE: &str = "People and access";

/// How the page names whoever an entry in the history is about when they
/// no longer have a row (the history keeps account IDs, never emails).
pub const GONE: &str = "someone who no longer has access";

/// How the page names the admin.
pub const ADMIN: &str = "The admin";

/// One level the admin can give, from the app's `authz/levels.toml`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LevelView {
    /// The schema relation, such as `domain_expert`: what the page sends.
    pub relation: String,
    /// What the page shows, such as "Domain expert".
    pub name: String,
    /// One sentence on what it lets someone do.
    pub description: String,
}

/// Someone who signed in without access and is asking for it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RequestView {
    /// Their account ID, which the page sends back to approve or decline.
    pub sub: String,
    /// From their sign-in, so the admin can tell who is asking.
    pub email: String,
    /// Seconds since the Unix epoch.
    pub requested_at: u64,
}

/// Someone with a level.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PersonView {
    pub sub: String,
    pub email: String,
    /// Their level's relation.
    pub relation: String,
    /// Seconds since the Unix epoch.
    pub appointed_at: u64,
}

/// One change, already in plain words.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HistoryLine {
    pub id: u64,
    /// Seconds since the Unix epoch.
    pub at: u64,
    /// Such as "The admin gave ana@example.com the Domain expert level."
    pub text: String,
}

/// Everything the page shows.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AccessPage {
    /// The levels, in the order `levels.toml` lists them.
    pub levels: Vec<LevelView>,
    /// Requests waiting, oldest first.
    pub requests: Vec<RequestView>,
    /// People with a level, oldest first. The admin is never one of them.
    pub people: Vec<PersonView>,
    /// The history, newest first.
    pub history: Vec<HistoryLine>,
}

impl AccessPage {
    /// What the page calls `relation`: its level's name, or the relation
    /// itself for one `levels.toml` no longer has.
    #[must_use]
    pub fn level_name<'a>(&'a self, relation: &'a str) -> &'a str {
        self.levels
            .iter()
            .find(|l| l.relation == relation)
            .map_or(relation, |l| l.name.as_str())
    }
}

/// What the admin did on the page. Approving takes the email from the
/// stored request, never from the page, so what the admin approved is
/// what they saw.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "action", rename_all = "snake_case", deny_unknown_fields)]
pub enum Action {
    /// Give the person who asked the level `relation`.
    Approve { sub: String, relation: String },
    /// Turn a request down; they can ask again by signing in again.
    Decline { sub: String },
    /// Move someone to another level.
    ChangeLevel { sub: String, relation: String },
    /// Take someone's level away; it stops working on their next request.
    Remove { sub: String },
}

impl Action {
    /// What the history records as the reason, in plain words.
    #[must_use]
    pub fn reason(&self) -> &'static str {
        match self {
            Action::Approve { .. } => "approved their request",
            Action::Decline { .. } => "declined their request",
            Action::ChangeLevel { .. } => "changed their level",
            Action::Remove { .. } => "removed their access",
        }
    }
}

/// An error answer: what went wrong, for the admin to read.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ErrorBody {
    pub error: String,
}

/// One history row in plain words. `before` and `after` are level names;
/// `None` before is an appointment and `None` after a removal.
#[must_use]
pub fn history_text(
    actor: &str,
    person: &str,
    before: Option<&str>,
    after: Option<&str>,
) -> String {
    match (before, after) {
        (None, Some(after)) => format!("{actor} gave {person} the {after} level."),
        (Some(before), Some(after)) => format!("{actor} moved {person} from {before} to {after}."),
        (Some(before), None) => format!("{actor} took the {before} level away from {person}."),
        (None, None) => format!("{actor} changed the access of {person}."),
    }
}

const MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

/// `at` (seconds since the Unix epoch) as a day in UTC, such as
/// "Dec 12, 2026", so the page needs no clock or time zone crate.
#[must_use]
pub fn day(at: u64) -> String {
    // Howard Hinnant's days-to-civil, for days since 1970-01-01.
    let days = at / 86_400 + 719_468;
    let era = days / 146_097;
    let doe = days % 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + u64::from(m <= 2);
    let month = usize::try_from(m - 1).map_or("?", |i| MONTHS[i]);
    format!("{month} {d}, {y}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn auth_001_history_reads_as_plain_words() {
        assert_eq!(
            history_text(ADMIN, "ana@example.com", None, Some("Domain expert")),
            "The admin gave ana@example.com the Domain expert level."
        );
        assert_eq!(
            history_text(
                ADMIN,
                "ana@example.com",
                Some("Reviewer"),
                Some("Domain expert")
            ),
            "The admin moved ana@example.com from Reviewer to Domain expert."
        );
        assert_eq!(
            history_text(ADMIN, GONE, Some("Reviewer"), None),
            "The admin took the Reviewer level away from someone who no longer has access."
        );
        assert_eq!(
            history_text(ADMIN, GONE, None, None),
            "The admin changed the access of someone who no longer has access."
        );
    }

    #[test]
    fn days_are_utc_calendar_days() {
        assert_eq!(day(0), "Jan 1, 1970");
        assert_eq!(day(951_782_400), "Feb 29, 2000");
        assert_eq!(day(1_765_497_600), "Dec 12, 2025");
        assert_eq!(day(1_797_033_600 + 86_399), "Dec 12, 2026");
        assert_eq!(day(4_102_444_800), "Jan 1, 2100");
    }

    #[test]
    fn actions_are_tagged_json_and_refuse_extra_fields() {
        let approve = Action::Approve {
            sub: "auth0|a".into(),
            relation: "domain_expert".into(),
        };
        let json = serde_json::to_string(&approve).unwrap();
        assert_eq!(
            json,
            r#"{"action":"approve","sub":"auth0|a","relation":"domain_expert"}"#
        );
        assert_eq!(serde_json::from_str::<Action>(&json).unwrap(), approve);
        // An email from the page is never accepted: it comes from the request.
        assert!(
            serde_json::from_str::<Action>(
                r#"{"action":"approve","sub":"a","relation":"r","email":"x@y"}"#
            )
            .is_err()
        );
        assert!(serde_json::from_str::<Action>(r#"{"action":"make_admin","sub":"a"}"#).is_err());
    }

    #[test]
    fn a_level_the_file_dropped_shows_its_relation() {
        let page = AccessPage {
            levels: vec![LevelView {
                relation: "domain_expert".into(),
                name: "Domain expert".into(),
                description: String::new(),
            }],
            requests: vec![],
            people: vec![],
            history: vec![],
        };
        assert_eq!(page.level_name("domain_expert"), "Domain expert");
        assert_eq!(page.level_name("old_level"), "old_level");
    }
}
