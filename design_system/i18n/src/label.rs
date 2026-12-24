//! Words that are either ours, to translate, or the app's own.

use crate::{I18n, Message};

/// A label: a message, or words an app passes ready to show.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Label {
    /// Shown in the page's locale. A message that takes no arguments.
    Message(Message),
    /// Shown as they are.
    Words(String),
}

impl Label {
    /// The words to show.
    #[must_use]
    pub fn text(&self, i18n: &I18n) -> String {
        match self {
            Label::Message(message) => i18n.text(*message, &[]),
            Label::Words(words) => words.clone(),
        }
    }
}

impl From<Message> for Label {
    fn from(message: Message) -> Self {
        Label::Message(message)
    }
}

impl From<String> for Label {
    fn from(words: String) -> Self {
        Label::Words(words)
    }
}

impl From<&str> for Label {
    fn from(words: &str) -> Self {
        Label::Words(words.to_string())
    }
}
