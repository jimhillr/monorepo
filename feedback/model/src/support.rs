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

#[cfg(test)]
mod tests {
    use super::*;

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
}
