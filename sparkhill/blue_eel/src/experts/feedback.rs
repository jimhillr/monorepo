//! Feedback on the letters (plan section 4, item 2): an expert leaves a
//! note on one letter at one lettering version, tagged, and the others
//! reply. Each note shows where it stands: open, taken up (being worked
//! on) or done in a later version, as the admin marks it. Notes stay
//! stored in Blue Eel (Jim, 2026-12-15); an agent reads them, without names,
//! only while the admin lets it (`agents.rs`). They are the experts' own words,
//! sent on purpose with the Send button; nothing about a learner is here.
//!
//! A note can also be on the practice (expert feedback phase 2), sent from
//! a practice page (`practice_note.rs`) with the setup it is about.
//!
//! The Workspace loads the notes once into [`Notes`], shared by the
//! Letters page (a letter's notes, and counts on the grid) and the
//! Feedback page (every note, filtered).

pub(crate) mod client;
pub(crate) mod date;
mod setup;
mod view;
pub mod wire;

use dioxus::prelude::*;
use sparkhill_tracing::letters::LetterSet;

pub use setup::SetupChips;
#[cfg(test)]
pub use setup::setup_words;
pub use view::{LetterNotes, NotesPage};
use wire::{Action, FeedbackPage, Note, State};

/// What the last change did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Notice {
    Done(String),
    Failed(String),
}

/// The notes, shared through the Workspace's context.
#[derive(Clone, PartialEq)]
pub struct Notes {
    /// `None` while loading, then the notes or why they didn't load.
    pub page: Signal<Option<Result<FeedbackPage, String>>>,
    /// A change is on its way: the buttons wait.
    pub busy: Signal<bool>,
    pub notice: Signal<Option<Notice>>,
    /// The signed-in expert's access token for the app's API.
    token: String,
    /// What their notes and replies are signed with.
    pub name: String,
}

impl Notes {
    /// Send `action`; on success, empty `draft` (the text box it came from).
    pub fn send(&self, action: Action, draft: Option<Signal<String>>) {
        let (mut page, mut busy, mut notice) = (self.page, self.busy, self.notice);
        let token = self.token.clone();
        spawn(async move {
            busy.set(true);
            let answer =
                client::call(&crate::experts::api_url(wire::PATH), &token, Some(&action)).await;
            let worked = answer.is_ok();
            notice.set(Some(match &answer {
                Ok(_) => Notice::Done(done_words(&action)),
                Err(error) => Notice::Failed(error.clone()),
            }));
            if let Ok(after) = answer {
                page.set(Some(Ok(after)));
            }
            // The words stay in the box when they weren't saved.
            if let (true, Some(mut draft)) = (worked, draft) {
                draft.set(String::new());
            }
            busy.set(false);
        });
    }

    /// The notes, once loaded.
    #[must_use]
    pub fn loaded(&self) -> Option<FeedbackPage> {
        self.page
            .read()
            .as_ref()
            .and_then(|p| p.as_ref().ok())
            .cloned()
    }
}

/// Load the notes for the signed-in expert (`token`, signing as `name`)
/// and share them with every page below.
pub fn use_notes(token: String, name: String) -> Notes {
    let page = use_signal(|| None);
    let busy = use_signal(|| false);
    let notice = use_signal(|| None);
    let notes = use_context_provider(|| Notes {
        page,
        busy,
        notice,
        token,
        name,
    });
    let loader = notes.clone();
    use_future(move || {
        let (mut page, token) = (loader.page, loader.token.clone());
        async move {
            page.set(Some(
                client::call(
                    &crate::experts::api_url(wire::PATH),
                    &token,
                    None::<&Action>,
                )
                .await,
            ));
        }
    });
    notes
}

/// What the notice says after `action` worked.
fn done_words(action: &Action) -> String {
    match action {
        Action::Add { .. } | Action::AddPractice { .. } => {
            "Your note is saved. Everyone using the app can see it now.".into()
        }
        Action::Reply { .. } => "Your reply is saved.".into(),
        Action::SetState { state, done_in, .. } => match state {
            State::Open => "The note is open again.".into(),
            State::TakenUp => "The note is marked taken up.".into(),
            State::Done => match done_in {
                Some(version) => format!("The note is marked done in {}.", version_label(version)),
                None => "The note is marked done.".into(),
            },
        },
    }
}

/// A version's key (`v2`) as the experts read it, `v2 (ideal)`.
#[must_use]
pub fn version_label(key: &str) -> String {
    LetterSet::ALL
        .iter()
        .find(|set| set.as_str() == key)
        .map_or_else(|| key.to_owned(), |set| set.version())
}

/// Whether `note` still asks for something: open or taken up.
#[must_use]
pub fn waiting(note: &Note) -> bool {
    note.state != State::Done
}

/// Whether `note` is on `letter` itself, not on a practice that showed it.
#[must_use]
pub fn on_letter(note: &Note, letter: &str) -> bool {
    note.practice.is_none() && note.letter == letter
}

/// How many notes on `letter` at `version` still ask for something.
#[must_use]
pub fn open_count(page: &FeedbackPage, version: &str, letter: char) -> usize {
    let letter = letter.to_string();
    page.notes
        .iter()
        .filter(|n| n.version == version && on_letter(n, &letter) && waiting(n))
        .count()
}

#[cfg(test)]
pub(crate) mod tests;
