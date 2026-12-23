//! What the inbox pages and the staff routes exchange, on the app's own
//! origin, with the staff member's access token as a bearer token.
//!
//! | Request | Answer |
//! | --- | --- |
//! | `GET` [`FEEDBACK_PATH`], `?topic=<id>` optional | `Vec<`[`FeedbackItem`]`>`, newest first |
//! | `GET` [`SUPPORT_PATH`], `?state=open\|answered\|closed` optional | `Vec<`[`RequestItem`]`>`, most recently changed first |
//! | `GET` [`SUPPORT_PATH`]`?id=<id>` | the request and every reply, a [`SupportThread`] |
//! | `POST` [`SUPPORT_PATH`], one [`Action`] | the [`SupportThread`] after it |

use feedback_model::{MAX_QUESTION, is_key};
use serde::{Deserialize, Serialize};

pub mod agent;

pub use feedback_model::{From, State, SupportReply, SupportThread};

/// Feedback people sent, for staff.
pub const FEEDBACK_PATH: &str = "/api/manage/feedback";

/// Support requests, for staff: list, open, answer, close.
pub const SUPPORT_PATH: &str = "/api/manage/support";

/// The most characters in a topic id in a filter.
const MAX_TOPIC: usize = 64;

/// One piece of feedback, as the inbox shows it. Only what the person
/// picked and typed, the build and the time: there is nothing else.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FeedbackItem {
    pub id: String,
    /// UTC, `YYYY-MM-DDTHH:MM:SSZ`.
    pub at: String,
    pub build: String,
    pub page: String,
    pub topic: String,
    pub rating: Option<u8>,
    pub note: Option<String>,
}

/// One support request in the inbox list, without its replies.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RequestItem {
    pub id: String,
    pub subject: String,
    pub page: String,
    pub question: String,
    pub state: State,
    /// UTC, `YYYY-MM-DDTHH:MM:SSZ`.
    pub asked_at: String,
    /// UTC: the last answer, reply or close.
    pub updated_at: String,
}

/// What staff do to one request.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "action", rename_all = "snake_case", deny_unknown_fields)]
pub enum Action {
    /// Answer it: the text shows on the person's private link and the
    /// request waits for them.
    Answer { id: String, text: String },
    /// Close it: no more replies; it is deleted 12 months later.
    Close { id: String },
}

impl Action {
    /// The request this acts on.
    #[must_use]
    pub fn id(&self) -> &str {
        match self {
            Action::Answer { id, .. } | Action::Close { id } => id,
        }
    }

    /// The same action with its id and text checked: an id is a request
    /// key, and an answer is 1 to [`MAX_QUESTION`] characters, trimmed.
    /// Staff words are kept as typed: they are ours, not the public's, so
    /// they aren't scrubbed.
    ///
    /// # Errors
    /// The words to show staff.
    pub fn checked(self) -> Result<Self, &'static str> {
        if !is_key(self.id()) {
            return Err("that isn't a request");
        }
        match self {
            Action::Answer { id, text } => {
                let text = text.trim();
                if text.is_empty() {
                    return Err("write an answer first");
                }
                if text.chars().count() > MAX_QUESTION {
                    return Err("the answer is too long");
                }
                Ok(Action::Answer {
                    id,
                    text: text.to_owned(),
                })
            }
            close @ Action::Close { .. } => Ok(close),
        }
    }

    /// The exact JSON to send.
    #[must_use]
    pub fn body(&self) -> String {
        serde_json::to_string(self).unwrap_or_default()
    }
}

/// Which requests the Support inbox lists.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Filter {
    /// Waiting for us: the default.
    #[default]
    Open,
    Answered,
    Closed,
    All,
}

impl Filter {
    /// Every filter, in the order the page shows them.
    pub const ALL: [Filter; 4] = [Filter::Open, Filter::Answered, Filter::Closed, Filter::All];

    /// The state it lists, or `None` for every state.
    #[must_use]
    pub fn state(self) -> Option<State> {
        match self {
            Filter::Open => Some(State::Open),
            Filter::Answered => Some(State::Answered),
            Filter::Closed => Some(State::Closed),
            Filter::All => None,
        }
    }

    /// The words on its button.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Filter::Open => "Waiting for us",
            Filter::Answered => "Answered",
            Filter::Closed => "Closed",
            Filter::All => "All",
        }
    }

    /// The path that lists it.
    #[must_use]
    pub fn path(self) -> String {
        match self.state() {
            Some(state) => format!("{SUPPORT_PATH}?state={}", state.as_str()),
            None => SUPPORT_PATH.to_owned(),
        }
    }
}

/// The words for a request's state, as staff read it.
#[must_use]
pub fn state_label(state: State) -> &'static str {
    match state {
        State::Open => "Waiting for us",
        State::Answered => "Waiting for them",
        State::Closed => "Closed",
    }
}

/// The path that opens request `id`.
#[must_use]
pub fn open_path(id: &str) -> String {
    format!("{SUPPORT_PATH}?id={id}")
}

/// The path that lists feedback, about `topic` only when given.
#[must_use]
pub fn feedback_path(topic: Option<&str>) -> String {
    match topic {
        Some(topic) => format!("{FEEDBACK_PATH}?topic={topic}"),
        None => FEEDBACK_PATH.to_owned(),
    }
}

/// What a staff `GET` asks for, read from its query string.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Query {
    /// Feedback, about one topic or all.
    Feedback { topic: Option<String> },
    /// Requests in one state or all.
    Inbox { state: Option<State> },
    /// One request and its replies.
    Open { id: String },
}

impl Query {
    /// Reads a `GET` to `path` with `query` (without the `?`). Only the
    /// keys above are allowed, each once, with plain values: anything
    /// else is refused rather than ignored.
    ///
    /// # Errors
    /// `(404, ..)` for another path, `(400, ..)` for a query it doesn't
    /// read.
    pub fn parse(path: &str, query: &str) -> Result<Self, (u16, &'static str)> {
        let pairs: Vec<(&str, &str)> = query
            .split('&')
            .filter(|pair| !pair.is_empty())
            .map(|pair| pair.split_once('=').unwrap_or((pair, "")))
            .collect();
        let one = |allowed: &[&str]| -> Result<Option<(&str, &str)>, (u16, &'static str)> {
            match pairs.as_slice() {
                [] => Ok(None),
                [(key, value)] if allowed.contains(key) => Ok(Some((key, value))),
                _ => Err((400, "that list can't be read that way")),
            }
        };
        match path {
            FEEDBACK_PATH => match one(&["topic"])? {
                None => Ok(Query::Feedback { topic: None }),
                Some((_, topic)) if is_topic(topic) => Ok(Query::Feedback {
                    topic: Some(topic.to_owned()),
                }),
                Some(_) => Err((400, "that isn't a topic")),
            },
            SUPPORT_PATH => match one(&["state", "id"])? {
                None => Ok(Query::Inbox { state: None }),
                Some(("id", id)) if is_key(id) => Ok(Query::Open { id: id.to_owned() }),
                Some(("id", _)) => Err((400, "that isn't a request")),
                Some((_, state)) => match State::parse(state) {
                    Some(state) => Ok(Query::Inbox { state: Some(state) }),
                    None => Err((400, "that isn't a state")),
                },
            },
            _ => Err((404, "no such page")),
        }
    }
}

/// Whether `value` can be a topic id: 1 to 64 lowercase letters, digits,
/// `-` and `_`.
fn is_topic(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= MAX_TOPIC
        && value
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-' || b == b'_')
}

/// What a staff request got back, as the pages read it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Answer<T> {
    /// The answer.
    Got(T),
    /// The Worker refused: its status and words.
    Refused { status: u16, words: String },
    /// No answer at all.
    Failed(String),
}

impl<T: serde::de::DeserializeOwned> Answer<T> {
    /// Reads a status and body from the staff routes.
    #[must_use]
    pub fn from_status(status: u16, body: &str) -> Self {
        if (200..300).contains(&status) {
            return serde_json::from_str(body).map_or_else(
                |_| Answer::Failed("the answer couldn't be read".to_owned()),
                Answer::Got,
            );
        }
        Answer::Refused {
            status,
            words: body.trim().to_owned(),
        }
    }
}

impl<T> Answer<T> {
    /// The sentence staff read when it didn't work, or `None` when it did.
    #[must_use]
    pub fn problem(&self) -> Option<String> {
        match self {
            Answer::Got(_) => None,
            Answer::Refused { status: 401, .. } => {
                Some("Your sign-in has ended. Sign in again.".to_owned())
            }
            Answer::Refused { status: 403, .. } => {
                Some("Only the people who answer support can see this.".to_owned())
            }
            Answer::Refused { status: 404, .. } => {
                Some("That request is gone: it may have been deleted after a year.".to_owned())
            }
            Answer::Refused { status: 409, .. } => {
                Some("That request is closed, so it can't be answered.".to_owned())
            }
            Answer::Refused { words, .. } if !words.is_empty() => Some(format!("{words}.")),
            Answer::Refused { status, .. } => Some(format!("That didn't work ({status}).")),
            Answer::Failed(why) => Some(format!("That didn't work: {why}.")),
        }
    }
}

#[cfg(test)]
mod tests;
