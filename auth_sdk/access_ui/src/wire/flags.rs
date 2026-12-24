//! What the Flags and Personas pages and the management Worker send each
//! other ([`auth_sdk` decision 0007](../../../docs/decisions/0007-per-user-flags-and-personas.md)
//! items 1 and 5), the same way as the People and access page:
//!
//! - [`FLAGS_PATH`]: `GET` answers a [`FlagsPage`], `POST` takes a
//!   [`FlagAction`] and answers the page after it. Only the admin.
//! - [`PERSONAS_PATH`]: `GET` answers a [`PersonasPage`], `POST` takes a
//!   [`PersonaAction`] (always about the caller's own account) and answers
//!   the page after it. The admin and testers.
//!
//! Every sentence a person reads is worded here.

use serde::{Deserialize, Serialize};

use super::{HistoryLine, day};

/// The Flags page's route, on the app's own origin.
pub const FLAGS_PATH: &str = "/api/flags";

/// The Personas page's route (and the switcher's), on the app's own
/// origin.
pub const PERSONAS_PATH: &str = "/api/personas";

/// The Flags page's heading.
pub const FLAGS_TITLE: &str = "Flags";

/// The Personas page's heading.
pub const PERSONAS_TITLE: &str = "Personas";

/// The header a persona session's telemetry carries, so persona visits
/// never count in product numbers or money (decision 0007 item 5).
pub const SYNTHETIC_HEADER: &str = "x-jimhillr-synthetic";

/// How the Flags page names the admin among the people it lists.
pub const YOU_ADMIN: &str = "The admin";

/// A flag's state for everyone.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StateView {
    /// Everyone gets the default.
    Off,
    /// Everyone gets the flag's `on` choice.
    On,
    /// Only the people listed get anything but the default.
    Some,
}

impl StateView {
    /// What the page calls it.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::Off => "Off for everyone",
            Self::On => "On for everyone",
            Self::Some => "Only the people listed",
        }
    }

    /// All three, in the order the picker lists them.
    pub const ALL: [StateView; 3] = [Self::Off, Self::Some, Self::On];

    /// Its word on the wire and in the store.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Off => "off",
            Self::On => "on",
            Self::Some => "some",
        }
    }

    /// The state a word names, if any.
    #[must_use]
    pub fn parse(word: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|s| s.as_str() == word)
    }
}

/// One person's own choice for one flag.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SettingView {
    /// Their account ID, which the page sends back to clear it.
    pub sub: String,
    /// Their email, [`YOU_ADMIN`], or [`GONE`](super::GONE).
    pub who: String,
    pub choice: String,
    /// When it ends by itself, in seconds since the Unix epoch.
    pub ends_at: Option<u64>,
    /// Why, as the admin wrote it.
    pub why: String,
}

/// One declared flag, with its state and the people with their own setting.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FlagView {
    /// The flag's key, such as `sponsor`.
    pub key: String,
    /// One sentence, from the app's `flags.toml`.
    pub description: String,
    /// Every choice, the default first as `flags.toml` lists them.
    pub choices: Vec<String>,
    pub default: String,
    /// The choice "on for everyone" gives.
    pub on: String,
    /// What must happen before it can be on for everyone, if anything.
    #[serde(default)]
    pub people_only: Option<String>,
    pub state: StateView,
    /// The people with their own setting, which wins over the state.
    pub people: Vec<SettingView>,
}

/// Someone the admin can pick to give their own setting: the admin and
/// everyone with a level. Nobody is picked by a typed ID.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PersonOption {
    pub sub: String,
    /// Their email, or [`YOU_ADMIN`].
    pub who: String,
}

/// Everything the Flags page shows.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FlagsPage {
    /// The flags, in the order `flags.toml` lists them.
    pub flags: Vec<FlagView>,
    /// Who can be picked for their own setting.
    pub people: Vec<PersonOption>,
    /// Changes to flags and personas, newest first.
    pub history: Vec<HistoryLine>,
}

/// What the admin did on the Flags page. Every change needs a reason.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "action", rename_all = "snake_case", deny_unknown_fields)]
pub enum FlagAction {
    /// Sets a flag's state for everyone.
    SetState {
        flag: String,
        state: StateView,
        why: String,
    },
    /// Gives one person (picked from [`FlagsPage::people`]) their own
    /// choice, until `ends_at` if given.
    SetFor {
        sub: String,
        flag: String,
        choice: String,
        why: String,
        ends_at: Option<u64>,
    },
    /// Clears one person's own choice, so the state for everyone applies.
    ClearFor {
        sub: String,
        flag: String,
        why: String,
    },
}

/// One persona the app declares.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PersonaView {
    pub key: String,
    /// Such as "New fan".
    pub name: String,
    pub description: String,
    /// The name of the level it views as, if any.
    pub level: Option<String>,
    /// What its sample data is, if it runs on some.
    pub sample: Option<String>,
    /// The flag choices it turns on, as `(flag, choice)`.
    pub flags: Vec<(String, String)>,
}

/// The caller's own persona, while one is on.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ActiveView {
    pub key: String,
    pub name: String,
    /// When it ends by itself, in seconds since the Unix epoch.
    pub expires_at: u64,
}

/// Everything the Personas page and the switcher show.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PersonasPage {
    /// The personas, in the order `personas.toml` lists them.
    pub personas: Vec<PersonaView>,
    /// The caller's own persona, if one is on.
    pub active: Option<ActiveView>,
}

/// What the caller did on the Personas page or the switcher. There is no
/// field for whom: it is always the caller's own account.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "action", rename_all = "snake_case", deny_unknown_fields)]
pub enum PersonaAction {
    /// Turns `persona` on, for 8 hours or until stopped.
    Start { persona: String },
    /// Turns the caller's persona off.
    Stop,
}

/// The persona banner's words while `name` is on, ending at `expires_at`.
#[must_use]
pub fn banner_text(name: &str, expires_at: u64) -> String {
    format!(
        "You're seeing this app as {name}. Only you see it this way, until {} UTC or until you stop.",
        clock(expires_at)
    )
}

/// One flag or persona history row in plain words. `sub` is
/// [`EVERYONE`] for a state, and `flag` is [`PERSONA_FLAG`] for a persona.
#[must_use]
pub fn flag_history_text(
    actor: &str,
    person: &str,
    flag: &str,
    before: Option<&str>,
    after: Option<&str>,
    everyone: bool,
) -> String {
    if flag == PERSONA_FLAG {
        return match (before, after) {
            (_, Some(persona)) => {
                format!("{actor} turned the {persona} persona on for themselves.")
            }
            (Some(persona), None) => format!("{actor} stopped the {persona} persona."),
            (None, None) => format!("{actor} changed their persona."),
        };
    }
    if everyone {
        return match after.and_then(StateView::parse) {
            Some(StateView::On) => format!("{actor} turned the {flag} flag on for everyone."),
            Some(StateView::Off) => format!("{actor} turned the {flag} flag off for everyone."),
            Some(StateView::Some) => {
                format!("{actor} set the {flag} flag to only the people listed.")
            }
            None => format!("{actor} changed the {flag} flag for everyone."),
        };
    }
    match after {
        Some(choice) => format!("{actor} set the {flag} flag to {choice} for {person}."),
        None => format!("{actor} cleared {person}'s own setting for the {flag} flag."),
    }
}

/// The flag column of a history row about a persona.
pub const PERSONA_FLAG: &str = "@persona";

/// The `sub` of a history row about the state for everyone.
pub const EVERYONE: &str = "*";

/// `at` (seconds since the Unix epoch) as a day and time in UTC, such as
/// "Dec 12, 2026 14:05".
#[must_use]
pub fn clock(at: u64) -> String {
    let secs = at % 86_400;
    format!("{} {:02}:{:02}", day(at), secs / 3600, secs % 3600 / 60)
}

/// The end of the day `date` names (`YYYY-MM-DD`, as a date input gives
/// it) in UTC, in seconds since the Unix epoch, or `None` for anything
/// else. A setting "until Dec 20" lasts through Dec 20.
#[must_use]
pub fn parse_day(date: &str) -> Option<u64> {
    let mut parts = date.trim().splitn(3, '-');
    let y: u64 = parts.next()?.parse().ok()?;
    let m: u64 = parts.next()?.parse().ok()?;
    let d: u64 = parts.next()?.parse().ok()?;
    if !(1970..=9999).contains(&y) || !(1..=12).contains(&m) || !(1..=31).contains(&d) {
        return None;
    }
    // Howard Hinnant's days-from-civil.
    let (y, m) = if m <= 2 { (y - 1, m + 9) } else { (y, m - 3) };
    let era = y / 400;
    let yoe = y % 400;
    let doy = (153 * m + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = (era * 146_097 + doe).checked_sub(719_468)?;
    Some((days + 1) * 86_400)
}

/// What a person's own setting says about when it ends.
#[must_use]
pub fn ends_text(ends_at: Option<u64>) -> String {
    match ends_at {
        Some(at) => format!("until {}", day(at)),
        None => "with no end date".to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn auth_006_flag_history_reads_as_plain_words() {
        let t = |flag, before, after, everyone| {
            flag_history_text(
                "The admin",
                "ann@example.com",
                flag,
                before,
                after,
                everyone,
            )
        };
        assert_eq!(
            t("sponsor", None, Some("on"), true),
            "The admin turned the sponsor flag on for everyone."
        );
        assert_eq!(
            t("sponsor", Some("on"), Some("some"), true),
            "The admin set the sponsor flag to only the people listed."
        );
        assert_eq!(
            t("theme", None, Some("bright"), false),
            "The admin set the theme flag to bright for ann@example.com."
        );
        assert_eq!(
            t("theme", Some("bright"), None, false),
            "The admin cleared ann@example.com's own setting for the theme flag."
        );
        assert_eq!(
            t(PERSONA_FLAG, None, Some("New fan"), false),
            "The admin turned the New fan persona on for themselves."
        );
        assert_eq!(
            t(PERSONA_FLAG, Some("New fan"), None, false),
            "The admin stopped the New fan persona."
        );
    }

    #[test]
    fn actions_are_tagged_json_and_refuse_extra_fields() {
        let start = PersonaAction::Start {
            persona: "new_fan".into(),
        };
        let json = serde_json::to_string(&start).unwrap();
        assert_eq!(json, r#"{"action":"start","persona":"new_fan"}"#);
        assert_eq!(
            serde_json::from_str::<PersonaAction>(r#"{"action":"stop"}"#).unwrap(),
            PersonaAction::Stop
        );
        // Nobody turns a persona on for someone else: there is no field for it.
        assert!(
            serde_json::from_str::<PersonaAction>(
                r#"{"action":"start","persona":"new_fan","sub":"auth0|ann"}"#
            )
            .is_err()
        );
        let set = FlagAction::SetState {
            flag: "sponsor".into(),
            state: StateView::Some,
            why: "trying it".into(),
        };
        let json = serde_json::to_string(&set).unwrap();
        assert_eq!(
            json,
            r#"{"action":"set_state","flag":"sponsor","state":"some","why":"trying it"}"#
        );
        assert_eq!(serde_json::from_str::<FlagAction>(&json).unwrap(), set);
        assert!(serde_json::from_str::<FlagAction>(r#"{"action":"make_admin"}"#).is_err());
    }

    #[test]
    fn the_banner_says_whose_view_and_until_when() {
        assert_eq!(
            banner_text("New fan", 1_797_033_600 + 14 * 3600 + 5 * 60),
            "You're seeing this app as New fan. Only you see it this way, until Dec 12, 2026 14:05 UTC or until you stop."
        );
        assert_eq!(parse_day("2026-12-12"), Some(1_797_033_600 + 86_400));
        assert_eq!(parse_day("2000-02-29"), Some(951_782_400 + 86_400));
        assert_eq!(parse_day("soon"), None);
        assert_eq!(parse_day("2026-13-01"), None);
        assert_eq!(ends_text(None), "with no end date");
        assert_eq!(ends_text(Some(1_797_033_600)), "until Dec 12, 2026");
        for state in StateView::ALL {
            assert_eq!(StateView::parse(state.as_str()), Some(state));
        }
    }
}
