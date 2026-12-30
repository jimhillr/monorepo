//! The questions route on SQLite, the engine D1 runs, through the same
//! `product_db` statements the Worker sends, and the questions file's
//! rules.

use super::bank;
use super::wire::{About, Action, QuestionsPage};
use super::{Author, handle};
use crate::access::tests::{NOW, run};
use crate::feedback::tests::{Sqlite, practice};

const EXPERT: Author = Author {
    sub: "auth0|expert",
    admin: false,
};

const ADMIN: Author = Author {
    sub: "auth0|owner",
    admin: true,
};

fn get(db: &Sqlite, who: Author) -> QuestionsPage {
    let answer = run(handle(db, who, "GET", "", NOW));
    assert_eq!(answer.status, 200, "{}", answer.body);
    serde_json::from_str(&answer.body).unwrap()
}

fn post(db: &Sqlite, who: Author, action: &Action) -> (u16, String) {
    let body = serde_json::to_string(action).unwrap();
    let answer = run(handle(db, who, "POST", &body, NOW));
    (answer.status, answer.body)
}

fn answer(question: &str, choice: Option<&str>, text: &str) -> Action {
    Action::Answer {
        question: question.into(),
        choice: choice.map(str::to_owned),
        text: text.into(),
        name: "Ana".into(),
        practice: None,
    }
}

#[test]
fn an_answer_sent_from_a_practice_page_keeps_its_setup() {
    let db = Sqlite::new();
    let from = |on_screen| Action::Answer {
        question: "live-feedback-and-hints".into(),
        choice: Some("Helps".into()),
        text: String::new(),
        name: "Ana".into(),
        practice: Some(practice(on_screen)),
    };
    // A learner's name practiced as a word is refused, as on a note.
    assert_eq!(post(&db, EXPERT, &from(Some("Zoe"))).0, 400);
    let (status, body) = post(&db, EXPERT, &from(Some("b")));
    assert_eq!(status, 200, "{body}");
    let page = get(&db, ADMIN);
    let q = page
        .questions
        .iter()
        .find(|q| q.id == "live-feedback-and-hints")
        .unwrap();
    assert_eq!(q.answers.len(), 1);
    assert_eq!(q.answers[0].practice, Some(practice(Some("b"))));
}

#[test]
fn the_questions_file_keeps_its_rules() {
    let asked = bank::questions().unwrap();
    assert!(asked.len() >= 3, "the first three questions");
    // Each to-do it names is in the repo, so an answer leads somewhere.
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../");
    for q in &asked {
        assert!(
            std::path::Path::new(root).join(&q.todo).is_file(),
            "{}: {} isn't in the repo",
            q.id,
            q.todo
        );
    }
}

#[test]
fn a_question_that_breaks_a_rule_is_refused() {
    let one = |extra: &str| {
        format!(
            "[[question]]\nid = \"q\"\nasked = \"2026-12-22\"\nwords = \"Why?\"\ntodo = \"a/b.md\"\n{extra}"
        )
    };
    assert!(bank::read(&one("about = \"look\"\nlab = { look = \"design-system\" }")).is_ok());
    for (extra, why) in [
        ("about = \"look\"", "sets up the lab"),
        (
            "about = \"look\"\nlab = { look = \"pink\" }",
            "choice the mode",
        ),
        (
            "about = \"look\"\nlab = { colour = \"on\" }",
            "doesn't declare",
        ),
        ("about = \"letters\"\nversion = \"v9\"", "lettering version"),
        (
            "about = \"letters\"\nversion = \"v2\"\nchoices = [\"a\", \"b\", \"c\", \"d\", \"e\", \"f\"]",
            "at most 5",
        ),
        (
            "about = \"letters\"\nversion = \"v2\"\nchoices = [\"a\", \"a\"]",
            "once",
        ),
        (
            "about = \"letters\"\nversion = \"v2\"\nlearner = \"Ava\"",
            "unknown field",
        ),
    ] {
        let refused = bank::read(&one(extra)).unwrap_err();
        assert!(refused.contains(why), "{extra}: {refused}");
    }
    let twice = format!(
        "{}\n{}",
        one("about = \"letters\"\nversion = \"v2\""),
        one("about = \"letters\"\nversion = \"v2\"")
    );
    assert!(bank::read(&twice).unwrap_err().contains("twice"));
    let bad_id = one("about = \"letters\"\nversion = \"v2\"").replace("id = \"q\"", "id = \"Q 1\"");
    assert!(bank::read(&bad_id).unwrap_err().contains("kebab"));
}

#[test]
fn an_expert_sees_every_question_open_with_what_to_open() {
    let db = Sqlite::new();
    let page = get(&db, EXPERT);
    assert!(!page.may_close);
    let asked = bank::questions().unwrap();
    assert_eq!(page.questions.len(), asked.len());
    let look = page
        .questions
        .iter()
        .find(|q| q.id == "default-look")
        .unwrap();
    assert_eq!(look.about, About::Look);
    assert_eq!(look.lab[0].mode, "look");
    assert_eq!(look.lab[0].choice, "design-system");
    let letters = page
        .questions
        .iter()
        .find(|q| q.about == About::Letters)
        .unwrap();
    assert_eq!(letters.version.as_deref(), Some("v2"));
    assert!(
        page.questions
            .iter()
            .all(|q| q.outcome.is_none() && q.answers.is_empty())
    );
    // The to-do paths stay in the repo, never in the app.
    let raw = run(handle(&db, EXPERT, "GET", "", NOW)).body;
    assert!(!raw.contains("issues/") && !raw.contains("todo"));
}

#[test]
fn an_expert_answers_and_another_replies() {
    let db = Sqlite::new();
    let (status, body) = post(
        &db,
        EXPERT,
        &answer(
            "live-feedback-and-hints",
            Some("Distracts"),
            "  Orange is a lot for a 5-year-old.  ",
        ),
    );
    assert_eq!(status, 200, "{body}");
    let page: QuestionsPage = serde_json::from_str(&body).unwrap();
    let q = &page
        .questions
        .iter()
        .find(|q| q.id == "live-feedback-and-hints")
        .unwrap();
    assert_eq!(q.answers.len(), 1);
    let a = &q.answers[0];
    assert_eq!(a.choice.as_deref(), Some("Distracts"));
    assert_eq!(a.text, "Orange is a lot for a 5-year-old.");
    assert_eq!((a.author.as_str(), a.at), ("Ana", NOW));

    let reply = Action::Reply {
        answer: a.id.clone(),
        text: "Agreed".into(),
        name: "Jim".into(),
    };
    assert_eq!(post(&db, ADMIN, &reply).0, 200);
    let page = get(&db, EXPERT);
    let q = page
        .questions
        .iter()
        .find(|q| q.id == "live-feedback-and-hints")
        .unwrap();
    assert_eq!(q.answers[0].replies[0].text, "Agreed");
    assert_eq!(q.answers[0].replies[0].author, "Jim");
    // Both changes are in the append-only history, under the question.
    assert_eq!(db.count("blue_eel_feedback_history"), 2);
    assert!(
        db.dump("blue_eel_feedback_history")
            .contains("question:live-feedback-and-hints")
    );
}

#[test]
fn a_choice_alone_is_an_answer_but_nothing_at_all_is_not() {
    let db = Sqlite::new();
    assert_eq!(
        post(&db, EXPERT, &answer("default-look", Some("Not sure"), "")).0,
        200
    );
    for (action, words) in [
        (answer("default-look", None, "  "), "write something first"),
        (answer("default-look", Some("Pink"), "Hm"), "pick one of"),
        (answer("default-look", None, &"x".repeat(1001)), "1,000"),
    ] {
        let (status, body) = post(&db, EXPERT, &action);
        assert_eq!(status, 400, "{action:?}");
        assert!(body.contains(words), "{body}");
    }
    let (status, _) = post(&db, EXPERT, &answer("what-colour", None, "Blue"));
    assert_eq!(status, 404);
    let reply = Action::Reply {
        answer: "gone".into(),
        text: "Hi".into(),
        name: "Ana".into(),
    };
    assert_eq!(post(&db, EXPERT, &reply).0, 404);
    assert_eq!(db.count("blue_eel_question_answers"), 1);
    let bad = run(handle(&db, EXPERT, "POST", "{\"action\":\"delete\"}", NOW));
    assert_eq!(bad.status, 400);
}

#[test]
fn only_the_admin_closes_and_reopens_and_a_closed_question_takes_no_answers() {
    let db = Sqlite::new();
    let close = Action::Close {
        question: "default-look".into(),
        outcome: "Keep classic for now; revisit in January.".into(),
        name: "Jim".into(),
    };
    let (status, body) = post(&db, EXPERT, &close);
    assert_eq!(status, 403);
    assert!(body.contains("only the admin"));
    assert_eq!(post(&db, ADMIN, &close).0, 200);

    let page = get(&db, EXPERT);
    let last = page.questions.last().unwrap();
    assert_eq!(last.id, "default-look", "closed questions come last");
    let outcome = last.outcome.as_ref().unwrap();
    assert_eq!(outcome.text, "Keep classic for now; revisit in January.");
    assert_eq!((outcome.by.as_str(), outcome.at), ("Jim", NOW));

    let (status, body) = post(&db, EXPERT, &answer("default-look", Some("Not sure"), ""));
    assert_eq!(status, 409);
    assert!(body.contains("closed"));

    // Closing again changes the words; reopening takes the outcome away.
    let again = Action::Close {
        question: "default-look".into(),
        outcome: "Design system look from v3.".into(),
        name: "Jim".into(),
    };
    assert_eq!(post(&db, ADMIN, &again).0, 200);
    assert_eq!(db.count("blue_eel_question_outcomes"), 1);
    let reopen = Action::Reopen {
        question: "default-look".into(),
    };
    assert_eq!(post(&db, EXPERT, &reopen).0, 403);
    assert_eq!(post(&db, ADMIN, &reopen).0, 200);
    assert!(
        get(&db, EXPERT)
            .questions
            .iter()
            .all(|q| q.outcome.is_none())
    );
    assert_eq!(
        post(&db, EXPERT, &answer("default-look", Some("Not sure"), "")).0,
        200
    );
    let empty = Action::Close {
        question: "default-look".into(),
        outcome: " ".into(),
        name: "Jim".into(),
    };
    assert_eq!(post(&db, ADMIN, &empty).0, 400);
    let history = db.dump("blue_eel_feedback_history");
    for change in ["closed", "reopened", "answered"] {
        assert!(history.contains(change), "{change}");
    }
}

#[test]
fn a_full_day_keeps_nothing_and_says_so() {
    let db = Sqlite::with_budget(1);
    let (status, body) = post(&db, EXPERT, &answer("default-look", Some("Not sure"), ""));
    assert_eq!(status, 503);
    assert!(body.contains("tomorrow"));
    assert_eq!(db.count("blue_eel_question_answers"), 0);
}

/// The page and actions the app reads, in `tests/questions-wire.json`;
/// the app's copy of the types reads the same file.
#[test]
fn the_wire_file_is_what_the_worker_sends_and_reads() {
    #[derive(serde::Deserialize)]
    struct Wire {
        actions: Vec<Action>,
        page: QuestionsPage,
    }
    let wire: Wire = serde_json::from_str(include_str!("../../tests/questions-wire.json")).unwrap();
    assert_eq!(wire.actions.len(), 4);
    assert!(wire.page.questions.iter().any(|q| q.outcome.is_some()));
    let again: QuestionsPage =
        serde_json::from_value(serde_json::to_value(&wire.page).unwrap()).unwrap();
    assert_eq!(again, wire.page);
}

/// The load evals read answers the page shows: each seeded answer is to a
/// question there is, and the one they answer is still open.
#[test]
fn the_load_evals_seed_answers_to_real_questions() {
    let seed = include_str!("../../perf/seed.sql");
    let ids: Vec<String> = bank::questions()
        .unwrap()
        .into_iter()
        .map(|q| q.id)
        .collect();
    for id in [
        "live-feedback-and-hints",
        "letters-newest-version",
        "default-look",
    ] {
        assert!(seed.contains(id), "{id} left perf/seed.sql");
        assert!(ids.iter().any(|q| q == id), "{id} is no question any more");
    }
}
