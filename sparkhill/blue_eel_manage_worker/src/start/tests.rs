//! Start here's counts on SQLite, the engine D1 runs, from what the other
//! expert routes kept.

use sparkhill_tracing::labelled::{Label, LabelledTracing};
use sparkhill_tracing::letters::LetterSet;

use super::handle;
use super::wire::{EACH, Letters, PATH, Progress, Questions, Tracings};
use crate::access::tests::{NOW, run};
use crate::feedback::tests::{Sqlite, practice};
use crate::feedback::{self, Author};
use crate::questions::{self, bank};
use crate::tracings;

const EXPERT: Author = Author {
    sub: "auth0|expert",
    admin: false,
};

const ADMIN: Author = Author {
    sub: "auth0|owner",
    admin: true,
};

fn get(db: &Sqlite, who: Author) -> Progress {
    let answer = run(handle(db, who.sub));
    assert_eq!(answer.status, 200, "{}", answer.body);
    serde_json::from_str(&answer.body).unwrap()
}

/// Sends `action` to the questions route.
fn question(db: &Sqlite, who: Author, action: &questions::wire::Action) {
    let body = serde_json::to_string(action).unwrap();
    let answer = run(questions::handle(db, who, "POST", &body, NOW));
    assert_eq!(answer.status, 200, "{}", answer.body);
}

fn answer(question: &str, text: &str) -> questions::wire::Action {
    questions::wire::Action::Answer {
        question: question.into(),
        choice: None,
        text: text.into(),
        name: "Ana".into(),
        practice: None,
    }
}

/// Sends `action` to the notes route.
fn note(db: &Sqlite, who: Author, action: &feedback::wire::Action) {
    let body = serde_json::to_string(action).unwrap();
    let answer = run(feedback::handle(db, who, "POST", &body, NOW));
    assert_eq!(answer.status, 200, "{}", answer.body);
}

fn letter_note(version: &str, text: &str) -> feedback::wire::Action {
    feedback::wire::Action::Add {
        version: version.into(),
        aligned: false,
        letter: "a".into(),
        tags: Vec::new(),
        text: text.into(),
        name: "Ana".into(),
        keep_out_of_repo: false,
    }
}

/// Uploads `count` different tracings of `expression`.
fn trace(db: &Sqlite, who: Author, expression: &str, count: u32) {
    let files: Vec<tracings::wire::File> = (0..count)
        .map(|n| {
            let recording = format!(
                r#"{{"boundary":{{"top":0,"capLine":10,"meanLine":40,"baseLine":70,"beardLine":100,"bottom":120}},"path":[{{"x":{n},"y":2,"t":0,"type":"start"}},{{"x":5,"y":6,"t":33,"type":"end"}}]}}"#
            );
            let tracing = LabelledTracing::new(expression, "Tracing", Label::Right, &recording)
                .unwrap()
                .with_lettering(LetterSet::LATEST.version());
            tracings::wire::File {
                name: "t.json".into(),
                text: serde_json::to_string(&tracing).unwrap(),
            }
        })
        .collect();
    let body = serde_json::to_string(&tracings::wire::Upload { files }).unwrap();
    let answer = run(tracings::handle(db, who.sub, "POST", &body, NOW));
    assert_eq!(answer.status, 200, "{}", answer.body);
    assert!(!answer.body.contains("refused"), "{}", answer.body);
}

#[test]
fn the_wire_file_is_the_json_the_app_reads() {
    let file = include_str!("../../tests/start-wire.json");
    let progress: Progress = serde_json::from_str(file).unwrap();
    let value: serde_json::Value = serde_json::from_str(file).unwrap();
    assert_eq!(serde_json::json!(progress), value);
    assert_eq!(PATH, "/api/start");
}

#[test]
fn a_new_expert_has_sent_nothing() {
    let db = Sqlite::new();
    let asked = u32::try_from(bank::questions().unwrap().len()).unwrap();
    assert_eq!(
        get(&db, EXPERT),
        Progress {
            questions: Questions {
                open: asked,
                answered: 0
            },
            letters: Letters {
                version: LetterSet::LATEST.as_str().into(),
                notes: 0
            },
            tracings: Tracings {
                uploaded: 0,
                letters_done: 0,
                letters: 52
            },
        }
    );
}

#[test]
fn each_step_counts_only_what_this_expert_sent() {
    let db = Sqlite::new();
    let latest = LetterSet::LATEST.as_str();
    // Two answers to one question are one question answered.
    question(&db, EXPERT, &answer("default-look", "Teal is calm"));
    question(&db, EXPERT, &answer("default-look", "And clear"));
    question(&db, ADMIN, &answer("live-feedback-and-hints", "Helps"));
    // Only a note on a letter at the newest version counts.
    note(&db, EXPERT, &letter_note(latest, "Too wide"));
    note(&db, EXPERT, &letter_note("v0", "Too thin"));
    note(
        &db,
        EXPERT,
        &feedback::wire::Action::AddPractice {
            tags: Vec::new(),
            text: "Calm".into(),
            name: "Ana".into(),
            practice: practice(Some("b")),
        },
    );
    trace(&db, EXPERT, "a", EACH);
    trace(&db, EXPERT, "A", EACH - 1);
    trace(&db, EXPERT, "have", 1);
    trace(&db, ADMIN, "b", 1);

    let mine = get(&db, EXPERT);
    assert_eq!(mine.questions.answered, 1);
    assert_eq!(mine.letters.notes, 1);
    assert_eq!(mine.tracings.uploaded, 2 * EACH);
    assert_eq!(mine.tracings.letters_done, 1, "a has enough, A one short");

    let theirs = get(&db, ADMIN);
    assert_eq!(theirs.questions.answered, 1);
    assert_eq!(theirs.letters.notes, 0);
    assert_eq!(theirs.tracings.uploaded, 1);
    // Counts only: nobody's words or account.
    let raw = run(handle(&db, ADMIN.sub)).body;
    assert!(!raw.contains("Too wide") && !raw.contains("auth0"), "{raw}");
}

#[test]
fn a_closed_question_no_longer_asks_for_an_answer() {
    let db = Sqlite::new();
    let before = get(&db, EXPERT).questions;
    question(&db, EXPERT, &answer("default-look", "Teal is calm"));
    question(
        &db,
        ADMIN,
        &questions::wire::Action::Close {
            question: "default-look".into(),
            outcome: "Keep it".into(),
            name: "Jim".into(),
        },
    );
    let after = get(&db, EXPERT).questions;
    assert_eq!((after.open, after.answered), (before.open - 1, 0));
}
