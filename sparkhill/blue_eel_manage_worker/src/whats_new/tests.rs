//! What's new on SQLite, the engine D1 runs, from what the questions and
//! notes routes kept.

use std::fmt::Write as _;

use super::wire::{News, Opened, PATH, View};
use super::{VISIT_SECS, handle, tables};
use crate::access::tests::{NOW, run};
use crate::feedback::tests::Sqlite;
use crate::feedback::wire::{Action as NoteAction, FeedbackPage, State};
use crate::feedback::{self, Author};
use crate::questions::wire::{Action, QuestionsPage};
use crate::questions::{self, bank};

const EXPERT: Author = Author {
    sub: "auth0|expert",
    admin: false,
};

const ADMIN: Author = Author {
    sub: "auth0|owner",
    admin: true,
};

/// The day after a visit.
const DAY: u64 = 86_400;

fn news(db: &Sqlite, who: Author, at: u64) -> News {
    let answer = run(handle(db, who.sub, "GET", "", at));
    assert_eq!(answer.status, 200, "{}", answer.body);
    serde_json::from_str(&answer.body).unwrap()
}

fn open(db: &Sqlite, who: Author, opened: View, at: u64) -> News {
    let body = serde_json::to_string(&Opened { opened }).unwrap();
    let answer = run(handle(db, who.sub, "POST", &body, at));
    assert_eq!(answer.status, 200, "{}", answer.body);
    serde_json::from_str(&answer.body).unwrap()
}

fn ask(db: &Sqlite, who: Author, at: u64, action: Option<&Action>) -> QuestionsPage {
    let body = action.map(|a| serde_json::to_string(a).unwrap());
    let method = if body.is_some() { "POST" } else { "GET" };
    let answer = run(questions::handle(
        db,
        who,
        method,
        &body.unwrap_or_default(),
        at,
    ));
    assert_eq!(answer.status, 200, "{}", answer.body);
    assert!(!answer.body.contains("auth0"), "{}", answer.body);
    serde_json::from_str(&answer.body).unwrap()
}

fn note(db: &Sqlite, who: Author, at: u64, action: Option<&NoteAction>) -> FeedbackPage {
    let body = action.map(|a| serde_json::to_string(a).unwrap());
    let method = if body.is_some() { "POST" } else { "GET" };
    let answer = run(feedback::handle(
        db,
        who,
        method,
        &body.unwrap_or_default(),
        at,
    ));
    assert_eq!(answer.status, 200, "{}", answer.body);
    assert!(!answer.body.contains("auth0"), "{}", answer.body);
    serde_json::from_str(&answer.body).unwrap()
}

fn answered(text: &str) -> Action {
    Action::Answer {
        question: "default-look".into(),
        choice: None,
        text: text.into(),
        name: "Ana".into(),
        practice: None,
    }
}

fn wrote(text: &str) -> NoteAction {
    NoteAction::Add {
        version: "v2".into(),
        aligned: false,
        letter: "a".into(),
        tags: Vec::new(),
        text: text.into(),
        name: "Ana".into(),
        keep_out_of_repo: false,
    }
}

fn asked() -> u32 {
    u32::try_from(bank::questions().unwrap().len()).unwrap()
}

/// The questions the list marks, by id.
fn marked(page: &QuestionsPage) -> Vec<&str> {
    page.questions
        .iter()
        .filter(|q| q.has_news())
        .map(|q| q.id.as_str())
        .collect()
}

#[test]
fn the_wire_file_is_the_json_the_app_sends_and_reads() {
    let file: serde_json::Value =
        serde_json::from_str(include_str!("../../tests/whats-new-wire.json")).unwrap();
    let opened: Opened = serde_json::from_value(file["opened"].clone()).unwrap();
    assert_eq!(serde_json::json!(opened), file["opened"]);
    let news: News = serde_json::from_value(file["news"].clone()).unwrap();
    assert_eq!(serde_json::json!(news), file["news"]);
    assert_eq!(PATH, "/api/whats-new");
}

#[test]
fn the_committed_migration_is_the_tables() {
    assert_eq!(
        include_str!("../../migrations/0024_blue_eel_expert_opened.sql").trim(),
        tables::migration().unwrap().trim()
    );
}

#[test]
fn a_new_expert_is_told_of_the_open_questions_and_not_of_what_came_before_them() {
    let db = Sqlite::new();
    ask(&db, ADMIN, NOW, Some(&answered("Teal is calm")));
    note(&db, ADMIN, NOW, Some(&wrote("Too wide")));
    db.write_sql(&format!(
        "INSERT INTO blue_eel_expert_asks (sub, agreed_at) VALUES ('auth0|expert', {})",
        NOW + 10
    ));
    let before = news(&db, EXPERT, NOW + 20);
    assert_eq!(
        before,
        News {
            questions: asked(),
            ..News::default()
        }
    );
    // What comes in after they joined counts, though they never looked.
    note(&db, ADMIN, NOW + 30, Some(&wrote("Too thin")));
    let after = news(&db, EXPERT, NOW + 40);
    assert_eq!((after.feedback, after.notes), (1, 1));
}

#[test]
fn an_answer_and_a_reply_are_new_to_everyone_but_their_author() {
    let db = Sqlite::new();
    for who in [EXPERT, ADMIN] {
        assert_eq!(open(&db, who, View::Questions, NOW).questions, 0);
    }
    let day = NOW + DAY;
    let page = ask(&db, EXPERT, day, Some(&answered("Teal is calm")));
    assert!(marked(&page).is_empty(), "never your own words");
    assert_eq!(news(&db, EXPERT, day), News::default());
    let admin = news(&db, ADMIN, day);
    assert_eq!((admin.questions, admin.answers), (1, 1));

    let page = ask(&db, ADMIN, day + 1, None);
    assert_eq!(marked(&page), ["default-look"]);
    let q = page.questions.iter().find(|q| q.has_news()).unwrap();
    assert!(q.answers[0].new && !q.new);
    let reply = Action::Reply {
        answer: q.answers[0].id.clone(),
        text: "Thanks".into(),
        name: "Jim".into(),
    };
    ask(&db, ADMIN, day + 2, Some(&reply));
    let theirs = news(&db, EXPERT, day + 3);
    assert_eq!((theirs.questions, theirs.answers), (1, 0));
    let page = ask(&db, EXPERT, day + 3, None);
    let q = page.questions.iter().find(|q| q.has_news()).unwrap();
    assert!(!q.answers[0].new && q.answers[0].replies[0].new);
}

#[test]
fn a_reload_keeps_the_marks_and_the_next_visit_drops_them() {
    let db = Sqlite::new();
    open(&db, EXPERT, View::Questions, NOW);
    ask(&db, ADMIN, NOW + 10, Some(&answered("Teal is calm")));

    let visit = NOW + DAY;
    assert_eq!(news(&db, EXPERT, visit).questions, 1);
    // The list marks the same before and after the app says it opened.
    assert_eq!(marked(&ask(&db, EXPERT, visit, None)), ["default-look"]);
    assert_eq!(open(&db, EXPERT, View::Questions, visit).questions, 0);
    assert_eq!(marked(&ask(&db, EXPERT, visit, None)), ["default-look"]);
    // Reloaded and signed in again: the mark stays, the count doesn't return.
    let reload = visit + VISIT_SECS;
    assert_eq!(open(&db, EXPERT, View::Questions, reload).questions, 0);
    assert_eq!(marked(&ask(&db, EXPERT, reload, None)), ["default-look"]);
    // The next visit has nothing new.
    let next = reload + VISIT_SECS + 1;
    assert_eq!(marked(&ask(&db, EXPERT, next, None)), [] as [&str; 0]);
    open(&db, EXPERT, View::Questions, next);
    assert_eq!(marked(&ask(&db, EXPERT, next, None)), [] as [&str; 0]);
}

#[test]
fn a_question_added_by_a_deploy_is_new_until_the_visit_after() {
    let db = Sqlite::new();
    open(&db, EXPERT, View::Questions, NOW);
    // As if this deploy added `default-look`, whatever day it was asked.
    let mut seen = String::from("{");
    for q in bank::questions().unwrap() {
        if q.id != "default-look" {
            let _ = write!(seen, "\"{}\":{NOW},", q.id);
        }
    }
    let seen = format!("{}}}", seen.trim_end_matches(','));
    db.write_sql(&format!(
        "UPDATE blue_eel_expert_opened SET questions = '{seen}'"
    ));
    let visit = NOW + DAY;
    assert_eq!(news(&db, EXPERT, visit).questions, 1);
    assert_eq!(open(&db, EXPERT, View::Questions, visit).questions, 0);
    let page = ask(&db, EXPERT, visit + 1, None);
    assert_eq!(marked(&page), ["default-look"]);
    let later = visit + DAY;
    assert_eq!(marked(&ask(&db, EXPERT, later, None)), [] as [&str; 0]);
}

#[test]
fn a_question_closed_unseen_is_new_for_its_outcome() {
    let db = Sqlite::new();
    open(&db, EXPERT, View::Questions, NOW);
    let close = Action::Close {
        question: "default-look".into(),
        outcome: "Keep it".into(),
        name: "Jim".into(),
    };
    ask(&db, ADMIN, NOW + 10, Some(&close));
    let page = ask(&db, EXPERT, NOW + DAY, None);
    assert_eq!(marked(&page), ["default-look"]);
    let q = page.questions.iter().find(|q| q.has_news()).unwrap();
    assert!(!q.new && q.outcome.as_ref().unwrap().new);
    assert_eq!(news(&db, ADMIN, NOW + DAY).answers, 0);
}

#[test]
fn a_note_taken_up_or_done_is_new_to_its_author_only() {
    let db = Sqlite::new();
    let id = note(&db, EXPERT, NOW, Some(&wrote("Too wide"))).notes[0]
        .id
        .clone();
    let other = Author {
        sub: "auth0|other",
        admin: false,
    };
    for who in [EXPERT, ADMIN, other] {
        open(&db, who, View::Feedback, NOW + 1);
    }
    let done = NoteAction::SetState {
        id,
        state: State::Done,
        done_in: Some("v2".into()),
    };
    note(&db, ADMIN, NOW + 10, Some(&done));
    assert_eq!(news(&db, EXPERT, NOW + 20).feedback, 1);
    assert_eq!(news(&db, EXPERT, NOW + 20).notes, 0);
    assert_eq!(news(&db, ADMIN, NOW + 20).feedback, 0);
    assert_eq!(news(&db, other, NOW + 20).feedback, 0);
    let page = note(&db, EXPERT, NOW + DAY, None);
    assert!(page.notes[0].moved && !page.notes[0].new);
    // Opening Feedback says nothing about Questions.
    let after = open(&db, EXPERT, View::Feedback, NOW + DAY);
    assert_eq!((after.feedback, after.questions), (0, asked()));
}

#[test]
fn one_row_a_view_and_none_once_they_are_removed() {
    let db = Sqlite::new();
    for at in [NOW, NOW + DAY] {
        open(&db, EXPERT, View::Questions, at);
        open(&db, EXPERT, View::Feedback, at);
    }
    open(&db, ADMIN, View::Feedback, NOW);
    assert_eq!(db.count("blue_eel_expert_opened"), 3);
    run(crate::asks::after_admin(
        Some(&db),
        r#"{"action":"remove","sub":"auth0|expert"}"#,
        NOW,
    ));
    assert_eq!(db.count("blue_eel_expert_opened"), 1);
    assert!(!db.dump("blue_eel_expert_opened").contains("expert"));
}

#[test]
fn only_a_view_with_news_can_be_opened() {
    let db = Sqlite::new();
    for body in [
        "",
        r#"{"opened":"letters"}"#,
        r#"{"opened":"feedback","sub":"auth0|owner"}"#,
    ] {
        assert_eq!(run(handle(&db, EXPERT.sub, "POST", body, NOW)).status, 400);
    }
    assert_eq!(db.count("blue_eel_expert_opened"), 0);
}
