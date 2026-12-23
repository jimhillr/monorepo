//! Support requests with no UI framework (FDBK-010): the Ask for help
//! form ([`Ask`]), what each answer means ([`Asked`], [`Opened`]) and the
//! private links this browser keeps ([`Saved`]).
//!
//! Nothing here runs on its own: the host asks when the person presses
//! Send, and reads replies only when they open Help or a private link.

use feedback_model::{Created, Error, LinkBody, SupportRequest, SupportThread};
use serde::{Deserialize, Serialize};

use crate::Topic;

/// Where Ask for help posts, on the page's own origin.
pub const ASK_PATH: &str = "/api/support";

/// Where the private link reads a request.
pub const READ_PATH: &str = "/api/support/read";

/// Where the private link sends the person's reply.
pub const REPLY_PATH: &str = "/api/support/reply";

/// The `localStorage` key for the private links this browser keeps.
pub const SAVED_KEY: &str = "jimhillr-support-links";

/// The most private links kept; the oldest goes first.
pub const MAX_SAVED: usize = 20;

/// What the host app tells the Ask for help form about itself.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Helpdesk {
    /// The product's own name, such as `blue-eel`.
    pub name: String,
    /// The build the person runs.
    pub build: String,
    /// The product's subjects for "What do you need help with?", in the
    /// order shown.
    pub subjects: Vec<Topic>,
}

impl Helpdesk {
    /// The subject ids, as `feedback_model` checks them.
    #[must_use]
    pub fn subject_ids(&self) -> Vec<&str> {
        self.subjects.iter().map(|t| t.id.as_str()).collect()
    }

    /// The words shown for subject `id`, or the id itself.
    #[must_use]
    pub fn subject_label<'a>(&'a self, id: &'a str) -> &'a str {
        self.subjects
            .iter()
            .find(|t| t.id == id)
            .map_or(id, |t| t.label.as_str())
    }
}

/// What the person picked and typed in Ask for help, and nothing else.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Ask {
    pub subject: Option<String>,
    pub question: String,
}

impl Ask {
    /// The request this form sends from `page`, checked and scrubbed the
    /// same way the Worker checks it.
    ///
    /// # Errors
    /// No subject picked yet, an empty question, or a field the model
    /// refuses.
    pub fn request(&self, desk: &Helpdesk, page: &str) -> Result<SupportRequest, Error> {
        let subject = self.subject.clone().ok_or(Error::Field {
            field: "subject",
            rule: "picked".to_owned(),
        })?;
        SupportRequest {
            product: desk.name.clone(),
            build: desk.build.clone(),
            page: page.to_owned(),
            subject,
            question: self.question.clone(),
        }
        .checked(&desk.subject_ids())
    }

    /// The exact body Send sends, which the preview shows (FDBK-002).
    ///
    /// # Errors
    /// As [`Ask::request`].
    pub fn preview(&self, desk: &Helpdesk, page: &str) -> Result<String, Error> {
        self.request(desk, page).map(|r| r.body())
    }
}

/// How sending a question ended.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Asked {
    /// Kept (201): the private link's id and secret.
    Created(Created),
    /// Not sent: the last send was under 30 seconds ago.
    TooSoon { wait_secs: u64 },
    /// The Worker refused the body, with its reason.
    Refused(String),
    /// Too many sends from here (429).
    TooMany,
    /// The product can't keep more requests today (503).
    Full,
    /// Answered but not kept, as for synthetic traffic (202).
    NotKept,
    /// No answer, or one we didn't expect.
    Failed(String),
}

impl Asked {
    /// What a response with `status` and body `text` means.
    #[must_use]
    pub fn from_status(status: u16, text: &str) -> Self {
        match status {
            201 => serde_json::from_str::<Created>(text)
                .ok()
                .filter(Created::is_well_formed)
                .map_or_else(
                    || Asked::Failed("the answer had no link".to_owned()),
                    Asked::Created,
                ),
            200..=299 => Asked::NotKept,
            400 | 413 | 415 => Asked::Refused(text.trim().to_owned()),
            429 => Asked::TooMany,
            503 => Asked::Full,
            _ => Asked::Failed(format!("the site answered {status}")),
        }
    }

    /// What the status line says.
    #[must_use]
    pub fn message(&self) -> String {
        match self {
            Asked::Created(_) => {
                "Sent. Keep the private link below: it is the only way to read the answer."
                    .to_owned()
            }
            Asked::TooSoon { wait_secs } => {
                format!("You just sent something. You can send again in {wait_secs} seconds.")
            }
            Asked::Refused(reason) => format!("It wasn't sent: {reason}."),
            Asked::TooMany => "Too many sends from here. Please try again in a minute.".to_owned(),
            Asked::Full => {
                "We can't take more questions today. Please try again tomorrow.".to_owned()
            }
            Asked::NotKept => "Answered, but not kept (a test).".to_owned(),
            Asked::Failed(why) => format!("It wasn't sent ({why}). Please try again."),
        }
    }
}

/// How reading a private link, or replying on it, ended.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Opened {
    /// The request and every reply (200).
    Thread(SupportThread),
    /// No request with that link: deleted, or the link is wrong (404).
    NotFound,
    /// The request is closed, so the reply wasn't kept (409).
    Closed(String),
    /// The Worker refused the body, with its reason.
    Refused(String),
    /// Too many tries from here (429).
    TooMany,
    /// No answer, or one we didn't expect.
    Failed(String),
}

impl Opened {
    /// What a response with `status` and body `text` means.
    #[must_use]
    pub fn from_status(status: u16, text: &str) -> Self {
        match status {
            200 => serde_json::from_str::<SupportThread>(text).map_or_else(
                |_| Opened::Failed("the answer wasn't a request".to_owned()),
                Opened::Thread,
            ),
            404 => Opened::NotFound,
            409 => Opened::Closed(text.trim().to_owned()),
            400 | 413 | 415 => Opened::Refused(text.trim().to_owned()),
            429 => Opened::TooMany,
            _ => Opened::Failed(format!("the site answered {status}")),
        }
    }

    /// What the page says when there is no thread to show.
    #[must_use]
    pub fn message(&self) -> String {
        match self {
            Opened::Thread(thread) => thread.state.words().to_owned(),
            Opened::NotFound => {
                "We can't find this request. The link may be wrong, or the request was deleted 12 months after it closed."
                    .to_owned()
            }
            Opened::Closed(reason) | Opened::Refused(reason) => {
                format!("It wasn't sent: {reason}.")
            }
            Opened::TooMany => "Too many tries from here. Please wait a minute.".to_owned(),
            Opened::Failed(why) => format!("It couldn't be opened ({why}). Please try again."),
        }
    }
}

/// The body that reads `link`.
#[must_use]
pub fn read_body(link: &Created) -> String {
    LinkBody {
        id: link.id.clone(),
        secret: link.secret.clone(),
        text: None,
    }
    .body()
}

/// The body that replies `text` on `link`, checked and scrubbed as the
/// Worker checks it.
///
/// # Errors
/// When the text is empty or too long.
pub fn reply_body(link: &Created, text: &str) -> Result<String, Error> {
    let body = LinkBody {
        id: link.id.clone(),
        secret: link.secret.clone(),
        text: Some(text.to_owned()),
    }
    .body();
    LinkBody::parse(&body).map(|checked| checked.body())
}

/// One private link this browser keeps, with what the Help list shows.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SavedLink {
    pub id: String,
    pub secret: String,
    /// The subject's words when it was asked.
    pub subject: String,
    /// UTC, `YYYY-MM-DDTHH:MM:SSZ`.
    pub asked_at: String,
}

impl SavedLink {
    /// The link's id and secret.
    #[must_use]
    pub fn link(&self) -> Created {
        Created {
            id: self.id.clone(),
            secret: self.secret.clone(),
        }
    }
}

/// The private links this browser keeps, newest first.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Saved(pub Vec<SavedLink>);

impl Saved {
    /// The links kept as `json`; anything unreadable or malformed is
    /// dropped.
    #[must_use]
    pub fn parse(json: &str) -> Self {
        let links: Vec<SavedLink> = serde_json::from_str(json).unwrap_or_default();
        Saved(
            links
                .into_iter()
                .filter(|l| l.link().is_well_formed())
                .take(MAX_SAVED)
                .collect(),
        )
    }

    /// The JSON to keep.
    #[must_use]
    pub fn to_json(&self) -> String {
        serde_json::to_string(&self.0).unwrap_or_else(|_| "[]".to_owned())
    }

    /// Adds `link` first, once, keeping at most [`MAX_SAVED`].
    pub fn add(&mut self, link: SavedLink) {
        self.0.retain(|l| l.id != link.id);
        self.0.insert(0, link);
        self.0.truncate(MAX_SAVED);
    }

    /// Forgets the link to request `id`.
    pub fn forget(&mut self, id: &str) {
        self.0.retain(|l| l.id != id);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use feedback_model::{State, SupportRequest};

    const ID: &str = "0123456789abcdef0123456789abcdef";
    const SECRET: &str = "fedcba9876543210fedcba9876543210";

    fn desk() -> Helpdesk {
        Helpdesk {
            name: "blue-eel".into(),
            build: "abc1234".into(),
            subjects: vec![
                Topic::new("using", "Using Blue Eel"),
                Topic::new("other", "Something else"),
            ],
        }
    }

    fn link() -> Created {
        Created {
            id: ID.into(),
            secret: SECRET.into(),
        }
    }

    #[test]
    fn the_ask_preview_is_the_body_and_holds_only_what_was_typed() {
        let ask = Ask {
            subject: Some("using".into()),
            question: "Where is reset? Text 312 555 1234".into(),
        };
        let preview = ask.preview(&desk(), "/letters/b?learner=Sam").unwrap();
        assert_eq!(
            preview,
            r#"{"product":"blue-eel","build":"abc1234","page":"/letters/b","subject":"using","question":"Where is reset? Text [number]"}"#
        );
        assert!(SupportRequest::parse(&preview, &desk().subject_ids()).is_ok());
        assert!(Ask::default().preview(&desk(), "/").is_err());
        let blank = Ask {
            subject: Some("other".into()),
            question: "  ".into(),
        };
        assert!(blank.preview(&desk(), "/").is_err());
        assert_eq!(desk().subject_label("using"), "Using Blue Eel");
    }

    #[test]
    fn a_kept_question_answers_its_private_link() {
        let body = format!(r#"{{"id":"{ID}","secret":"{SECRET}"}}"#);
        assert_eq!(Asked::from_status(201, &body), Asked::Created(link()));
        assert!(matches!(
            Asked::from_status(201, r#"{"id":"x","secret":"y"}"#),
            Asked::Failed(_)
        ));
        assert_eq!(Asked::from_status(202, "not kept"), Asked::NotKept);
        assert_eq!(Asked::from_status(429, ""), Asked::TooMany);
        assert_eq!(Asked::from_status(503, ""), Asked::Full);
        assert!(
            Asked::from_status(400, "question must be text\n")
                .message()
                .contains("question must be text")
        );
    }

    #[test]
    fn opening_a_link_reads_the_thread() {
        let thread = format!(
            r#"{{"id":"{ID}","subject":"using","page":"/","question":"Where?","asked_at":"2026-12-22T20:00:00Z","state":"answered","replies":[{{"request":"{ID}","at":"2026-12-22T21:00:00Z","from":"staff","text":"In Settings."}}]}}"#
        );
        let Opened::Thread(thread) = Opened::from_status(200, &thread) else {
            panic!("no thread");
        };
        assert_eq!(thread.state, State::Answered);
        assert_eq!(thread.replies.len(), 1);
        assert_eq!(Opened::from_status(404, ""), Opened::NotFound);
        assert!(
            Opened::from_status(409, "this request is closed")
                .message()
                .contains("closed")
        );
    }

    #[test]
    fn link_bodies_carry_the_secret_not_the_url() {
        assert_eq!(
            read_body(&link()),
            format!(r#"{{"id":"{ID}","secret":"{SECRET}"}}"#)
        );
        let reply = reply_body(&link(), "Thanks! me@example.com").unwrap();
        assert!(reply.contains(r#""text":"Thanks! [email]""#), "{reply}");
        assert!(reply_body(&link(), " ").is_err());
    }

    #[test]
    fn saved_links_are_newest_first_once_and_capped() {
        let mut saved = Saved::default();
        for n in 0..=MAX_SAVED {
            saved.add(SavedLink {
                id: format!("{n:032x}"),
                secret: SECRET.into(),
                subject: "Using Blue Eel".into(),
                asked_at: "2026-12-22T20:00:00Z".into(),
            });
        }
        assert_eq!(saved.0.len(), MAX_SAVED);
        assert_eq!(saved.0[0].id, format!("{MAX_SAVED:032x}"));
        let again = saved.0[3].clone();
        saved.add(again.clone());
        assert_eq!(saved.0[0], again);
        assert_eq!(saved.0.len(), MAX_SAVED);
        saved.forget(&again.id);
        assert_eq!(saved.0.len(), MAX_SAVED - 1);
        assert_eq!(Saved::parse(&saved.to_json()), saved);
        assert_eq!(Saved::parse("not json"), Saved::default());
        assert_eq!(
            Saved::parse(r#"[{"id":"x","secret":"y","subject":"s","asked_at":"t"}]"#),
            Saved::default()
        );
    }
}
