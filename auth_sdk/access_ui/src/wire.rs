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

/// The route the "no access" page calls, on the app's own origin: `GET`
/// answers the caller's own [`MyRequest`], `POST` with an [`Ask`] asks for
/// access. Any signed-in person may call it; it never tells them about
/// anyone else.
pub const REQUEST_PATH: &str = "/api/access/request";

/// The route behind the owner's **Become an admin** button on the "no
/// access" page, on the app's own origin: `GET` answers the caller's
/// [`OwnerPage`], `POST` (no body) makes the owner an admin. Anyone signed
/// in may call it; only the owner's verified email gets a yes.
pub const OWNER_PATH: &str = "/api/access/owner";

/// The route behind **Show current email** on the page, on the app's own
/// origin: `POST` an [`EmailAsk`], answered with a [`CurrentEmail`]. Only
/// an admin may call it, and only about someone with a level. An app that
/// doesn't route it leaves the button out.
pub const EMAIL_PATH: &str = "/api/access/email";

/// The page's heading.
pub const TITLE: &str = "People and access";

/// How the page names whoever an entry in the history is about when they
/// no longer have a row (the history keeps account IDs, never emails).
pub const GONE: &str = "someone who no longer has access";

/// How the page names an admin who is set in the repo. An admin in the app
/// is named by their label, like everyone else.
pub const ADMIN: &str = "The admin";

/// The level the library adds for admins in the app. It is offered only
/// through **Make admin** ([`Action::MakeAdmin`]), never in a list of
/// levels.
pub const ADMIN_RELATION: &str = "admin";

/// The longest name or label, in characters: `auth_sdk_authz`'s
/// `access::MAX_NAME`, which the browser's half doesn't build.
pub const MAX_NAME: usize = 80;

/// What an admin reads after taking their own admin level away: the change
/// was made, and the page is no longer theirs to see.
pub const NO_LONGER_ADMIN: &str =
    "Done. You're no longer an admin of this app, so you can't see this page any more.";

pub mod account;
pub mod flags;
pub mod sign_in;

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
    /// What they typed for "What should they call you?", if anything. Not
    /// checked by anyone, unlike the email.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// From their sign-in, so the admin can tell who is asking. It goes
    /// with the request once it is answered.
    pub email: String,
    /// Seconds since the Unix epoch.
    pub requested_at: u64,
    /// What they wrote about themselves when they asked, when the app
    /// keeps a note (Blue Eel does, sparkhill decision 0008 item 7);
    /// empty otherwise. Shown as text, never as HTML.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub note: String,
}

/// Someone with a level.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PersonView {
    pub sub: String,
    /// What the admins call them. Never an email.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// Only from an app whose tables still keep emails, and only for someone
    /// with no label.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    /// Their level's relation.
    pub relation: String,
    /// When they first got access, in seconds since the Unix epoch.
    pub appointed_at: u64,
}

impl PersonView {
    /// Whether the page has a name for them.
    #[must_use]
    pub fn is_named(&self) -> bool {
        self.name().is_some()
    }

    /// What the page calls them: their label (or their email, in an app
    /// that still keeps it), or else their level and the day they got
    /// access.
    #[must_use]
    pub fn who(&self, level_name: &str) -> String {
        self.name().map_or_else(
            || format!("{level_name} (access since {})", day(self.appointed_at)),
            str::to_owned,
        )
    }

    fn name(&self) -> Option<&str> {
        let named = |name: &&str| !name.is_empty();
        let label = self.label.as_deref().filter(named);
        label.or_else(|| self.email.as_deref().filter(named))
    }
}

/// One change, already in plain words.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HistoryLine {
    pub id: u64,
    /// Seconds since the Unix epoch.
    pub at: u64,
    /// Such as "The admin gave Ana, school therapist the Domain expert level."
    pub text: String,
}

/// Everything the page shows.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct AccessPage {
    /// The levels, in the order `levels.toml` lists them, after `admin`
    /// when admins are in the app.
    pub levels: Vec<LevelView>,
    /// Requests waiting, oldest first.
    pub requests: Vec<RequestView>,
    /// People with a level, oldest first. An admin set in the repo is never
    /// one of them.
    pub people: Vec<PersonView>,
    /// The history, newest first.
    pub history: Vec<HistoryLine>,
    /// Whether admins are people in the app (decision 0006) rather than set
    /// in the repo.
    #[serde(default)]
    pub admins_in_app: bool,
    /// Whether the admin says what to call each person. False only in an
    /// app that still keeps their emails instead.
    #[serde(default)]
    pub labels: bool,
    /// Changes to who is an admin in the last 14 days, newest first.
    #[serde(default)]
    pub admin_changes: Vec<HistoryLine>,
    /// True, with nothing else on the page, right after an admin took their
    /// own admin level away: it worked, and the page isn't theirs to see.
    #[serde(default)]
    pub no_longer_admin: bool,
}

impl AccessPage {
    /// How many people are admins in the app.
    #[must_use]
    pub fn admin_count(&self) -> usize {
        self.people
            .iter()
            .filter(|p| p.relation == ADMIN_RELATION)
            .count()
    }

    /// The levels the page offers in a list: all but `admin`.
    #[must_use]
    pub fn choices(&self) -> Vec<LevelView> {
        let mut levels = self.levels.clone();
        levels.retain(|l| l.relation != ADMIN_RELATION);
        levels
    }

    /// What the page calls `person`.
    #[must_use]
    pub fn who(&self, person: &PersonView) -> String {
        person.who(self.level_name(&person.relation))
    }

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

/// What the admin did on the page. Approving needs a stored request, and
/// an email is never taken from the page.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "action", rename_all = "snake_case", deny_unknown_fields)]
pub enum Action {
    /// Give the person who asked the level `relation`, and call them
    /// `label` from now on.
    Approve {
        sub: String,
        relation: String,
        #[serde(default, skip_serializing_if = "String::is_empty")]
        label: String,
    },
    /// Turn a request down; they can ask again by signing in again.
    Decline { sub: String },
    /// Move someone to another level.
    ChangeLevel { sub: String, relation: String },
    /// Make someone with a level or a waiting request an admin, after the
    /// page asked "are you sure?". `admin` is refused in the other
    /// actions. `label` counts only for someone who asked: anyone else has
    /// theirs.
    MakeAdmin {
        sub: String,
        #[serde(default, skip_serializing_if = "String::is_empty")]
        label: String,
    },
    /// Call someone with a level `label` from now on; empty for nothing.
    SetLabel { sub: String, label: String },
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
            Action::MakeAdmin { .. } => "made them an admin",
            Action::SetLabel { .. } => "changed what they are called",
            Action::Remove { .. } => "removed their access",
        }
    }
}

/// What someone sends to ask for access. Their email comes from their
/// sign-in, never from here.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Ask {
    /// "What should they call you?"; may be empty.
    pub name: String,
}

/// What the "no access" page knows about the caller's own request.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MyRequest {
    /// When they last asked (seconds since the Unix epoch), while their
    /// request is waiting; `None` when they haven't, or it went (declined
    /// or more than 30 days old).
    pub requested_at: Option<u64>,
    /// The caller's own account ID, so the page can show it to them: it
    /// stays the same when their email changes.
    /// Empty from a Worker older than this field.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub account_id: String,
}

/// What the "no access" page knows about the caller being the app's owner
/// (decision 0006 item 7).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct OwnerPage {
    /// They signed in with the owner's verified email and aren't an admin.
    pub may_become_admin: bool,
}

/// The name of the admin's People and access tab, with how many people
/// are waiting, so the admin sees a request wherever they are in the app.
#[must_use]
pub fn people_tab(waiting: usize) -> String {
    match waiting {
        0 => TITLE.to_owned(),
        n => format!("{TITLE} ({n})"),
    }
}

/// The notice the admin sees in the app while anyone is asking for
/// access, or `None` when nobody is.
#[must_use]
pub fn waiting_text(waiting: usize) -> Option<String> {
    match waiting {
        0 => None,
        1 => Some(format!(
            "1 person is asking for access. Answer them on {TITLE}."
        )),
        n => Some(format!(
            "{n} people are asking for access. Answer them on {TITLE}."
        )),
    }
}

/// Whose email the admin wants to see. In the body, so the account ID isn't
/// in an address a log keeps.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EmailAsk {
    pub sub: String,
}

/// The email someone signs in with now, looked up for this answer only.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CurrentEmail {
    /// `None` when they have no confirmed one.
    pub email: Option<String>,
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

/// The history row of an app's first admin, who signed in with the
/// owner's email.
#[must_use]
pub fn first_admin_text(person: &str) -> String {
    format!("{person} became the first admin.")
}

/// The history row of an owner who made themselves an admin while the app
/// had others.
#[must_use]
pub fn owner_admin_text(person: &str) -> String {
    format!("{person} became an admin as the app's owner.")
}

/// The history row the break-glass steps write.
pub const BREAK_GLASS_TEXT: &str =
    "Every admin was removed with the emergency steps, so that a first admin could be made again.";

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
    fn auth_011_someone_is_called_by_their_label_or_their_level_and_day() {
        let person = |label: Option<&str>, email: Option<&str>| PersonView {
            sub: "auth0|ana".into(),
            label: label.map(str::to_owned),
            email: email.map(str::to_owned),
            relation: "domain_expert".into(),
            appointed_at: 1_797_033_600,
        };
        let unnamed = "Domain expert (access since Dec 12, 2026)";
        for (label, email, who) in [
            (Some("Ana, school therapist"), None, "Ana, school therapist"),
            (None, None, unnamed),
            (Some(""), Some(""), unnamed),
            // An app that still keeps emails.
            (None, Some("ana@example.com"), "ana@example.com"),
        ] {
            let person = person(label, email);
            assert_eq!(person.who("Domain expert"), who);
            assert_eq!(person.is_named(), who != unnamed);
        }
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
            label: String::new(),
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
        assert!(serde_json::from_str::<Action>(r#"{"action":"make_owner","sub":"a"}"#).is_err());
    }

    #[test]
    fn auth_005_the_admin_is_told_how_many_are_asking() {
        assert_eq!(people_tab(0), "People and access");
        assert_eq!(people_tab(2), "People and access (2)");
        assert_eq!(waiting_text(0), None);
        assert_eq!(
            waiting_text(1).as_deref(),
            Some("1 person is asking for access. Answer them on People and access.")
        );
        assert!(waiting_text(3).is_some_and(|t| t.starts_with("3 people are asking")));
    }

    #[test]
    fn an_answer_from_a_worker_with_a_sealed_admin_still_reads() {
        let old = r#"{"levels":[],"requests":[],"people":[],"history":[]}"#;
        let page: AccessPage = serde_json::from_str(old).unwrap();
        assert!(!page.admins_in_app);
        assert!(!page.labels);
        assert_eq!(page.admin_count(), 0);
    }

    #[test]
    fn my_request_is_plain_json() {
        let asked = MyRequest {
            requested_at: Some(5),
            account_id: "auth0|bob".into(),
        };
        assert_eq!(
            serde_json::to_string(&asked).unwrap(),
            r#"{"requested_at":5,"account_id":"auth0|bob"}"#
        );
        assert_eq!(
            serde_json::from_str::<MyRequest>(r#"{"requested_at":null}"#).unwrap(),
            MyRequest {
                requested_at: None,
                account_id: String::new(),
            },
            "an older Worker sends no account ID"
        );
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
            admins_in_app: false,
            labels: true,
            admin_changes: vec![],
            no_longer_admin: false,
        };
        assert_eq!(page.level_name("domain_expert"), "Domain expert");
        assert_eq!(page.level_name("old_level"), "old_level");
    }
}
