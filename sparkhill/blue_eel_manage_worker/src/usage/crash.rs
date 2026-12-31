//! A crash report: which page of a signed-in adult's broke, where in Blue
//! Eel's own code, and which version. What the error said is never sent or
//! accepted, because it could quote something typed; neither is an ID, a
//! token or an address. Every field is one of a few fixed shapes, so words
//! can't pass through it.

use serde::{Deserialize, Serialize};

/// The names a page may have: the first word of its address, `home` for the
/// start page and `other` for an address Blue Eel doesn't have. A test
/// in the app (`../../../blue_eel/src/usage.rs`) finds each of its routes
/// here.
pub const PAGES: [&str; 41] = [
    "home",
    "other",
    "letter",
    "word",
    "capital",
    "congratulations",
    "experts",
    "admin",
    "flags",
    "usage",
    "agent-access",
    "support-inbox",
    "feedback-inbox",
    "start-here",
    "questions",
    "shared-learners",
    "tracings",
    "feedback",
    "lettering",
    "contact-sheets",
    "setup-links",
    "practice-lab",
    "settings",
    "sign-in",
    "create-account",
    "welcome",
    "personas",
    "session",
    "learners",
    "data",
    "account",
    "students",
    "sharing",
    "grown-ups",
    "join",
    "help",
    "privacy",
    "send-feedback",
    "ask",
    "money",
    // A private link's page, whose ID and secret are never sent.
    "support",
];
/// The kinds of JavaScript error a report may name.
pub const ERRORS: [&str; 8] = [
    "Error",
    "EvalError",
    "RangeError",
    "ReferenceError",
    "RuntimeError",
    "SyntaxError",
    "TypeError",
    "URIError",
];
/// The longest place, in bytes.
const MAX_PLACE: usize = 120;
/// How many days of crashes are kept.
pub const KEEP_DAYS: u64 = 90;
/// Different crashes kept of one day: past it a new one isn't, so a script
/// can't fill the store.
pub const KINDS_PER_DAY: usize = 20;
/// Reports counted in a day, each one row written.
pub const REPORTS_PER_DAY: u32 = 500;

/// What a page sends.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Crash {
    /// One of [`PAGES`].
    pub page: String,
    /// `src/state.rs:120`, a line of Blue Eel's code or a library's, or
    /// `js:TypeError`, one of [`ERRORS`].
    pub place: String,
    /// Blue Eel's version, `0.1.0`.
    pub version: String,
}

impl Crash {
    /// The report in `body`, or `None` when any of it isn't exactly the
    /// shape above.
    #[must_use]
    pub fn read(body: &str) -> Option<Self> {
        let crash: Self = serde_json::from_str(body).ok()?;
        let page = PAGES.contains(&crash.page.as_str());
        (page && is_place(&crash.place) && is_version(&crash.version)).then_some(crash)
    }
}

fn is_place(place: &str) -> bool {
    if let Some(error) = place.strip_prefix("js:") {
        return ERRORS.contains(&error);
    }
    let Some((file, line)) = place.rsplit_once(':') else {
        return false;
    };
    place.len() <= MAX_PLACE
        && file.strip_suffix(".rs").is_some_and(|name| {
            !name.is_empty()
                && name
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"_-./".contains(&b))
        })
        && (1..=6).contains(&line.len())
        && line.bytes().all(|b| b.is_ascii_digit())
}

fn is_version(version: &str) -> bool {
    let parts: Vec<&str> = version.split('.').collect();
    parts.len() == 3
        && parts
            .iter()
            .all(|p| (1..=4).contains(&p.len()) && p.bytes().all(|b| b.is_ascii_digit()))
}

/// One crash on one day, and how often it happened.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Kept {
    /// Days since 1970-01-01, UTC.
    pub day: u64,
    pub crash: Crash,
    pub times: u32,
}

/// Counts `crash` on `day`, dropping days past [`KEEP_DAYS`]. Answers
/// whether there is anything to store.
pub fn keep(kept: &mut Vec<Kept>, crash: Crash, day: u64) -> bool {
    let of_day = || kept.iter().filter(|k| k.day == day);
    let reports: u32 = of_day().map(|k| k.times).sum();
    if reports >= REPORTS_PER_DAY {
        return false;
    }
    let kinds = of_day().count();
    if let Some(same) = kept.iter_mut().find(|k| k.day == day && k.crash == crash) {
        same.times += 1;
    } else if kinds < KINDS_PER_DAY {
        kept.push(Kept {
            day,
            crash,
            times: 1,
        });
    } else {
        return false;
    }
    drop_old(kept, day);
    true
}

/// Drops what is older than [`KEEP_DAYS`], and says whether anything was.
pub fn drop_old(kept: &mut Vec<Kept>, day: u64) -> bool {
    let before = kept.len();
    kept.retain(|k| k.day + KEEP_DAYS > day);
    kept.len() != before
}
