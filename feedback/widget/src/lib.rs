//! The feedback form with no UI framework
//! ([plan](../../../standards/docs/plans/2026-11-user-feedback.md#how-it-is-built)):
//! what the person picked and typed ([`Form`]), the exact body the preview
//! shows and Send sends ([`Form::preview`]), one send per 30 seconds
//! ([`Throttle`]) and the one request ([`send`]): same-origin in a
//! browser, and to the same path of the product's site in an app that
//! isn't one (`app`).
//!
//! [`support`] is the same for Ask for help and the private link that
//! shows the answer (FDBK-010).
//!
//! Nothing here runs on its own: no timer, no listener, no request until
//! the host calls [`send`] when the person presses Send (FDBK-001).

use feedback_model::{About, Error, UserFeedback};

#[cfg(not(target_arch = "wasm32"))]
pub mod app;
#[cfg(target_arch = "wasm32")]
mod browser;
mod sends;

#[cfg(not(target_arch = "wasm32"))]
pub use app::now_ms;
#[cfg(target_arch = "wasm32")]
pub use browser::{keep, link_in_page, now_ms, page_path, saved};
pub use sends::{ask, open, send};

pub mod support;

pub use support::{Ask, Asked, Helpdesk, Opened, Saved, SavedLink};

/// Where the form posts, on the page's own origin (FDBK-004). A product's
/// Worker mounts `feedback_worker` here.
pub const FEEDBACK_PATH: &str = "/api/feedback";

/// The shortest time between two sends from one page, in milliseconds.
pub const SEND_GAP_MS: f64 = 30_000.0;

/// One answer to "What is it about?": the value sent and the words shown.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Topic {
    pub id: String,
    pub label: String,
}

impl Topic {
    #[must_use]
    pub fn new(id: &str, label: &str) -> Self {
        Self {
            id: id.to_owned(),
            label: label.to_owned(),
        }
    }
}

/// What the host app tells the form about itself.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Product {
    /// The product's own name, such as `blue-eel`.
    pub name: String,
    /// The build the person runs, such as the commit the app was built
    /// from.
    pub build: String,
    /// The product's topics, in the order shown.
    pub topics: Vec<Topic>,
}

impl Product {
    /// The topic ids, as `feedback_model` checks them.
    #[must_use]
    pub fn topic_ids(&self) -> Vec<&str> {
        self.topics.iter().map(|t| t.id.as_str()).collect()
    }
}

/// What the person picked and typed, and nothing else.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Form {
    pub topic: Option<String>,
    pub rating: Option<u8>,
    pub note: String,
}

impl Form {
    /// An empty form for `product`, with its topic already picked when it
    /// has only one, so there is nothing to ask.
    #[must_use]
    pub fn for_product(product: &Product) -> Self {
        let topic = match product.topics.as_slice() {
            [only] => Some(only.id.clone()),
            _ => None,
        };
        Self {
            topic,
            ..Self::default()
        }
    }

    /// The feedback this form sends from `page`, checked and scrubbed the
    /// same way the Worker checks it.
    ///
    /// # Errors
    /// No topic picked yet, or a field the model refuses.
    pub fn feedback(&self, product: &Product, page: &str) -> Result<UserFeedback, Error> {
        self.feedback_on(product, page, None)
    }

    /// The same, beside something the page showed (`about`), which is sent
    /// and previewed with the rest.
    ///
    /// # Errors
    /// As [`Form::feedback`].
    pub fn feedback_on(
        &self,
        product: &Product,
        page: &str,
        about: Option<&About>,
    ) -> Result<UserFeedback, Error> {
        let topic = self.topic.clone().ok_or(Error::Field {
            field: "topic",
            rule: "picked".to_owned(),
        })?;
        let note = Some(self.note.clone()).filter(|n| !n.trim().is_empty());
        UserFeedback {
            product: product.name.clone(),
            build: product.build.clone(),
            page: page.to_owned(),
            topic,
            rating: self.rating,
            note,
            about: about.cloned(),
        }
        .checked(&product.topic_ids())
    }

    /// The exact body Send sends, which the preview shows (FDBK-002).
    /// Emails and phone numbers in the note are already replaced, so the
    /// person sees what is kept.
    ///
    /// # Errors
    /// As [`Form::feedback`].
    pub fn preview(&self, product: &Product, page: &str) -> Result<String, Error> {
        self.preview_on(product, page, None)
    }

    /// The exact body Send sends beside `about`.
    ///
    /// # Errors
    /// As [`Form::feedback`].
    pub fn preview_on(
        &self,
        product: &Product,
        page: &str,
        about: Option<&About>,
    ) -> Result<String, Error> {
        self.feedback_on(product, page, about).map(|f| f.body())
    }
}

/// One send per [`SEND_GAP_MS`] from a page.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Throttle {
    last_sent_ms: Option<f64>,
}

impl Throttle {
    /// Whole seconds left before the next send is allowed at `now_ms`, or
    /// `None` when it is allowed now.
    #[must_use]
    pub fn wait_secs(&self, now_ms: f64) -> Option<u64> {
        let last = self.last_sent_ms?;
        let left = last + SEND_GAP_MS - now_ms;
        // The gap is 30 seconds, so the cast never truncates a real value.
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        (left > 0.0).then(|| (left / 1000.0).ceil() as u64)
    }

    /// Notes a send at `now_ms`.
    pub fn sent(&mut self, now_ms: f64) {
        self.last_sent_ms = Some(now_ms);
    }
}

/// How a send ended, in words for the person.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Sent {
    /// Kept (202).
    Thanks,
    /// Not sent: the last send was under 30 seconds ago.
    TooSoon { wait_secs: u64 },
    /// The Worker refused the body (400, 413 or 415), with its reason.
    Refused(String),
    /// Too many sends from here (429).
    TooMany,
    /// The product can't keep more feedback today (503).
    Full,
    /// No answer, or one we didn't expect.
    Failed(String),
}

impl Sent {
    /// What the status line says.
    #[must_use]
    pub fn message(&self) -> String {
        match self {
            Sent::Thanks => "Thank you. Your feedback was sent.".to_owned(),
            Sent::TooSoon { wait_secs } => {
                format!("You just sent feedback. You can send again in {wait_secs} seconds.")
            }
            Sent::Refused(reason) => format!("It wasn't sent: {reason}."),
            Sent::TooMany => "Too many sends from here. Please try again in a minute.".to_owned(),
            Sent::Full => {
                "We can't take more feedback today. Please try again tomorrow.".to_owned()
            }
            Sent::Failed(why) => format!("It wasn't sent ({why}). Please try again."),
        }
    }

    /// Whether the send was kept, so the form can clear itself.
    #[must_use]
    pub fn is_sent(&self) -> bool {
        matches!(self, Sent::Thanks)
    }

    /// What a response with `status` and body `text` means.
    #[must_use]
    pub fn from_status(status: u16, text: &str) -> Self {
        match status {
            200..=299 => Sent::Thanks,
            400 | 413 | 415 => Sent::Refused(text.trim().to_owned()),
            429 => Sent::TooMany,
            503 => Sent::Full,
            _ => Sent::Failed(format!("the site answered {status}")),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn product() -> Product {
        Product {
            name: "blue-eel".into(),
            build: "abc1234".into(),
            topics: vec![
                Topic::new("letter", "A letter"),
                Topic::new("other", "Something else"),
            ],
        }
    }

    #[test]
    fn no_preview_until_a_topic_is_picked() {
        let form = Form::default();
        let error = form.preview(&product(), "/").unwrap_err();
        assert!(error.to_string().contains("topic"), "{error}");
    }

    #[test]
    fn the_preview_is_the_body_and_holds_only_what_was_picked_and_typed() {
        // FDBK-002 and FDBK-003: the preview is the exact body, the page
        // loses its query string and the note loses an email address.
        let form = Form {
            topic: Some("letter".into()),
            rating: Some(4),
            note: "The b is hard. Mail me at dad@example.com".into(),
        };
        let preview = form.preview(&product(), "/letters/b?learner=Sam").unwrap();
        assert_eq!(
            preview,
            r#"{"product":"blue-eel","build":"abc1234","page":"/letters/b","topic":"letter","rating":4,"note":"The b is hard. Mail me at [email]"}"#
        );
        let sent = UserFeedback::parse(&preview, &product().topic_ids()).unwrap();
        assert_eq!(sent, form.feedback(&product(), "/letters/b").unwrap());
    }

    #[test]
    fn what_the_page_showed_is_in_the_preview_and_the_body() {
        let form = Form {
            topic: Some("other".into()),
            rating: None,
            note: "It mattered".into(),
        };
        let about = About {
            item: "2026_12_PHI_DAL".into(),
            shown: "doesnt_matter".into(),
            variant: Some("b".into()),
        };
        let preview = form.preview_on(&product(), "/", Some(&about)).unwrap();
        assert!(
            preview.ends_with(
                r#""about":{"item":"2026_12_PHI_DAL","shown":"doesnt_matter","variant":"b"}}"#
            ),
            "{preview}"
        );
        let sent = UserFeedback::parse(&preview, &product().topic_ids()).unwrap();
        assert_eq!(sent.about, Some(about));
        // Without it, the body is as before.
        assert!(!form.preview(&product(), "/").unwrap().contains("about"));
    }

    #[test]
    fn a_product_with_one_topic_starts_with_it_picked() {
        assert_eq!(Form::for_product(&product()), Form::default());
        let one = Product {
            topics: vec![Topic::new("verdict", "The verdict")],
            ..product()
        };
        assert_eq!(Form::for_product(&one).topic.as_deref(), Some("verdict"));
        assert!(Form::for_product(&one).preview(&one, "/").is_ok());
    }

    #[test]
    fn a_blank_note_is_left_out() {
        let form = Form {
            topic: Some("other".into()),
            rating: None,
            note: "  \n ".into(),
        };
        let preview = form.preview(&product(), "/").unwrap();
        assert!(!preview.contains("note"), "{preview}");
        assert!(!preview.contains("rating"), "{preview}");
    }

    #[test]
    fn a_topic_the_product_doesnt_have_is_refused() {
        let form = Form {
            topic: Some("cats".into()),
            ..Form::default()
        };
        assert!(form.preview(&product(), "/").is_err());
    }

    #[test]
    fn one_send_per_thirty_seconds() {
        let mut throttle = Throttle::default();
        assert_eq!(throttle.wait_secs(1_000.0), None);
        throttle.sent(1_000.0);
        assert_eq!(throttle.wait_secs(1_000.0), Some(30));
        assert_eq!(throttle.wait_secs(30_500.0), Some(1));
        assert_eq!(throttle.wait_secs(31_000.0), None);
    }

    #[test]
    fn each_answer_has_words_for_the_person() {
        assert!(Sent::from_status(202, "").is_sent());
        assert_eq!(
            Sent::from_status(400, "topic must be one of letter, other\n"),
            Sent::Refused("topic must be one of letter, other".into())
        );
        assert_eq!(Sent::from_status(429, ""), Sent::TooMany);
        assert_eq!(Sent::from_status(503, ""), Sent::Full);
        assert!(Sent::from_status(500, "").message().contains("500"));
        assert!(
            Sent::TooSoon { wait_secs: 12 }
                .message()
                .contains("12 seconds")
        );
    }
}
