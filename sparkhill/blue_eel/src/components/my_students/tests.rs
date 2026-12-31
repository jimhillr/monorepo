//! My students rendered natively, from the Worker's `tests/programs-wire.json`.

use super::*;
use crate::programs::wire::ProgramsPage;

const WIRE: &str = include_str!("../../../../blue_eel_manage_worker/tests/programs-wire.json");

fn page() -> ProgramsPage {
    serde_json::from_value(serde_json::from_str::<serde_json::Value>(WIRE).unwrap()["page"].clone())
        .unwrap()
}

#[component]
fn Harness(page: ProgramsPage) -> Element {
    rsx! {
        StudentsPanel {
            origin: "https://blue-eel.jimhillr.com".to_owned(),
            grants: Ok(crate::test_worker::no_grants()),
            desk: Desk {
                busy: false,
                said: None,
                programs: page,
                on_program: EventHandler::new(|_| {}),
                on_grant: EventHandler::new(|_| {}),
                on_start: EventHandler::new(|_| {}),
            },
            on_copy: |_| {},
        }
    }
}

fn render(page: ProgramsPage) -> String {
    let mut dom = VirtualDom::new_with_props(Harness, HarnessProps { page });
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom).replace("&#39;", "'")
}

#[component]
fn AboutHarness() -> Element {
    rsx! { AboutYou { notice: 7, items: Vec::new(), confirmed: false, busy: false, error: None, on_action: |_| {} } }
}

#[test]
fn a_new_educator_is_asked_about_themselves_first() {
    let mut dom = VirtualDom::new(AboutHarness);
    dom.rebuild_in_place();
    let html = dioxus_ssr::render(&dom).replace("&#39;", "'");
    for words in [
        ">Set up your page</h2>",
        "Step 1 of 3: About you",
        "What year were you born?",
        "Check it before you continue",
        "Continuing says you teach",
        "Step 2 of 3: Make a program",
        "Step 3 of 3: Share it",
    ] {
        assert!(html.contains(words), "{words}: {html}");
    }
}

#[test]
fn before_any_program_the_educator_makes_one_first() {
    let mut empty = page();
    empty.programs.clear();
    empty.learners.clear();
    let html = render(empty);
    assert!(html.contains("Step 1 of 3, about you: done."));
    assert!(html.contains("Step 2 of 3: Make a program"));
    assert!(html.contains(">Make the program</button>"));
    assert!(html.find("Step 2 of 3") < html.find(">Your students<"));
    // With nobody linked, the empty state says what comes next.
    assert!(html.contains("Nobody shares a learner with you yet."));
}

#[test]
fn a_program_is_tried_here_and_shared_as_a_link_with_no_name_in_it() {
    let html = render(page());
    assert!(html.contains(">Your programs</h2>"));
    assert!(html.contains("b, d, bed, with Freeform."));
    assert!(
        html.contains(r#"href="/word?practice=b,d,bed&#38;tech=Freeform""#),
        "{html}"
    );
    assert!(html.contains(">Try it here</a>"));
    assert!(html.contains("Share it as a link"));
    assert!(html.contains(
        r#"value="https://blue-eel.jimhillr.com/word?practice=b,d,bed&#38;tech=Freeform""#
    ));
    assert!(html.contains(">Change</button>") && html.contains(">Remove</button>"));
    assert!(!html.contains("Week 1&amp;") && !html.contains("Robin&amp;"));
}

#[test]
fn the_page_lists_each_learner_with_their_program_to_change() {
    let html = render(page());
    assert!(html.contains(">Robin</h3>") && html.contains(">Kit</h3>"));
    assert!(html.contains("Your learner. Practicing: Week 1."));
    assert!(
        html.contains("Shared with you by their guardian. Practicing: Blue Eel's usual course.")
    );
    assert!(html.contains("Program for Kit"));
}

#[test]
fn another_adults_program_reads_true_and_cant_be_picked() {
    let mut theirs = page();
    if let Some(p) = theirs.learners[0].program.as_mut() {
        p.id = "p9".into();
        p.name = "Home letters".into();
        p.mine = false;
    }
    let html = render(theirs);
    assert!(html.contains("Practicing: Home letters."));
    assert!(html.contains("Home letters (set by someone else)"));
}
