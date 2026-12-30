//! Learners and teachers using the app on a pretend device
//! (`test_device.rs`): what they see after each press, and what the app
//! keeps on the device.

use crate::components::practice::{CHECK_STARTED_JS, Practice};
use crate::components::settings_form::SettingsForm;
use crate::look::LOOK;
use crate::modes::{self, ALIGNED, LETTER_SET, LETTERS_FONT, LIVE_FEEDBACK, TRACING_CHECK};
use crate::place::{self, Place};
use crate::settings;
use crate::state::AppState;
use crate::technique::Technique;
use crate::test_device::{Screen, app_at, assert_has};
use crate::{SettingsSaved, look};
use dioxus::prelude::*;

/// Ada's saved settings: her name, and `technique`.
fn ada(technique: &str) -> (String, String) {
    (
        settings::load_js(),
        format!(r#"{{"student":"Ada","sequence":"","technique":"{technique}"}}"#),
    )
}

/// Ada's saved choice for one of the experts' modes.
fn ada_chose(mode: &modes::ModeDeclaration, choice: &str) -> (String, String) {
    (modes::load_choice_js(mode, "Ada"), choice.to_string())
}

/// Where Ada is in the course.
fn ada_is_at(place: &Place) -> (String, String) {
    (
        crate::progress::load_js(&place::key("Ada")),
        serde_json::to_string(place).unwrap_or_default(),
    )
}

/// The letter level's practice, as its page shows it.
#[component]
fn LetterPractice() -> Element {
    use_context_provider(|| SettingsSaved(Signal::new(0)));
    let state = use_signal(|| AppState::new("letter"));
    rsx! { Practice { state, level: "letter".to_string() } }
}

fn practice(answers: &[(String, String)]) -> Screen {
    Screen::new(LetterPractice, (), answers)
}

#[test]
fn a_new_learner_watches_then_traces_the_first_letter() {
    let mut screen = practice(&[]);
    screen.click("Start");
    let html = screen.html();
    assert_has(
        &html,
        &[
            "<span>Try </span><b>b</b>",
            "<span class=\"practice-how\">Have fun!</span>",
            ">I&#39;m Ready to Try</button>",
        ],
    );
    // The demonstration plays, and the learner's place is kept.
    assert!(screen.ran_containing(r#"["canvas.init","eel-canvas"]"#));
    assert!(
        screen.ran(
            &Place::round("letter", Technique::Tracing)
                .save_js(&place::key(crate::progress::DEFAULT_LEARNER))
        )
    );

    screen.click("Ready to Try");
    assert_has(
        &screen.html(),
        &[
            "<span class=\"practice-how\">Trace from the green dot, then press Done.</span>",
            "aria-pressed=\"false\">Hide dots</button>",
            "class=\"practice-done\"><span class=\"eel-icon\"><svg xmlns=\"http://www.w3.org/2000/svg\" class=\"ds-icon ds-icon-check\"",
            // The word is there to read, not only for a screen reader.
            "<span>Done</span></button>",
        ],
    );
    assert!(screen.ran_containing(r#"["canvas.startRecording"]"#));

    screen.click("Hide dots");
    assert_has(
        &screen.html(),
        &[
            "aria-pressed=\"true\">Show dots</button>",
            // No dots on the canvas, so none in the line.
            "<span class=\"practice-how\">Write it, then press Done.</span>",
        ],
    );
}

#[test]
fn try_a_letter_shows_the_first_letter_at_once() {
    let mut screen = app_at("/", &[]);
    screen.click("Try a letter");
    // The pretend device stops before the new page's own effects; opening the
    // menu runs them.
    screen.click("Menu");
    assert_has(
        &screen.html(),
        &[
            "<span>Try </span><b>b</b>",
            ">I&#39;m Ready to Try</button>",
        ],
    );
    // Only that once: a level from the menu waits for Start, as a link does.
    screen.click("Word Practice");
    assert_has(
        &screen.html(),
        &["<span>Welcome!</span>", ">Start</button>"],
    );
}

#[test]
fn a_tracing_that_misses_asks_for_another_try_and_is_saved() {
    let mut screen = practice(&[]);
    screen.click("Start");
    screen.click("Ready to Try");
    screen.click("Done"); // with nothing drawn
    let html = screen.html();
    // Still on b, asked to try again.
    assert_has(&html, &["<b>b</b>", "<span>Done</span></button>"]);
    assert!(!html.contains("press Done"), "{html}");
    // Drawing again without the dots keeps what it said about the miss.
    screen.click("Hide dots");
    assert!(!screen.html().contains("press Done"));
    assert!(screen.ran_containing(r#"["speed.checkTapped"]"#));
    assert!(screen.ran_containing(r#"["speed.checkAnswered"]"#));
    assert!(screen.ran_containing("blueeel.progress"));
}

#[test]
fn only_the_first_letter_says_how_to_begin() {
    let mut screen = practice(&[]);
    screen.click("Start");
    screen.click("Ready to Try");
    for _ in 0..crate::state::RETRY_LIMIT {
        screen.click("Done"); // with nothing drawn
    }
    screen.click("Ready to Try");
    let html = screen.html();
    assert_has(&html, &["<b>c</b>", "<span>Begin!</span>"]);
    assert!(!html.contains("press Done"), "{html}");
}

#[test]
fn the_card_s_line_is_a_status_region_from_the_first_paint() {
    let mut screen = practice(&[]);
    let start = "<div role=\"status\"><span>Press Start when you are ready to begin.</span></div>";
    assert_has(&screen.html(), &[start]);
    screen.click("Start");
    screen.click("Ready to Try");
    screen.click("Done"); // with nothing drawn
    assert_has(
        &screen.html(),
        &["<div role=\"status\"><span>Try again!</span></div>"],
    );
}

#[test]
fn practicing_a_link_s_letters_saves_nothing() {
    let mut screen = practice(&[(
        r#"[["address.search"]]"#.to_string(),
        "?practice=hi".to_string(),
    )]);
    screen.click("Start");
    assert_has(&screen.html(), &["<b>hi</b>"]);
    assert!(!screen.ran_containing("blueeel.place"));
    assert!(!screen.ran_containing("blueeel.progress"));
}

#[test]
fn a_single_letter_missed_three_times_is_shown_again() {
    let mut screen = practice(&[(
        r#"[["address.search"]]"#.to_string(),
        "?practice=d".to_string(),
    )]);
    screen.click("Start");
    screen.click("Ready to Try");
    for _ in 0..crate::state::RETRY_LIMIT {
        screen.click("Done"); // with nothing drawn
    }
    // The only letter comes back, so the learner isn't promised another.
    let html = screen.html();
    assert_has(
        &html,
        &["<b>d</b>", "<span>Let&#39;s watch it again.</span>"],
    );
    assert!(!html.contains("another one"), "{html}");
}

#[test]
fn a_learner_who_finished_the_level_is_offered_the_next() {
    let mut screen = practice(&[
        ada("Tracing"),
        ada_is_at(&Place::finished("letter", Technique::Tracing)),
    ]);
    screen.click("Start");
    let html = screen.html();
    assert_has(
        &html,
        &[
            "You are ready for the next level!",
            "Amazing! ",
            ">Go</button>",
        ],
    );
}

#[test]
fn a_learner_carries_on_with_their_own_round() {
    let mut screen = practice(&[
        ada("Tracing"),
        ada_is_at(&Place::round("letter", Technique::Freeform)),
    ]);
    screen.click("Start");
    screen.click("Ready to Try");
    // Freeform has no dots to hide.
    let html = screen.html();
    assert!(!html.contains("Hide dots"), "{html}");
    assert_has(
        &html,
        &["<span class=\"practice-how\">Write it, then press Done.</span>"],
    );
    assert!(screen.ran(&Place::round("letter", Technique::Freeform).save_js(&place::key("Ada"))));
}

#[test]
fn an_expert_comparing_checks_sees_both_and_saves_the_tracing() {
    // A short scribble, far from any b.
    let scribble = r#"{"boundary":{"top":0,"capLine":10,"meanLine":60,"baseLine":110,"beardLine":160,"bottom":170},"path":[{"x":1,"y":2,"type":"start"},{"x":3,"y":4},{"x":5,"y":6,"type":"end"}]}"#;
    let mut screen = practice(&[
        ada("Tracing"),
        ada_chose(&TRACING_CHECK, "compare"),
        ada_chose(&LIVE_FEEDBACK, "on"),
        (CHECK_STARTED_JS.to_string(), scribble.to_string()),
    ]);
    screen.click("Start");
    assert!(screen.ran_containing(r#"["canvas.setLive",true,"#));
    assert_has(
        &screen.html(),
        &["Press <span class=\"eel-icon\"><svg", "ds-icon-check"],
    );
    screen.click("Ready to Try");
    screen.click("Done");
    let html = screen.html();
    assert_has(
        &html,
        &[
            "<b>points: </b><span>missed: ",
            "<b>curves: </b><span>missed: ",
            ">Save this tracing</button>",
        ],
    );
    // Press the panel's Save.
    screen.click("Save this tracing");
    assert_has(
        &screen.html(),
        &["role=\"status\">Saved b as Right.</span>"],
    );
    assert!(screen.ran_containing(r#"["file.saveText","blue-eel-b-right.json","#));
}

/// The Practice settings form, shown until it saves, and how often it saved.
#[component]
fn OpenSettings() -> Element {
    let saves = use_context_provider(|| SettingsSaved(Signal::new(0))).0;
    let mut open = use_signal(|| true);
    rsx! {
        if open() {
            SettingsForm { on_saved: move |()| open.set(false) }
        }
        p { id: "saves", "saved {saves} times" }
    }
}

/// The expert's Practice lab, with the save count to read.
#[component]
fn OpenLab() -> Element {
    let saves = use_context_provider(|| SettingsSaved(Signal::new(0))).0;
    rsx! {
        crate::experts::lab::LabPage {}
        p { id: "saves", "saved {saves} times" }
    }
}

#[test]
fn practice_settings_show_what_was_saved_for_the_learner() {
    let screen = Screen::new(OpenSettings, (), &[ada("Pattern")]);
    assert_has(
        &screen.html(),
        &[
            "name=\"student\" autocomplete=\"off\" maxlength=40 placeholder=\"Your name\" value=\"Ada\"",
            "<option value=\"Pattern\" selected=true>",
        ],
    );
}

#[test]
fn the_practice_lab_shows_the_modes_saved_for_the_learner() {
    let screen = Screen::new(
        OpenLab,
        (),
        &[
            ada("Pattern"),
            ada_chose(&TRACING_CHECK, "curves"),
            ada_chose(&LIVE_FEEDBACK, "on"),
            ada_chose(&LETTERS_FONT, "letters"),
            ada_chose(&LETTER_SET, "v2"),
            ada_chose(&ALIGNED, "on"),
            ada_chose(&LOOK, "design-system"),
        ],
    );
    assert_has(
        &screen.html(),
        &[
            "kept on this device for Ada",
            "<option value=\"curves\" selected=true>",
            "<option value=\"letters\" selected=true>",
            "<option value=\"v2\" selected=true>",
            "<option value=\"design-system\" selected=true>",
            "Lettering version v2",
        ],
    );
}

#[test]
fn saving_a_new_technique_keeps_every_choice_and_starts_the_round_again() {
    let mut screen = Screen::new(
        OpenSettings,
        (),
        &[ada("Pattern"), ada_chose(&TRACING_CHECK, "curves")],
    );
    screen.submit("Student");
    // Saved as loaded: the settings. The modes are the Practice lab's, so
    // Practice settings leaves Ada's alone.
    let kept = settings::Settings::parse(&ada("Pattern").1);
    assert!(screen.ran(&kept.save_js()));
    assert!(!screen.ran_containing("blueeel.mode."));
    // The technique didn't change, so Ada's round stays.
    assert!(!screen.ran(&place::reset_round_js(&place::key("Ada"))));
    // It saved once, and closed.
    let html = screen.html();
    assert_has(&html, &["saved 1 times"]);
    assert!(!html.contains("role=\"dialog\""), "{html}");
}

#[test]
fn a_teacher_changing_the_technique_starts_the_learners_round_again() {
    let mut screen = Screen::new(OpenSettings, (), &[ada("Tracing")]);
    screen.pick("technique", "Freeform");
    screen.submit("Student");
    let chosen = settings::Settings::parse(&ada("Freeform").1);
    assert!(screen.ran(&chosen.save_js()));
    assert!(screen.ran(&place::reset_round_js(&place::key("Ada"))));
}

#[test]
fn the_menu_opens_each_level_and_says_which_version_this_is() {
    let mut screen = app_at("/", &[]);
    screen.click("Menu");
    let html = screen.html();
    assert_has(
        &html,
        &[
            "aria-label=\"Menu\" aria-expanded=\"true\"",
            "role=\"dialog\" aria-modal=\"true\" aria-label=\"Menu\" data-trap=\"menu\"",
            "<a href=\"/letter\" class=\"menu-item\"",
            ">Letter Practice</span>",
            "<a href=\"/word\" class=\"menu-item\"",
            "<a href=\"/capital\" class=\"menu-item\"",
            ">Practice writing capital letters</span>",
            "<a href=\"/privacy\" class=\"menu-item menu-privacy\"",
            &format!("<span>v{}</span>", crate::VERSION),
        ],
    );
    // A level from the menu opens it, and the menu closes.
    screen.click("Word Practice");
    let html = screen.html();
    assert!(!html.contains("role=\"dialog\""), "{html}");
    assert_has(
        &html,
        &[
            "aria-label=\"Menu\" aria-expanded=\"false\"",
            "<span>Welcome!</span>",
        ],
    );
}

#[test]
fn saving_settings_goes_back_and_starts_the_open_level_again() {
    let mut screen = app_at("/letter", &[]);
    screen.click("Start");
    assert_has(&screen.html(), &["<b>b</b>"]);
    screen.click("Practice settings");
    assert_has(
        &screen.html(),
        &[">Practice settings</h1>", "name=\"student\""],
    );
    screen.submit("Student");
    let html = screen.html();
    assert_has(&html, &["<span>Welcome!</span>"]);
    assert!(!html.contains(">Practice settings</h1>"), "{html}");
}

#[test]
fn saving_settings_opened_as_a_new_page_goes_back_to_the_tabs_practice_page() {
    // The prerendered page's link, tapped before the app started, loads
    // /settings as a new page; the tab kept the page it came from.
    let kept = (crate::way_back::load_js(), "/word".to_string());
    let mut screen = app_at("/settings", &[kept]);
    screen.submit("Student");
    let html = screen.html();
    assert_has(&html, &["<span>Welcome!</span>"]);
    assert!(!html.contains(">Try a letter</a>"), "{html}");
    assert!(screen.ran(&crate::way_back::keep_js(&crate::Route::Word {})));

    // Nothing kept: the front page.
    let mut screen = app_at("/settings", &[]);
    screen.submit("Student");
    assert_has(&screen.html(), &[">Try a letter</a>"]);
}

#[test]
fn the_letters_font_shows_the_apps_words_in_the_chosen_letters() {
    let screen = app_at(
        "/",
        &[
            ada("Tracing"),
            ada_chose(&LETTERS_FONT, "letters"),
            ada_chose(&LETTER_SET, "v1"),
        ],
    );
    assert_has(
        &screen.html(),
        &["class=\"shell letters-font letters-rigid\""],
    );
}

#[test]
fn the_letters_font_is_aligned_when_the_letters_are() {
    let screen = app_at(
        "/",
        &[
            ada("Tracing"),
            ada_chose(&LETTERS_FONT, "letters"),
            ada_chose(&LETTER_SET, "v2"),
            ada_chose(&ALIGNED, "on"),
        ],
    );
    assert_has(
        &screen.html(),
        &["class=\"shell letters-font letters-ideal-aligned\""],
    );
}

#[test]
fn the_design_system_look_is_applied_for_a_learner_who_chose_it() {
    let screen = app_at("/", &[ada("Tracing"), ada_chose(&LOOK, "design-system")]);
    assert!(screen.ran(&look::apply_js(true)));
}

#[test]
fn begin_opens_the_level_a_learner_reached() {
    let screen = app_at(
        "/",
        &[
            ada("Tracing"),
            ada_is_at(&Place::round("word", Technique::Pattern)),
        ],
    );
    assert_has(&screen.html(), &["<a href=\"/word\" class=\"btn-begin\""]);
}

#[test]
fn the_practice_lab_saves_each_mode_for_the_learner() {
    let mut screen = Screen::new(
        OpenLab,
        (),
        &[ada("Tracing"), ada_chose(&TRACING_CHECK, "curves")],
    );
    screen.pick("look", "design-system");
    screen.pick("live-feedback", "on");
    assert_has(
        &screen.html(),
        &[
            "<option value=\"design-system\" selected=true>",
            "saved 0 times",
        ],
    );
    screen.click("Save");
    assert!(screen.ran(&modes::save_choice_js(&LOOK, "Ada", "design-system")));
    assert!(screen.ran(&modes::save_choice_js(&LIVE_FEEDBACK, "Ada", "on")));
    // Kept as loaded.
    assert!(screen.ran(&modes::save_choice_js(&TRACING_CHECK, "Ada", "curves")));
    assert_has(&screen.html(), &["Saved on this device.", "saved 1 times"]);
}

#[test]
fn the_menu_opens_the_privacy_page() {
    let mut screen = app_at("/letter", &[]);
    screen.click("Menu");
    screen.click("Privacy");
    let html = screen.html();
    assert!(!html.contains("role=\"dialog\""), "{html}");
    assert_has(
        &html,
        &[
            ">Privacy</h1>",
            "What we keep when you add a learner",
            "Only if you later share a learner",
        ],
    );
}

/// The settings of someone who never typed a name.
fn unnamed() -> (String, String) {
    (settings::load_js(), "{}".to_owned())
}

/// A device that keeps `names`' practice, the current learner's name blank.
fn keeps(names: &str) -> (String, String) {
    (crate::setup::known_learners_js(), names.to_owned())
}

#[test]
fn a_device_with_no_name_says_whose_practice_it_forgets() {
    let forget = crate::forget::forget_js(crate::progress::DEFAULT_LEARNER);
    let mut screen = Screen::new(
        OpenSettings,
        (),
        &[
            unnamed(),
            keeps(r#"["","Standard"]"#),
            (forget.clone(), "2".to_owned()),
        ],
    );
    screen.click("Forget this device");
    let html = screen.html();
    assert_has(
        &html,
        &["Forget this device&#39;s practice? It can&#39;t be brought back."],
    );
    // The key is never shown as a name.
    assert!(!html.contains("Standard"), "{html}");
    screen.click("Yes, forget this device");
    assert!(screen.ran(&forget));
    let html = screen.html();
    assert_has(&html, &["This device&#39;s practice was forgotten."]);
    assert!(!html.contains("Forget this learner"), "{html}");
}

#[test]
fn a_device_with_nothing_practiced_has_nothing_to_forget() {
    for names in [r#"[""]"#, r#"["","Bo"]"#] {
        let screen = Screen::new(OpenSettings, (), &[unnamed(), keeps(names)]);
        let html = screen.html();
        assert!(!html.contains("Forget"), "{html}");
    }
}

#[test]
fn a_sequence_with_nothing_to_practice_is_not_saved() {
    let mut screen = Screen::new(OpenSettings, (), &[]);
    screen.type_in("sequence", "3, é");
    let html = screen.html();
    assert_has(&html, &["Left out: 3, é."]);
    assert!(!html.contains("role=\"alert\""), "{html}");
    screen.submit("Student");
    assert_has(
        &screen.html(),
        &[
            "role=\"alert\"",
            "Nothing in this sequence can be practiced.",
        ],
    );
    assert!(!screen.ran_containing("blueeel.sequence\",\"3"));

    screen.type_in("sequence", "3, b");
    screen.submit("Student");
    assert!(screen.ran_containing("blueeel.sequence\",\"3, b"));
}

#[test]
fn forgetting_a_learner_asks_first_then_removes_them_from_the_device() {
    let mut screen = Screen::new(
        OpenSettings,
        (),
        &[
            ada("Pattern"),
            (crate::forget::forget_js("Ada"), "4".to_string()),
        ],
    );
    screen.click("Forget Ada");
    assert_has(
        &screen.html(),
        &["Forget Ada on this device? Their practice can&#39;t be brought back."],
    );
    // Keep changes nothing.
    screen.click("Keep Ada");
    assert!(!screen.ran(&crate::forget::forget_js("Ada")));

    screen.click("Forget Ada");
    screen.click("Yes, forget Ada");
    assert!(screen.ran(&crate::forget::forget_js("Ada")));
    let html = screen.html();
    assert_has(
        &html,
        &[
            "role=\"status\"",
            "Ada was forgotten on this device.",
            "placeholder=\"Your name\" value=\"\"",
            "saved 1 times",
        ],
    );
}

#[test]
fn the_landing_page_carries_on_where_this_devices_learner_left_off() {
    // Sparkhill decision 0008 item 1: Carry on, with the level reached.
    let screen = app_at(
        "/",
        &[
            ada("Tracing"),
            ada_is_at(&Place::round("word", Technique::Tracing)),
        ],
    );
    let html = screen.html();
    assert_has(
        &html,
        &[
            "<a href=\"/word\" class=\"btn-begin\"",
            ">Carry on with words</a>",
            "Picks up where this device left off.",
            ">For grown-ups: what an account adds</h2>",
        ],
    );
    assert!(!html.contains("Try a letter"), "{html}");
}

#[test]
fn the_landing_page_says_once_that_a_learner_session_ended() {
    // Decision 0008 item 10: the session's end is noted in this tab.
    let ended = (crate::learner_session::take_ended_js(), "1".to_string());
    let screen = app_at("/", &[ended]);
    assert_has(
        &screen.html(),
        &[
            "role=\"status\"",
            "This learner session is over. A grown-up can ",
            "<a href=\"/sign-in\" class=\"text-link\">sign in</a>",
            ">Try a letter</a>",
        ],
    );
}

#[test]
fn a_guest_who_finishes_a_level_sees_one_quiet_line_for_grown_ups() {
    // Decision 0008 item 2: when a level ends, never during a letter.
    let mut screen = app_at(
        "/letter",
        &[
            ada("Tracing"),
            ada_is_at(&Place::finished("letter", Technique::Tracing)),
        ],
    );
    assert!(!screen.html().contains("what a free account adds"));
    screen.click("Start");
    assert_has(
        &screen.html(),
        &[
            "You are ready for the next level!",
            "<a href=\"/grown-ups\"",
            ">For grown-ups: what a free account adds</a>",
        ],
    );
}
