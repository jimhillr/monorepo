//! The Questions page on given questions, rendered with SSR.

use dioxus::prelude::*;

use super::view::{asked_on, lab_setup, lab_words, open_words};
use super::wire::{About, Answer, LabChoice, Outcome, Question, QuestionsPage, Reply};
use super::{Questions, QuestionsView};

/// The Worker's file of the JSON both sides use.
const WIRE: &str = include_str!("../../../../blue_eel_manage_worker/tests/questions-wire.json");

fn question(id: &str, about: About) -> Question {
    Question {
        id: id.into(),
        asked: "2026-12-22".into(),
        about,
        words: format!("Question {id}?"),
        choices: vec!["Helps".into(), "Distracts".into()],
        lab: match about {
            About::Letters => Vec::new(),
            About::Practice | About::Look => vec![LabChoice {
                mode: "live-feedback".into(),
                choice: "on".into(),
            }],
        },
        version: (about == About::Letters).then(|| "v2".into()),
        new: false,
        outcome: None,
        answers: Vec::new(),
    }
}

fn page(admin: bool) -> QuestionsPage {
    let mut answered = question("q1", About::Practice);
    answered.answers.push(Answer {
        new: false,
        practice: None,
        id: "a1".into(),
        choice: Some("Distracts".into()),
        text: "Orange is a lot".into(),
        author: "Ana".into(),
        at: 1_797_033_600,
        replies: vec![Reply {
            new: false,
            text: "Agreed".into(),
            author: "Jim".into(),
            at: 1_797_120_000,
        }],
    });
    let mut closed = question("q3", About::Look);
    closed.outcome = Some(Outcome {
        new: false,
        text: "Keep the classic look".into(),
        by: "Jim".into(),
        at: 1_797_120_000,
    });
    QuestionsPage {
        questions: vec![answered, question("q2", About::Letters), closed],
        may_close: admin,
    }
}

#[component]
fn Harness(page: Option<Result<QuestionsPage, String>>) -> Element {
    let page = use_signal(|| page.clone());
    let busy = use_signal(|| false);
    let notice = use_signal(|| None);
    use_context_provider(|| Questions {
        page,
        busy,
        notice,
        token: "t".into(),
        name: "Ana".into(),
    });
    rsx! { QuestionsView {} }
}

fn render(page: Option<Result<QuestionsPage, String>>) -> String {
    let mut dom = VirtualDom::new_with_props(Harness, HarnessProps { page });
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom).replace("&#39;", "'")
}

#[test]
fn the_wire_file_reads_with_the_apps_copy_of_the_types() {
    #[derive(serde::Deserialize)]
    struct Wire {
        page: QuestionsPage,
        actions: Vec<super::wire::Action>,
    }
    let wire: Wire = match serde_json::from_str(WIRE) {
        Ok(wire) => wire,
        Err(error) => panic!("tests/questions-wire.json: {error}"),
    };
    assert_eq!(wire.page.questions.len(), 3);
    assert_eq!(wire.actions.len(), 4);
}

#[test]
fn the_apps_wire_types_are_the_workers() {
    let body = |file: &'static str| file.split_once("use serde").map(|(_, b)| b);
    assert_eq!(
        body(include_str!("wire.rs")),
        body(include_str!(
            "../../../../blue_eel_manage_worker/src/questions/wire.rs"
        )),
        "copy ../blue_eel_manage_worker/src/questions/wire.rs below its doc comment"
    );
}

#[test]
fn an_expert_sees_open_questions_then_answered_ones() {
    let html = render(Some(Ok(page(false))));
    assert!(html.contains("<h1>Questions</h1>"));
    assert!(html.contains("2 open questions"));
    let Some((open, answered)) = html.split_once(">Answered</h2>") else {
        panic!("no Answered section: {html}");
    };
    assert!(open.contains("Question q1?") && open.contains("Question q2?"));
    assert!(answered.contains("Question q3?") && answered.contains("Keep the classic look"));
    assert!(answered.contains("Jim, Dec 13, 2026"));
    assert!(html.contains("Asked Dec 22, 2026"));
    // The answer, its choice and its reply.
    assert!(open.contains(">Distracts</span>") && open.contains("Orange is a lot"));
    assert!(open.contains("Ana, Dec 12, 2026") && open.contains("Agreed"));
    // Each open question takes an answer: a choice and words.
    assert_eq!(open.matches("Send answer").count(), 2);
    assert!(open.contains("type=\"radio\"") && open.contains("In your own words"));
    assert!(html.contains("Never write about a learner here."));
    assert!(
        !answered.contains("Send answer"),
        "a closed question takes none"
    );
    // What each opens.
    assert!(open.contains("Try it in the Practice lab"));
    assert!(open.contains("Open the letters at v2"));
    assert!(open.contains("While drawing: on"));
    // Only the admin closes and reopens.
    assert!(!html.contains("Close the question") && !html.contains("Reopen"));
}

#[test]
fn the_admin_closes_an_open_question_and_reopens_a_closed_one() {
    let html = render(Some(Ok(page(true))));
    let Some((open, answered)) = html.split_once(">Answered</h2>") else {
        panic!("no Answered section: {html}");
    };
    assert_eq!(open.matches("Close the question").count(), 2);
    assert!(open.contains("Outcome, in your own words"));
    assert!(answered.contains("Reopen") && !answered.contains("Close the question"));
}

#[test]
fn no_open_questions_says_so() {
    let mut page = page(false);
    page.questions.retain(|q| q.outcome.is_some());
    let html = render(Some(Ok(page)));
    assert!(html.contains("0 open questions") && html.contains("No open questions right now."));
}

#[test]
fn loading_and_failing_say_what_is_happening() {
    assert!(render(None).contains("Loading the questions"));
    let failed = render(Some(Err("Your sign-in has run out.".into())));
    assert!(failed.contains("role=\"alert\"") && failed.contains("sign-in has run out"));
}

#[test]
fn nothing_links_to_a_forge_names_an_account_or_a_to_do() {
    let html = render(Some(Ok(page(true))));
    assert!(!html.contains("github") && !html.contains("gitlab"));
    assert!(!html.contains("auth0|") && !html.contains("issues/"));
}

#[test]
fn each_question_opens_what_it_is_about() {
    let practice = question("p", About::Practice);
    assert_eq!(open_words(&practice), "Try it in the Practice lab");
    let setup = lab_setup(&practice);
    assert_eq!(setup.choices.len(), 1);
    assert_eq!(setup.choices[0].0.key, "live-feedback");
    assert_eq!(setup.choices[0].1, "on");
    // A choice Blue Eel doesn't declare is left out, not guessed.
    let mut odd = practice.clone();
    odd.lab.push(LabChoice {
        mode: "colour".into(),
        choice: "pink".into(),
    });
    assert_eq!(lab_setup(&odd).choices.len(), 1);
    assert_eq!(lab_words("colour", "pink"), "colour: pink");
    assert_eq!(lab_words("look", "design-system"), "Look: design-system");
    let letters = question("l", About::Letters);
    assert!(open_words(&letters).starts_with("Open the letters at v2"));
    assert_eq!(asked_on("2026-12-22"), "Dec 22, 2026");
    assert_eq!(asked_on("someday"), "someday");
}

#[test]
fn each_new_thing_is_marked_and_nothing_else() {
    assert!(!render(Some(Ok(page(true)))).contains("news-mark"));
    let mut news = page(false);
    news.questions[0].new = true;
    news.questions[0].answers[0].new = true;
    news.questions[0].answers[0].replies[0].new = true;
    assert_eq!(render(Some(Ok(news))).matches("news-mark").count(), 3);
}
