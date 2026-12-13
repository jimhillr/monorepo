//! What a nickname, an avatar, a device name, a code and the adult
//! question's answer must be before the Worker uses them. Each check
//! answers the sentence the app shows when it fails.

use sha2::{Digest, Sha256};

/// The pictures a learner taps to start. Names only; Blue Eel draws them.
pub const AVATARS: &[&str] = &[
    "eel", "otter", "owl", "fox", "turtle", "bee", "cat", "dog", "frog", "whale",
];

/// The letters and digits a code uses: no 0, 1, I or O to misread.
const CODE_ALPHABET: &[u8; 32] = b"23456789ABCDEFGHJKLMNPQRSTUVWXYZ";

/// How many characters a code has.
pub const CODE_LENGTH: usize = 10;

/// What the adult question says when the answer doesn't confirm an adult.
/// The same words for every such answer, so it hints at nothing.
pub const NOT_CONFIRMED: &str =
    "we couldn't confirm you're an adult, so you can't use this part of the app";

/// A nickname as typed, trimmed: 1 to 24 letters, spaces, hyphens or
/// apostrophes. The app suggests not using a full name.
///
/// # Errors
///
/// The sentence the app shows.
pub fn nickname(typed: &str) -> Result<String, &'static str> {
    let name = typed.trim();
    let count = name.chars().count();
    if (1..=24).contains(&count)
        && name
            .chars()
            .all(|c| c.is_alphabetic() || matches!(c, ' ' | '-' | '\''))
    {
        Ok(name.to_owned())
    } else {
        Err("a nickname is 1 to 24 letters; a first name or a made-up name is best")
    }
}

/// One of [`AVATARS`].
///
/// # Errors
///
/// The sentence the app shows.
pub fn avatar(name: &str) -> Result<&'static str, &'static str> {
    AVATARS
        .iter()
        .find(|&&a| a == name)
        .copied()
        .ok_or("pick one of Blue Eel's pictures")
}

/// A device name as typed, trimmed: 1 to 32 letters, digits, spaces,
/// hyphens or apostrophes.
///
/// # Errors
///
/// The sentence the app shows.
pub fn device_name(typed: &str) -> Result<String, &'static str> {
    let name = typed.trim();
    let count = name.chars().count();
    if (1..=32).contains(&count)
        && name
            .chars()
            .all(|c| c.is_alphanumeric() || matches!(c, ' ' | '-' | '\''))
    {
        Ok(name.to_owned())
    } else {
        Err("name the device in up to 32 letters, like Kitchen tablet")
    }
}

/// A code from `random` (at least [`CODE_LENGTH`] bytes).
#[must_use]
pub fn make_code(random: &[u8]) -> String {
    random
        .iter()
        .take(CODE_LENGTH)
        .map(|b| char::from(CODE_ALPHABET[usize::from(b % 32)]))
        .collect()
}

/// A code as typed: upper case, spaces and hyphens dropped, if it can be
/// one.
#[must_use]
pub fn typed_code(typed: &str) -> Option<String> {
    let code: String = typed
        .chars()
        .filter(|c| !matches!(c, ' ' | '-'))
        .map(|c| c.to_ascii_uppercase())
        .collect();
    (code.len() == CODE_LENGTH && code.bytes().all(|b| CODE_ALPHABET.contains(&b))).then_some(code)
}

/// A random learner ID from `random` (16 bytes used), in hex.
#[must_use]
pub fn learner_id(random: &[u8]) -> String {
    hex(&random[..random.len().min(16)])
}

/// The SHA-256 of `text`, in hex: how codes are kept.
#[must_use]
pub fn hash(text: &str) -> String {
    hex(&Sha256::digest(text.as_bytes()))
}

fn hex(bytes: &[u8]) -> String {
    use std::fmt::Write;
    bytes.iter().fold(String::new(), |mut out, b| {
        let _ = write!(out, "{b:02x}");
        out
    })
}

/// What the adult question's answer means.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Answer {
    /// 19 or more years before this year: an adult whatever their birthday.
    Adult,
    /// Under 18 for sure: blocked from every adult role.
    Child,
    /// 18 years before this year (they may be 17), or not a year at all:
    /// not confirmed, nothing kept, and they can answer again.
    Unsure,
}

/// The adult question (decision 0006 item 2): `birth_year` at `now`
/// (seconds since the Unix epoch). Only a year at least 19 years back
/// confirms an adult, so a 17-year-old born late in the year never passes.
#[must_use]
pub fn answer(birth_year: u16, now: u64) -> Answer {
    let this_year = year(now);
    if birth_year < 1900 || i64::from(birth_year) > this_year {
        return Answer::Unsure;
    }
    match this_year - i64::from(birth_year) {
        19.. => Answer::Adult,
        18 => Answer::Unsure,
        _ => Answer::Child,
    }
}

/// The calendar year (UTC) of `now`, seconds since the Unix epoch.
#[must_use]
pub fn year(now: u64) -> i64 {
    // Howard Hinnant's civil-from-days.
    let days = i64::try_from(now / 86_400).unwrap_or(i64::MAX / 2);
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    yoe + era * 400 + i64::from(month <= 2)
}
