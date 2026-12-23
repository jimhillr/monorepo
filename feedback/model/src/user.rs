//! What a person sends from a product: the feedback form and one-tap
//! votes. Each is checked so only what they typed or picked is kept
//! (FDBK-003), and serializes to the exact body the widget previews and
//! sends (FDBK-002).

use serde::{Deserialize, Serialize};

use crate::{Error, check};

/// The largest feedback or vote body a product's Worker accepts, in bytes.
pub const MAX_FEEDBACK_BODY: usize = 4096;

/// The most characters kept from a feedback note.
pub const MAX_NOTE: usize = 500;

/// The most characters kept from a vote's note ("Disagree? Tell us why").
pub const MAX_VOTE_NOTE: usize = 200;

const MAX_PRODUCT: usize = 32;
const MAX_BUILD: usize = 40;
const MAX_ITEM: usize = 64;
const MAX_VARIANT: usize = 16;

/// The feedback form: what it is about, an optional 1 to 5 rating and an
/// optional note, and, when the form sits beside something the page
/// showed, that thing ([`About`]). Nothing else: no id, cookie, screenshot
/// or page content.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UserFeedback {
    /// The product's own name, such as `blue-eel`.
    pub product: String,
    /// The build the person is running, from its `jimhillr-build` tag.
    pub build: String,
    /// The page's path, without query string or fragment.
    pub page: String,
    /// One of the product's topics ("What is it about?").
    pub topic: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rating: Option<u8>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    /// What the page showed that this feedback is about, such as a Bear
    /// Down game and its verdict. Set by the page, never typed, and shown
    /// in the preview like every other field (FDBK-002).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub about: Option<About>,
}

/// What the page showed beside the form: an item, what the page said about
/// it and, when the product runs an A/B test, which variant said it. Short
/// codes only, so no free text or page content rides along (FDBK-003).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct About {
    /// What was shown, such as a game id (`2026_12_PHI_DAL`).
    pub item: String,
    /// What the page said about it, as a code (`doesnt_matter`, `KC`).
    pub shown: String,
    /// The A/B variant that showed it (`a` or `b`), if the product runs a
    /// test.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub variant: Option<String>,
}

impl About {
    /// The same, with every field checked.
    ///
    /// # Errors
    /// When a field isn't a short code.
    pub fn checked(self) -> Result<Self, Error> {
        Ok(Self {
            item: check::name("about.item", &self.item, MAX_ITEM)?,
            shown: check::name("about.shown", &self.shown, MAX_ITEM)?,
            variant: self
                .variant
                .map(|v| check::name("about.variant", &v, MAX_VARIANT))
                .transpose()?,
        })
    }
}

impl UserFeedback {
    /// Parses and checks a request body against the product's topics.
    ///
    /// # Errors
    /// When the body is too big, isn't the form's JSON, has any other
    /// field, or a field breaks its rule.
    pub fn parse(body: &str, topics: &[&str]) -> Result<Self, Error> {
        check::json::<Self>(body, MAX_FEEDBACK_BODY)?.checked(topics)
    }

    /// The same feedback with every field checked and the note scrubbed.
    ///
    /// # Errors
    /// When a field breaks its rule.
    pub fn checked(self, topics: &[&str]) -> Result<Self, Error> {
        if let Some(rating) = self.rating
            && !(1..=5).contains(&rating)
        {
            return Err(Error::field("rating", "1 to 5"));
        }
        Ok(Self {
            product: check::name("product", &self.product, MAX_PRODUCT)?,
            build: check::name("build", &self.build, MAX_BUILD)?,
            page: check::page(&self.page)?,
            topic: check::one_of("topic", &self.topic, topics)?,
            rating: self.rating,
            note: check::note(self.note.as_deref(), MAX_NOTE),
            about: self.about.map(About::checked).transpose()?,
        })
    }

    /// The exact body to send, which is also what the preview shows.
    #[must_use]
    pub fn body(&self) -> String {
        serde_json::to_string(self).unwrap_or_default()
    }
}

/// A one-tap vote on something the product showed, such as a Bear Down
/// verdict (Yes, No, Confusing), with an optional short note.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Vote {
    pub product: String,
    pub build: String,
    pub page: String,
    /// What was voted on, such as a game id.
    pub item: String,
    /// One of the product's choices.
    pub choice: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

impl Vote {
    /// Parses and checks a request body against the product's choices.
    ///
    /// # Errors
    /// As [`UserFeedback::parse`].
    pub fn parse(body: &str, choices: &[&str]) -> Result<Self, Error> {
        check::json::<Self>(body, MAX_FEEDBACK_BODY)?.checked(choices)
    }

    /// The same vote with every field checked and the note scrubbed.
    ///
    /// # Errors
    /// When a field breaks its rule.
    pub fn checked(self, choices: &[&str]) -> Result<Self, Error> {
        Ok(Self {
            product: check::name("product", &self.product, MAX_PRODUCT)?,
            build: check::name("build", &self.build, MAX_BUILD)?,
            page: check::page(&self.page)?,
            item: check::name("item", &self.item, MAX_ITEM)?,
            choice: check::one_of("choice", &self.choice, choices)?,
            note: check::note(self.note.as_deref(), MAX_VOTE_NOTE),
        })
    }

    /// The exact body to send, which is also what the preview shows.
    #[must_use]
    pub fn body(&self) -> String {
        serde_json::to_string(self).unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TOPICS: &[&str] = &["letter", "checking", "settings", "other"];
    const CHOICES: &[&str] = &["yes", "no", "confusing"];

    #[test]
    fn feedback_keeps_only_what_the_person_picked_and_typed() {
        let body = r#"{"product":"blue-eel","build":"abc1234","page":"/letters/a?learner=Sam",
            "topic":"letter","rating":4,"note":"The a is hard. Mail me at mom@example.com"}"#;
        let feedback = UserFeedback::parse(body, TOPICS).unwrap();
        assert_eq!(feedback.page, "/letters/a");
        assert_eq!(feedback.rating, Some(4));
        assert_eq!(
            feedback.note.as_deref(),
            Some("The a is hard. Mail me at [email]")
        );
    }

    #[test]
    fn feedback_with_any_other_field_is_refused() {
        // FDBK-003: no id, cookie, storage value, screenshot or error text.
        for extra in [r#""id":"u1""#, r#""screenshot":"x""#, r#""errors":[]"#] {
            let body =
                format!(r#"{{"product":"p","build":"b","page":"/","topic":"other",{extra}}}"#);
            assert!(
                matches!(UserFeedback::parse(&body, TOPICS), Err(Error::Json(_))),
                "{body}"
            );
        }
    }

    #[test]
    fn feedback_fields_are_checked() {
        let with = |field: &str| {
            format!(r#"{{"product":"p","build":"b","page":"/","topic":"other",{field}}}"#)
        };
        let refused = |body: &str| UserFeedback::parse(body, TOPICS).unwrap_err().to_string();
        assert!(refused(&with(r#""rating":0"#)).contains("rating"));
        assert!(refused(&with(r#""rating":6"#)).contains("rating"));
        assert!(
            refused(r#"{"product":"p","build":"b","page":"/","topic":"cats"}"#).contains("topic")
        );
        assert!(
            refused(r#"{"product":"p q","build":"b","page":"/","topic":"other"}"#)
                .contains("product")
        );
        assert!(
            refused(r#"{"product":"p","build":"b","page":"x","topic":"other"}"#).contains("page")
        );
        let big = with(&format!(r#""note":"{}""#, "a".repeat(MAX_FEEDBACK_BODY)));
        assert_eq!(
            UserFeedback::parse(&big, TOPICS),
            Err(Error::TooBig {
                max: MAX_FEEDBACK_BODY
            })
        );
    }

    #[test]
    fn the_body_is_the_preview_and_parses_back_the_same() {
        // FDBK-002: what the widget shows is what it sends.
        let feedback = UserFeedback {
            product: "blue-eel".into(),
            build: "abc1234".into(),
            page: "/".into(),
            topic: "settings".into(),
            rating: None,
            note: Some("Too bright".into()),
            about: None,
        };
        let body = feedback.body();
        assert_eq!(
            body,
            r#"{"product":"blue-eel","build":"abc1234","page":"/","topic":"settings","note":"Too bright"}"#
        );
        assert_eq!(UserFeedback::parse(&body, TOPICS).unwrap(), feedback);
    }

    #[test]
    fn feedback_can_say_what_the_page_showed() {
        // A Bear Down fan disagreeing with a verdict: the game, the verdict
        // shown and the A/B arm ride in `about`, and nothing else does.
        let body = r#"{"product":"bear-down","build":"b","page":"/","topic":"other","note":"It mattered",
            "about":{"item":"2026_12_PHI_DAL","shown":"doesnt_matter","variant":"a"}}"#;
        let feedback = UserFeedback::parse(body, TOPICS).unwrap();
        let about = feedback.about.clone().unwrap();
        assert_eq!(about.item, "2026_12_PHI_DAL");
        assert_eq!(about.shown, "doesnt_matter");
        assert_eq!(about.variant.as_deref(), Some("a"));
        assert_eq!(
            UserFeedback::parse(&feedback.body(), TOPICS).unwrap(),
            feedback
        );
        assert!(feedback.body().ends_with(
            r#""about":{"item":"2026_12_PHI_DAL","shown":"doesnt_matter","variant":"a"}}"#
        ));
    }

    #[test]
    fn what_the_page_showed_is_short_codes_only() {
        let with = |about: &str| {
            format!(r#"{{"product":"p","build":"b","page":"/","topic":"other","about":{about}}}"#)
        };
        let refused = |body: &str| UserFeedback::parse(body, TOPICS).unwrap_err().to_string();
        assert!(refused(&with(r#"{"item":"a game","shown":"x"}"#)).contains("about.item"));
        assert!(refused(&with(r#"{"item":"g","shown":"me@example.com"}"#)).contains("about.shown"));
        assert!(
            refused(&with(
                r#"{"item":"g","shown":"x","variant":"a much too long variant"}"#
            ))
            .contains("about.variant")
        );
        // No other field rides along inside it either (FDBK-003).
        assert!(matches!(
            UserFeedback::parse(&with(r#"{"item":"g","shown":"x","id":"u1"}"#), TOPICS),
            Err(Error::Json(_))
        ));
    }

    #[test]
    fn empty_notes_are_left_out() {
        let body = r#"{"product":"p","build":"b","page":"/","topic":"other","note":"   "}"#;
        assert_eq!(UserFeedback::parse(body, TOPICS).unwrap().note, None);
    }

    #[test]
    fn votes_pick_one_of_the_products_choices() {
        let body = r#"{"product":"bear_down","build":"b","page":"/","item":"2026_14_CHI_GB",
            "choice":"no","note":"Call 312 555 1234 wrong pick"}"#;
        let vote = Vote::parse(body, CHOICES).unwrap();
        assert_eq!(vote.note.as_deref(), Some("Call [number] wrong pick"));
        assert_eq!(Vote::parse(&vote.body(), CHOICES).unwrap(), vote);
        let bad = r#"{"product":"bear_down","build":"b","page":"/","item":"g","choice":"maybe"}"#;
        assert!(
            Vote::parse(bad, CHOICES)
                .unwrap_err()
                .to_string()
                .contains("choice")
        );
        let long = format!(
            r#"{{"product":"bear_down","build":"b","page":"/","item":"g","choice":"no","note":"{}"}}"#,
            "a".repeat(300)
        );
        assert_eq!(
            Vote::parse(&long, CHOICES).unwrap().note.unwrap().len(),
            MAX_VOTE_NOTE
        );
    }
}
