//! The feedback views on given notes, rendered with SSR.

use dioxus::prelude::*;
use sparkhill_tracing::letters::{LetterSet, Letters};

use super::wire::{FeedbackPage, Input, Note, Practice, Reply, State, Width};
use super::{LetterNotes, Notes, NotesPage, open_count, version_label};

/// The Worker's file of the JSON both sides use.
const WIRE: &str = include_str!("../../../../blue_eel_manage_worker/tests/feedback-wire.json");

pub fn note(id: &str, version: &str, letter: &str, state: State) -> Note {
    Note {
        id: id.into(),
        version: version.into(),
        aligned: false,
        letter: letter.into(),
        tags: vec!["shape".into()],
        text: format!("Note {id} on {letter}"),
        author: "Ana".into(),
        at: 1_797_033_600,
        new: false,
        moved: false,
        state,
        done_in: (state == State::Done).then(|| LetterSet::LATEST.as_str().to_owned()),
        keep_out_of_repo: false,
        practice: None,
        replies: Vec::new(),
    }
}

/// A note on the practice, with `a` on screen.
fn practice_note(id: &str, state: State) -> Note {
    Note {
        done_in: None,
        tags: vec!["hints".into()],
        text: format!("Note {id} on the practice"),
        practice: Some(Practice {
            modes: [("live-feedback".to_owned(), "on".to_owned())].into(),
            on_screen: Some("a".into()),
            width: Width::Medium,
            input: Input::Pen,
        }),
        ..note(id, LetterSet::LATEST.as_str(), "a", state)
    }
}

fn page(admin: bool) -> FeedbackPage {
    let latest = LetterSet::LATEST.as_str();
    let mut replied = note("n1", latest, "a", State::Open);
    replied.replies.push(Reply {
        new: false,
        text: "Agreed, it's narrow".into(),
        author: "Jim".into(),
        at: 1_797_120_000,
    });
    replied.keep_out_of_repo = true;
    FeedbackPage {
        notes: vec![
            replied,
            note("n2", "v0", "a", State::TakenUp),
            note("n3", latest, "b", State::Done),
        ],
        may_set_state: admin,
    }
}

#[component]
fn Harness(page: Option<Result<FeedbackPage, String>>, letter: Option<char>) -> Element {
    let page = use_signal(|| page.clone());
    let busy = use_signal(|| false);
    let notice = use_signal(|| None);
    use_context_provider(|| Notes {
        page,
        busy,
        notice,
        token: "t".into(),
        name: "Ana".into(),
    });
    match letter {
        Some(c) => rsx! { LetterNotes { letters: Letters::of(LetterSet::LATEST), c } },
        None => rsx! { NotesPage {} },
    }
}

fn render(page: Option<Result<FeedbackPage, String>>, letter: Option<char>) -> String {
    let mut dom = VirtualDom::new_with_props(Harness, HarnessProps { page, letter });
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom).replace("&#39;", "'")
}

#[test]
fn the_wire_file_reads_with_the_apps_copy_of_the_types() {
    #[derive(serde::Deserialize)]
    struct Wire {
        page: FeedbackPage,
        actions: Vec<super::wire::Action>,
    }
    let wire: Wire = match serde_json::from_str(WIRE) {
        Ok(wire) => wire,
        Err(error) => panic!("tests/feedback-wire.json: {error}"),
    };
    assert_eq!(wire.page.notes.len(), 3);
    assert_eq!(wire.actions.len(), 3);
    assert!(wire.page.notes[0].practice.is_some());
    assert!(wire.page.notes[1].keep_out_of_repo);
}

#[test]
fn the_apps_wire_types_are_the_workers() {
    let body = |file: &'static str| file.split_once("use serde").map(|(_, b)| b);
    assert_eq!(
        body(include_str!("wire.rs")),
        body(include_str!(
            "../../../../blue_eel_manage_worker/src/feedback/wire.rs"
        )),
        "copy ../blue_eel_manage_worker/src/feedback/wire.rs below its doc comment"
    );
}

#[test]
fn a_letter_shows_its_own_notes_every_version_with_where_they_stand() {
    let html = render(Some(Ok(page(false))), Some('a'));
    assert!(html.contains("Feedback on a"));
    assert!(html.contains("Note n1 on a") && html.contains("Note n2 on a"));
    assert!(!html.contains("Note n3 on b"), "only this letter's notes");
    assert!(html.contains(&format!(
        "about {}, now {}",
        version_label("v0"),
        LetterSet::LATEST.version()
    )));
    assert!(html.contains(">Open</span>") && html.contains(">Taken up</span>"));
    assert!(html.contains("Agreed, it's narrow") && html.contains("Jim, Dec 13, 2026"));
    assert!(
        !html.contains("repo"),
        "notes stay in Blue Eel (Jim, 2026-12-15)"
    );
    assert!(html.contains(">shape</span>"));
    assert!(html.contains("Signed as Ana"));
    assert!(!html.contains("Mark done"), "an expert doesn't move notes");
}

#[test]
fn the_admin_gets_the_buttons_that_move_a_note() {
    let html = render(Some(Ok(page(true))), Some('a'));
    assert!(html.contains("Mark taken up"));
    assert!(html.contains(&format!("Mark done in {}", LetterSet::LATEST.version())));
    assert!(html.contains("Reopen"));
}

#[test]
fn a_letter_with_no_notes_says_so_and_still_takes_one() {
    let html = render(Some(Ok(page(false))), Some('z'));
    assert!(html.contains("No notes on z yet."));
    assert!(html.contains("Send note"));
}

#[test]
fn loading_and_failing_say_what_is_happening() {
    assert!(render(None, Some('a')).contains("Loading the notes"));
    let failed = render(Some(Err("Your sign-in has run out.".into())), None);
    assert!(failed.contains("role=\"alert\"") && failed.contains("sign-in has run out"));
}

#[test]
fn the_feedback_page_starts_on_open_and_taken_up_notes() {
    let html = render(Some(Ok(page(false))), None);
    assert!(html.contains("<h1>Feedback</h1>"));
    assert!(html.contains("2 notes"));
    assert!(html.contains("Note n1 on a") && html.contains("Note n2 on a"));
    assert!(
        !html.contains("Note n3 on b"),
        "done notes wait behind the Done filter"
    );
    for set in LetterSet::ALL {
        assert!(html.contains(&set.label()), "{set:?}");
    }
}

#[test]
fn the_grid_counts_only_waiting_notes_at_that_version() {
    let page = page(false);
    let latest = LetterSet::LATEST.as_str();
    assert_eq!(open_count(&page, latest, 'a'), 1);
    assert_eq!(open_count(&page, "v0", 'a'), 1);
    assert_eq!(open_count(&page, latest, 'b'), 0, "done");
    assert_eq!(open_count(&page, latest, 'c'), 0);
}

#[test]
fn a_practice_note_shows_its_setup_on_feedback_and_never_under_a_letter() {
    let mut page = page(true);
    page.notes = vec![
        practice_note("p1", State::Open),
        practice_note("p2", State::Open),
    ];
    assert_eq!(open_count(&page, LetterSet::LATEST.as_str(), 'a'), 0);
    assert!(!render(Some(Ok(page.clone())), Some('a')).contains("Note p1"));
    let html = render(Some(Ok(page)), None);
    assert!(html.contains("2 notes") && html.contains("Note p1 on the practice"));
    for words in [
        "On screen: a",
        "While drawing: on",
        "Medium screen (600 to 1023 px), pen",
    ] {
        assert!(html.contains(words), "{words}");
    }
    // It isn't answered in a lettering version.
    assert!(html.contains(">Mark done</button>") && !html.contains("Mark done in"));
    for filter in [">All</button>", ">Letters</button>", ">Practice</button>"] {
        assert!(html.contains(filter), "{filter}");
    }
}

#[test]
fn no_note_links_to_a_forge_or_names_an_account() {
    for letter in [Some('a'), None] {
        let html = render(Some(Ok(page(true))), letter);
        assert!(!html.contains("github") && !html.contains("gitlab"));
        assert!(!html.contains("auth0|"));
    }
}

#[test]
fn a_note_with_news_is_marked_and_shows_even_when_done() {
    let latest = LetterSet::LATEST.as_str();
    let mut done = page(false);
    done.notes = vec![note("n9", latest, "z", State::Done)];
    let said = done.notes[0].text.clone();
    let before = render(Some(Ok(done.clone())), None);
    assert!(!before.contains(&said) && !before.contains("news-mark"));
    done.notes[0].moved = true;
    let after = render(Some(Ok(done.clone())), None);
    assert!(after.contains(&said) && after.contains("Changed"));
    done.notes[0].new = true;
    assert!(!render(Some(Ok(done)), None).contains("Changed"));
}
