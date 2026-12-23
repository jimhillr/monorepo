//! Support requests and their replies (plan: "Support requests and the
//! private link"). A person asks without giving contact details; replies
//! show on a private link only they hold (FDBK-010).

use serde::{Deserialize, Serialize};

use crate::{Error, check};

/// The largest support request body a product's Worker accepts, in bytes.
pub const MAX_SUPPORT_BODY: usize = 8192;

/// The most characters in a question or a reply.
pub const MAX_QUESTION: usize = 2000;

const MAX_PRODUCT: usize = 32;
const MAX_BUILD: usize = 40;
const MAX_ID: usize = 64;

/// A question sent from the product's Ask for help form.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SupportRequest {
    pub product: String,
    pub build: String,
    pub page: String,
    /// One of the product's subjects.
    pub subject: String,
    pub question: String,
}

impl SupportRequest {
    /// Parses and checks a request body against the product's subjects.
    ///
    /// # Errors
    /// When the body is too big, isn't the form's JSON, has any other
    /// field, or a field breaks its rule.
    pub fn parse(body: &str, subjects: &[&str]) -> Result<Self, Error> {
        check::json::<Self>(body, MAX_SUPPORT_BODY)?.checked(subjects)
    }

    /// The same request with every field checked and the question
    /// scrubbed.
    ///
    /// # Errors
    /// When a field breaks its rule or the question is empty.
    pub fn checked(self, subjects: &[&str]) -> Result<Self, Error> {
        Ok(Self {
            product: check::name("product", &self.product, MAX_PRODUCT)?,
            build: check::name("build", &self.build, MAX_BUILD)?,
            page: check::page(&self.page)?,
            subject: check::one_of("subject", &self.subject, subjects)?,
            question: check::text("question", &self.question, MAX_QUESTION)?,
        })
    }

    /// The exact body to send, which is also what the preview shows.
    #[must_use]
    pub fn body(&self) -> String {
        serde_json::to_string(self).unwrap_or_default()
    }
}

/// Who wrote a reply on a support request.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum From {
    /// Whoever answers support for the product, in its management app.
    Staff,
    /// The person who asked, from the private link.
    User,
}

/// One reply on a support request.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SupportReply {
    /// The request's id.
    pub request: String,
    /// UTC, `YYYY-MM-DDTHH:MM:SSZ`.
    pub at: String,
    pub from: From,
    pub text: String,
}

impl SupportReply {
    /// The same reply with every field checked and the text scrubbed.
    ///
    /// # Errors
    /// When a field breaks its rule or the text is empty.
    pub fn checked(self) -> Result<Self, Error> {
        Ok(Self {
            request: check::name("request", &self.request, MAX_ID)?,
            at: check::utc("at", &self.at)?,
            from: self.from,
            text: check::text("text", &self.text, MAX_QUESTION)?,
        })
    }
}

/// How long an answered request stays open without a reply from the
/// person before it closes: 30 days, in milliseconds.
pub const CLOSE_AFTER_MS: i64 = 30 * DAY_MS;

/// How long a closed request is kept before it is deleted with its
/// replies: 12 months (365 days), in milliseconds.
pub const DELETE_AFTER_MS: i64 = 365 * DAY_MS;

const DAY_MS: i64 = 24 * 60 * 60 * 1000;

/// The length of a request id and of its secret: 16 random bytes as
/// lowercase hex.
pub const KEY_LEN: usize = 32;

/// Where a request stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum State {
    /// Waiting for an answer from whoever answers support.
    Open,
    /// Answered, waiting for the person; closes after [`CLOSE_AFTER_MS`].
    Answered,
    /// Closed: no more replies; deleted after [`DELETE_AFTER_MS`].
    Closed,
}

impl State {
    /// The value kept in the database.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            State::Open => "open",
            State::Answered => "answered",
            State::Closed => "closed",
        }
    }

    /// The state kept as `value`, if it is one.
    #[must_use]
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "open" => Some(State::Open),
            "answered" => Some(State::Answered),
            "closed" => Some(State::Closed),
            _ => None,
        }
    }

    /// What the private link says about it.
    #[must_use]
    pub fn words(self) -> &'static str {
        match self {
            State::Open => "Waiting for an answer.",
            State::Answered => {
                "Answered. Reply if you need more help; it closes after 30 days without a reply."
            }
            State::Closed => "Closed. Ask a new question if you need more help.",
        }
    }
}

/// What the Worker answers when a request is kept: its id and the secret
/// that, with it, makes the private link. Only a hash of the secret is
/// kept, so this is the only time anyone sees it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Created {
    pub id: String,
    pub secret: String,
}

impl Created {
    /// The private link's path and fragment, `/support/<id>#<secret>`.
    /// The secret stays in the fragment, so it never reaches a server log.
    #[must_use]
    pub fn link(&self) -> String {
        format!("/support/{}#{}", self.id, self.secret)
    }

    /// The id and secret in a private link (a path or a whole URL).
    #[must_use]
    pub fn from_link(link: &str) -> Option<Self> {
        let after = link.split_once("/support/")?.1;
        let (id, secret) = after.split_once('#')?;
        let created = Self {
            id: id.to_owned(),
            secret: secret.to_owned(),
        };
        created.is_well_formed().then_some(created)
    }

    /// Both are [`KEY_LEN`] lowercase hex characters.
    #[must_use]
    pub fn is_well_formed(&self) -> bool {
        is_key(&self.id) && is_key(&self.secret)
    }
}

/// Whether `value` is [`KEY_LEN`] lowercase hex characters.
#[must_use]
pub fn is_key(value: &str) -> bool {
    value.len() == KEY_LEN
        && value
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// The body that reads a request from its private link, or replies on it
/// when `text` is given. The secret goes in the body, never the URL.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LinkBody {
    pub id: String,
    pub secret: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
}

impl LinkBody {
    /// Parses and checks a body: a well-formed id and secret, and a
    /// scrubbed, non-empty `text` when there is one.
    ///
    /// # Errors
    /// When the body is too big, isn't the JSON, or a field breaks its
    /// rule.
    pub fn parse(body: &str) -> Result<Self, Error> {
        let parsed = check::json::<Self>(body, MAX_SUPPORT_BODY)?;
        if !is_key(&parsed.id) {
            return Err(Error::field("id", "a request id"));
        }
        if !is_key(&parsed.secret) {
            return Err(Error::field("secret", "the link's secret"));
        }
        let text = match parsed.text {
            Some(text) => Some(check::text("text", &text, MAX_QUESTION)?),
            None => None,
        };
        Ok(Self { text, ..parsed })
    }

    /// The exact body to send.
    #[must_use]
    pub fn body(&self) -> String {
        serde_json::to_string(self).unwrap_or_default()
    }
}

/// A request and every reply, as the private link shows it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SupportThread {
    pub id: String,
    pub subject: String,
    pub page: String,
    pub question: String,
    /// UTC, `YYYY-MM-DDTHH:MM:SSZ`.
    pub asked_at: String,
    pub state: State,
    pub replies: Vec<SupportReply>,
}

/// A time in milliseconds since 1970 as UTC `YYYY-MM-DDTHH:MM:SSZ`.
#[must_use]
pub fn utc_from_ms(ms: i64) -> String {
    let secs = ms.div_euclid(1000);
    let days = secs.div_euclid(86_400);
    let rest = secs.rem_euclid(86_400);
    // Howard Hinnant's days-to-civil.
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}Z",
        rest / 3600,
        rest % 3600 / 60,
        rest % 60
    )
}

/// The milliseconds since 1970 of a UTC `YYYY-MM-DDTHH:MM:SSZ`, or of the
/// start of a `YYYY-MM-DD`; `None` for anything else, such as a 30th of
/// February.
#[must_use]
pub fn ms_from_utc(value: &str) -> Option<i64> {
    let value = if value.len() == 10 {
        format!("{value}T00:00:00Z")
    } else {
        value.to_owned()
    };
    let value = check::utc("time", &value).ok()?;
    let part = |from: usize, to: usize| value.get(from..to)?.parse::<i64>().ok();
    let (year, month, day) = (part(0, 4)?, part(5, 7)?, part(8, 10)?);
    // Howard Hinnant's days-from-civil.
    let y = year - i64::from(month <= 2);
    let era = y.div_euclid(400);
    let yoe = y.rem_euclid(400);
    let mp = (month + 9) % 12;
    let doy = (153 * mp + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146_097 + doe - 719_468;
    let secs = days * 86_400 + part(11, 13)? * 3600 + part(14, 16)? * 60 + part(17, 19)?;
    let ms = secs * 1000;
    // A time that doesn't exist comes back as another one.
    (utc_from_ms(ms) == value).then_some(ms)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn times_go_both_ways() {
        for ms in [0, 951_782_400_000, 1_766_433_660_000, 4_107_542_399_000] {
            assert_eq!(ms_from_utc(&utc_from_ms(ms)), Some(ms));
        }
        assert_eq!(ms_from_utc("1970-01-02"), Some(86_400_000));
        for bad in [
            "",
            "yesterday",
            "2026-02-30",
            "2026-13-01",
            "2026-12-01T24:00:00Z",
            "2026-12-01T10:00:00+01:00",
        ] {
            assert_eq!(ms_from_utc(bad), None, "{bad}");
        }
    }

    const SUBJECTS: &[&str] = &["using", "account", "other"];

    #[test]
    fn a_request_keeps_its_subject_and_scrubbed_question() {
        let body = r#"{"product":"blue-eel","build":"b","page":"/help","subject":"using",
            "question":"How do I reset? Text me on +1 312 555 1234"}"#;
        let request = SupportRequest::parse(body, SUBJECTS).unwrap();
        assert_eq!(request.question, "How do I reset? Text me on [number]");
        assert_eq!(
            SupportRequest::parse(&request.body(), SUBJECTS).unwrap(),
            request
        );
    }

    #[test]
    fn requests_are_refused_when_wrong() {
        let refused = |body: &str| {
            SupportRequest::parse(body, SUBJECTS)
                .unwrap_err()
                .to_string()
        };
        assert!(
            refused(r#"{"product":"p","build":"b","page":"/","subject":"x","question":"q"}"#)
                .contains("subject")
        );
        assert!(
            refused(r#"{"product":"p","build":"b","page":"/","subject":"other","question":" "}"#)
                .contains("question")
        );
        assert!(refused(r#"{"product":"p","build":"b","page":"/","subject":"other","question":"q","email":"a@b.co"}"#).contains("unknown field"));
        let big = format!(
            r#"{{"product":"p","build":"b","page":"/","subject":"other","question":"{}"}}"#,
            "a".repeat(MAX_SUPPORT_BODY)
        );
        assert_eq!(
            SupportRequest::parse(&big, SUBJECTS),
            Err(Error::TooBig {
                max: MAX_SUPPORT_BODY
            })
        );
    }

    #[test]
    fn long_questions_are_cut() {
        let body = format!(
            r#"{{"product":"p","build":"b","page":"/","subject":"other","question":"{}"}}"#,
            "a".repeat(MAX_QUESTION + 100)
        );
        assert_eq!(
            SupportRequest::parse(&body, SUBJECTS)
                .unwrap()
                .question
                .len(),
            MAX_QUESTION
        );
    }

    #[test]
    fn replies_are_checked() {
        let reply = SupportReply {
            request: "r-01".into(),
            at: "2026-12-22T20:00:00Z".into(),
            from: From::Staff,
            text: "Open Settings, then Reset.".into(),
        };
        assert_eq!(reply.clone().checked().unwrap(), reply);
        let json = serde_json::to_string(&reply).unwrap();
        assert!(json.contains(r#""from":"staff""#));
        assert!(
            SupportReply {
                at: "now".into(),
                ..reply.clone()
            }
            .checked()
            .is_err()
        );
        assert!(
            SupportReply {
                text: String::new(),
                ..reply.clone()
            }
            .checked()
            .is_err()
        );
        assert!(
            SupportReply {
                request: "a/b".into(),
                ..reply
            }
            .checked()
            .is_err()
        );
    }

    #[test]
    fn private_links_carry_the_id_and_secret_in_the_fragment() {
        // Test keys, not secrets: a counting pattern and its reverse.
        let id: String = "0123456789abcdef".repeat(2);
        let created = Created {
            secret: id.chars().rev().collect(),
            id,
        };
        let link = created.link();
        assert_eq!(
            link,
            "/support/0123456789abcdef0123456789abcdef#fedcba9876543210fedcba9876543210"
        );
        assert_eq!(Created::from_link(&link), Some(created.clone()));
        assert_eq!(
            Created::from_link(&format!("https://blue-eel.jimhillr.com{link}")),
            Some(created)
        );
        assert_eq!(Created::from_link("/support/abc#def"), None);
        assert_eq!(
            Created::from_link("/support/0123456789abcdef0123456789abcdef"),
            None
        );
    }

    #[test]
    fn link_bodies_are_checked_and_scrubbed() {
        let id = "0123456789abcdef0123456789abcdef";
        let read = LinkBody::parse(&format!(r#"{{"id":"{id}","secret":"{id}"}}"#)).unwrap();
        assert_eq!(read.text, None);
        assert_eq!(LinkBody::parse(&read.body()).unwrap(), read);
        let reply = LinkBody::parse(&format!(
            r#"{{"id":"{id}","secret":"{id}","text":"Still stuck, me@example.com"}}"#
        ))
        .unwrap();
        assert_eq!(reply.text.as_deref(), Some("Still stuck, [email]"));
        assert!(LinkBody::parse(&format!(r#"{{"id":"{id}","secret":"x"}}"#)).is_err());
        assert!(
            LinkBody::parse(&format!(r#"{{"id":"{id}","secret":"{id}","text":" "}}"#)).is_err()
        );
        assert!(
            LinkBody::parse(&format!(r#"{{"id":"{id}","secret":"{id}","name":"Sam"}}"#)).is_err()
        );
    }

    #[test]
    fn states_round_trip() {
        for state in [State::Open, State::Answered, State::Closed] {
            assert_eq!(State::parse(state.as_str()), Some(state));
            assert_ne!(state.words(), "");
        }
        assert_eq!(State::parse("lost"), None);
    }

    #[test]
    fn times_are_utc() {
        assert_eq!(utc_from_ms(0), "1970-01-01T00:00:00Z");
        assert_eq!(utc_from_ms(1_766_433_600_000), "2025-12-22T20:00:00Z");
        assert_eq!(utc_from_ms(951_782_400_000), "2000-02-29T00:00:00Z");
        assert!(check::utc("at", &utc_from_ms(1_798_761_599_000)).is_ok());
    }
}
