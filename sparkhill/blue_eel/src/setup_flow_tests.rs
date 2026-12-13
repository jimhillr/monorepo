//! A domain expert's setup link opened on a learner's device
//! (`setup.rs`), on the pretend device (`test_device.rs`).

use crate::SettingsSaved;
use crate::components::setup_prompt::SetupPrompt;
use crate::look::LOOK;
use crate::modes::{self, LETTER_SET, LIVE_FEEDBACK, TRACING_CHECK};
use crate::setup;
use crate::test_device::{Screen, assert_has};
use dioxus::prelude::*;

/// The prompt, with a count of the saves it asked for.
#[component]
fn Opened() -> Element {
    let saves = use_context_provider(|| SettingsSaved(Signal::new(0))).0;
    rsx! {
        SetupPrompt {}
        p { id: "saves", "saved {saves} times" }
    }
}

/// A device opened at `fragment`, where Ada (the current learner) and Bo
/// have practiced.
fn opened_at(fragment: &str) -> Screen {
    Screen::new(
        Opened,
        (),
        &[
            (setup::READ_FRAGMENT_JS.to_string(), fragment.to_string()),
            (
                setup::known_learners_js(),
                r#"["Ada", "Bo", "Ada"]"#.to_string(),
            ),
        ],
    )
}

const LINK: &str = "#setup=v1;tracing-check=curves;live-feedback=on;letters=ideal;admin=on";

#[test]
fn a_setup_link_says_what_it_sets_and_asks_which_learner() {
    let screen = opened_at(LINK);
    let html = screen.html().replace("&#39;", "'");
    assert_has(
        &html,
        &[
            "Set up Blue Eel for a learner",
            "<b>Check: curves</b>",
            "<b>While drawing: on</b>",
            "<b>Letters: v2 (latest)</b>",
            "<option value=\"Ada\" selected=true>Ada</option>",
            "<option value=\"Bo\">Bo</option>",
            ">Save for Ada</button>",
            "nothing is sent anywhere",
        ],
    );
    assert!(!html.contains("admin"), "{html}");
    assert!(!html.contains(LOOK.name), "the link doesn't set the look");
}

#[test]
fn saving_keeps_the_choices_for_the_learner_picked() {
    let mut screen = opened_at(LINK);
    screen.pick("learner", "Bo");
    assert_has(&screen.html(), &[">Save for Bo</button>"]);
    screen.submit("Which learner?");
    assert!(screen.ran(&modes::save_choice_js(&TRACING_CHECK, "Bo", "curves")));
    assert!(screen.ran(&modes::save_choice_js(&LIVE_FEEDBACK, "Bo", "on")));
    assert!(screen.ran(&modes::save_choice_js(&LETTER_SET, "Bo", "v2")));
    assert!(!screen.ran_containing("blueeel.mode.tracing-check.Ada"));
    assert!(!screen.ran_containing("admin"));
    // The link is taken off the address, the page reads the new modes,
    // and the prompt closes.
    assert!(screen.ran(setup::CLEAR_FRAGMENT_JS));
    let html = screen.html();
    assert_has(&html, &["saved 1 times"]);
    assert!(!html.contains("Set up Blue Eel"), "{html}");
}

#[test]
fn a_new_learner_is_named_before_saving() {
    let mut screen = opened_at(LINK);
    screen.pick("learner", "");
    assert_has(
        &screen.html(),
        &["New learner&#39;s name", "disabled=true", ">Save</button>"],
    );
    screen.type_in("new-learner", " Cy ");
    assert_has(&screen.html(), &[">Save for Cy</button>"]);
    screen.submit("Which learner?");
    assert!(screen.ran(&modes::save_choice_js(&TRACING_CHECK, "Cy", "curves")));
}

#[test]
fn not_now_saves_nothing_but_clears_the_link() {
    let mut screen = opened_at(LINK);
    screen.click("Not now");
    assert!(!screen.ran_containing("localStorage.setItem"));
    assert!(screen.ran(setup::CLEAR_FRAGMENT_JS));
    let html = screen.html();
    assert_has(&html, &["saved 0 times"]);
    assert!(!html.contains("Set up Blue Eel"), "{html}");
}

#[test]
fn any_other_address_shows_nothing_and_reads_no_learners() {
    for fragment in ["", "#top", "#setup=v2;look=classic", "#setup=v1;admin=on"] {
        let screen = opened_at(fragment);
        assert!(!screen.html().contains("Set up Blue Eel"), "{fragment}");
        assert!(!screen.ran(&setup::known_learners_js()), "{fragment}");
        assert!(!screen.ran(setup::CLEAR_FRAGMENT_JS), "{fragment}");
        // It waits for a link opened later in the same tab.
        assert!(screen.ran(setup::NEXT_FRAGMENT_JS), "{fragment}");
    }
}
