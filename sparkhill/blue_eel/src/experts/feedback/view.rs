//! The feedback on a letter's page, and the Feedback page. Everything here
//! reads [`Notes`] from the Workspace's context, so the SSR tests give it
//! notes without a server.

use std::fmt::Write as _;

use dioxus::prelude::*;
use sparkhill_tracing::letters::{LetterSet, Letters};

use super::wire::{Action, MAX_TEXT, Note, State, TAGS};
use super::{Notes, Notice, SetupChips, date, on_letter, version_label, waiting};
use crate::experts::letters::spoken;
use crate::experts::whats_new::NewMark;

/// A letter's notes, every version's, newest first, and the form for a new
/// one about `letters` (the version on screen).
#[component]
pub fn LetterNotes(letters: Letters, c: char) -> Element {
    let notes = use_context::<Notes>();
    let letter = c.to_string();
    rsx! {
        section { class: "feedback", "aria-labelledby": "feedback-{c}",
            h3 { id: "feedback-{c}", "Feedback on {c}" }
            NoticeLine {}
            NoteForm { letters, c }
            match notes.page.read().clone() {
                None => rsx! { p { class: "feedback-quiet", role: "status", "Loading the notes…" } },
                Some(Err(error)) => rsx! { p { class: "feedback-notice feedback-failed", role: "alert", "{error}" } },
                Some(Ok(page)) => {
                    let mine: Vec<Note> = page.notes.into_iter().filter(|n| on_letter(n, &letter)).collect();
                    rsx! {
                        if mine.is_empty() {
                            p { class: "feedback-quiet", "No notes on {c} yet." }
                        }
                        ul { class: "feedback-list",
                            for note in mine {
                                NoteView { key: "{note.id}", note, show_letter: false }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// Which notes the Feedback page lists.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Showing {
    Waiting,
    Done,
    All,
}

/// What the notes the Feedback page lists are about.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum About {
    All,
    Letters,
    Practice,
}

/// Every note, on letters and on the practice, filtered by which, by
/// version and by where it stands.
#[component]
pub fn NotesPage() -> Element {
    let notes = use_context::<Notes>();
    let mut version = use_signal(|| None::<LetterSet>);
    let mut showing = use_signal(|| Showing::Waiting);
    let mut about = use_signal(|| About::All);
    let page = notes.page.read().clone();
    rsx! {
        h1 { "Feedback" }
        p { class: "manage-lead",
            "Every note on the letters and on the practice, newest first. Open a letter on the Letters page to leave a note on it. To leave one on how practice feels, select Save and try it in the Practice lab, then Note on this practice."
        }
        div { class: "manage-filters", role: "group", "aria-label": "What the notes are about",
            for (each, words) in [(About::All, "All"), (About::Letters, "Letters"), (About::Practice, "Practice")] {
                button {
                    class: "manage-filter",
                    "aria-pressed": "{about() == each}",
                    onclick: move |_| about.set(each),
                    "{words}"
                }
            }
        }
        div { class: "manage-filters", role: "group", "aria-label": "Lettering version",
            button {
                class: "manage-filter",
                "aria-pressed": "{version().is_none()}",
                onclick: move |_| version.set(None),
                "All versions"
            }
            for set in LetterSet::ALL {
                button {
                    class: "manage-filter",
                    "aria-pressed": "{version() == Some(set)}",
                    onclick: move |_| version.set(Some(set)),
                    "{set.label()}"
                }
            }
        }
        div { class: "manage-filters", role: "group", "aria-label": "Where the notes stand",
            for (each, words) in [(Showing::Waiting, "Open and taken up"), (Showing::Done, "Done"), (Showing::All, "All")] {
                button {
                    class: "manage-filter",
                    "aria-pressed": "{showing() == each}",
                    onclick: move |_| showing.set(each),
                    "{words}"
                }
            }
        }
        NoticeLine {}
        match page {
            None => rsx! { p { class: "feedback-quiet", role: "status", "Loading the notes…" } },
            Some(Err(error)) => rsx! { p { class: "feedback-notice feedback-failed", role: "alert", "{error}" } },
            Some(Ok(page)) => {
                let shown: Vec<Note> = page
                    .notes
                    .into_iter()
                    .filter(|n| match about() {
                        About::All => true,
                        About::Letters => n.practice.is_none(),
                        About::Practice => n.practice.is_some(),
                    })
                    .filter(|n| version().is_none_or(|v| n.version == v.as_str()))
                    .filter(|n| match showing() {
                        // A note just done still shows once, so its author sees it.
                        Showing::Waiting => waiting(n) || n.has_news(),
                        Showing::Done => !waiting(n),
                        Showing::All => true,
                    })
                    .collect();
                rsx! {
                    p { class: "feedback-count", role: "status",
                        if shown.len() == 1 { "1 note" } else { "{shown.len()} notes" }
                    }
                    ul { class: "feedback-list",
                        for note in shown {
                            NoteView { key: "{note.id}", note, show_letter: true }
                        }
                    }
                }
            }
        }
    }
}

/// What the last change did.
#[component]
fn NoticeLine() -> Element {
    let notes = use_context::<Notes>();
    let notice = notes.notice.read().clone();
    rsx! {
        match notice {
            Some(Notice::Done(text)) => rsx! { p { class: "feedback-notice feedback-done", role: "status", "{text}" } },
            Some(Notice::Failed(text)) => rsx! { p { class: "feedback-notice feedback-failed", role: "alert", "{text}" } },
            None => rsx! {},
        }
    }
}

/// A new note on `c` at the version on screen.
#[component]
fn NoteForm(letters: Letters, c: char) -> Element {
    let notes = use_context::<Notes>();
    let draft = use_signal(String::new);
    let mut tags = use_signal(Vec::<String>::new);
    let busy = (notes.busy)();
    let version = letters.version();
    let send = {
        let notes = notes.clone();
        move |event: FormEvent| {
            event.prevent_default();
            notes.send(
                Action::Add {
                    version: letters.set.as_str().to_owned(),
                    aligned: letters.aligned,
                    letter: c.to_string(),
                    tags: tags(),
                    text: draft(),
                    name: notes.name.clone(),
                    keep_out_of_repo: false,
                },
                Some(draft),
            );
        }
    };
    rsx! {
        form { class: "feedback-form", onsubmit: send,
            label { r#for: "feedback-text-{c}", "A note on {spoken(c)} in {version}" }
            textarea {
                id: "feedback-text-{c}",
                rows: "4",
                maxlength: "{MAX_TEXT}",
                value: "{draft}",
                oninput: { let mut draft = draft; move |e: FormEvent| draft.set(e.value()) },
            }
            fieldset { class: "feedback-tags",
                legend { "About its" }
                for tag in TAGS {
                    label { class: "manage-check",
                        input {
                            r#type: "checkbox",
                            checked: tags.read().iter().any(|t| t == tag),
                            onchange: move |e| {
                                let mut tags = tags.write();
                                tags.retain(|t| t != tag);
                                if e.checked() {
                                    tags.push(tag.to_owned());
                                }
                            },
                        }
                        "{tag}"
                    }
                }
            }
            p { class: "feedback-quiet",
                "Signed as {notes.name}. Everyone using this app sees your note and your name."
            }
            button {
                class: "manage-button",
                r#type: "submit",
                disabled: busy || draft.read().trim().is_empty(),
                if busy { "Sending…" } else { "Send note" }
            }
        }
    }
}

/// One note: what it is about, where it stands, its replies, a reply box,
/// and for the admin the buttons that move it.
#[component]
fn NoteView(note: Note, show_letter: bool) -> Element {
    let notes = use_context::<Notes>();
    let may_set_state = notes.loaded().is_some_and(|p| p.may_set_state);
    let busy = (notes.busy)();
    let reply = use_signal(String::new);
    let latest = LetterSet::LATEST.as_str();
    let about = {
        let mut about = version_label(&note.version);
        if note.aligned {
            about.push_str(" aligned");
        }
        if note.version != latest {
            let _ = write!(about, ", now {}", LetterSet::LATEST.version());
        }
        about
    };
    let stands = match note.state {
        State::Open => "Open".to_owned(),
        State::TakenUp => "Taken up".to_owned(),
        State::Done => match note.done_in.as_deref() {
            Some(version) => format!("Done in {}", version_label(version)),
            None => "Done".to_owned(),
        },
    };
    let id = note.id.clone();
    let on_practice = note.practice.is_some();
    let mark_done = if on_practice {
        "Mark done".to_owned()
    } else {
        format!("Mark done in {}", LetterSet::LATEST.version())
    };
    let move_to = {
        let notes = notes.clone();
        let id = id.clone();
        move |state: State| {
            let done_in = (state == State::Done && !on_practice).then(|| latest.to_owned());
            notes.send(
                Action::SetState {
                    id: id.clone(),
                    state,
                    done_in,
                },
                None,
            );
        }
    };
    let send_reply = {
        let notes = notes.clone();
        let id = id.clone();
        move |event: FormEvent| {
            event.prevent_default();
            notes.send(
                Action::Reply {
                    id: id.clone(),
                    text: reply(),
                    name: notes.name.clone(),
                },
                Some(reply),
            );
        }
    };
    let (taken, done, reopen) = (move_to.clone(), move_to.clone(), move_to);
    rsx! {
        li { class: "feedback-note",
            p { class: "feedback-about",
                if on_practice {
                    strong { "Practice " }
                } else {
                    if show_letter {
                        strong { "{note.letter} " }
                    }
                    "about {about}"
                }
                if note.new {
                    NewMark {}
                } else if note.moved {
                    NewMark { words: "Changed" }
                }
                span { class: "feedback-state feedback-state-{note.state.as_str()}", "{stands}" }
            }
            if !note.tags.is_empty() {
                p { class: "feedback-chips",
                    for tag in note.tags.iter() {
                        span { class: "feedback-chip", "{tag}" }
                    }
                }
            }
            p { class: "feedback-text", "{note.text}" }
            if let Some(practice) = note.practice.as_ref() {
                SetupChips { practice: practice.clone() }
            }
            p { class: "feedback-by",
                "{note.author}, {date::day(note.at)}"
            }
            if !note.replies.is_empty() {
                ul { class: "feedback-replies",
                    for (i, r) in note.replies.iter().enumerate() {
                        li { key: "{i}",
                            p { class: "feedback-text", "{r.text}" }
                            p { class: "feedback-by",
                                "{r.author}, {date::day(r.at)} "
                                if r.new {
                                    NewMark {}
                                }
                            }
                        }
                    }
                }
            }
            form { class: "feedback-reply", onsubmit: send_reply,
                label { r#for: "reply-{id}", "Reply" }
                input {
                    id: "reply-{id}",
                    r#type: "text",
                    maxlength: "{MAX_TEXT}",
                    value: "{reply}",
                    oninput: { let mut reply = reply; move |e: FormEvent| reply.set(e.value()) },
                }
                button {
                    class: "manage-button",
                    r#type: "submit",
                    disabled: busy || reply.read().trim().is_empty(),
                    "Reply"
                }
            }
            if may_set_state {
                div { class: "feedback-admin", role: "group", "aria-label": "Where this note stands",
                    if note.state != State::TakenUp {
                        button { class: "manage-link-button", disabled: busy, onclick: move |_| taken(State::TakenUp), "Mark taken up" }
                    }
                    if note.state != State::Done {
                        button { class: "manage-link-button", disabled: busy, onclick: move |_| done(State::Done), "{mark_done}" }
                    }
                    if note.state != State::Open {
                        button { class: "manage-link-button", disabled: busy, onclick: move |_| reopen(State::Open), "Reopen" }
                    }
                }
            }
        }
    }
}
