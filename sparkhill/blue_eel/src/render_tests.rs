//! Renders the app's pages and panels to HTML, with no browser, to check
//! what a learner or teacher sees on each one. Nothing is saved on the
//! device in a test, so each screen is as a new learner first sees it.
//! What the buttons then do runs in a browser, in `e2e/`.

use crate::SettingsSaved;
use crate::components::practice::{ComparePanel, ComparePanelProps};
use crate::components::settings_form::SettingsForm;
use crate::technique::Technique;
use crate::test_device::{Screen, app_at, assert_has};
use crate::tracing_check::{Measure, Reason, Verdict};
use dioxus::prelude::*;
use sparkhill_tracing::letters::{Letters, letter};

/// The whole app (header, menu and the page) at `path`, for a new learner.
fn page(path: &str) -> String {
    app_at(path, &[]).html()
}

/// The Practice settings form, as its page shows it.
fn settings_panel() -> String {
    #[component]
    fn Open() -> Element {
        use_context_provider(|| SettingsSaved(Signal::new(0)));
        rsx! { SettingsForm { on_saved: move |()| {} } }
    }
    Screen::new(Open, (), &[]).html()
}

/// The experts' compare panel under the canvas.
fn compare_panel(props: ComparePanelProps) -> String {
    Screen::new(ComparePanel, props, &[]).html()
}

#[test]
fn every_page_has_the_header_with_both_drawers_closed() {
    for path in [
        "/",
        "/letter",
        "/word",
        "/capital",
        "/congratulations",
        "/nope",
    ] {
        let html = page(path);
        assert_has(
            &html,
            &[
                "aria-label=\"Menu\" aria-expanded=\"false\"",
                ">This device</span>",
                "<a href=\"/settings\" class=\"menu-item\"",
                "<a href=\"/\" class=\"brand\"",
                // A new learner reads the device's own font.
                "<div class=\"shell\">",
            ],
        );
        assert!(!html.contains("role=\"dialog\""), "{path} opened a drawer");
    }
}

#[test]
fn home_greets_a_new_learner_and_begins_with_letters() {
    let html = page("/");
    assert_has(
        &html,
        &[
            ">Blue Eel</h1>",
            ">Writing made simple!</h2>",
            "For children learning to write, including those with dyslexia. Watch a letter being written, trace it",
            "aria-label=\"The letter b on the guide lines\"",
            "<a href=\"/letter\" class=\"btn-begin\"",
            ">Try a letter</a>",
            "Free. No account needed. Practice stays on this device unless a grown-up shares it.",
            ">For grown-ups: what an account adds</h2>",
            ">Parents and guardians</strong>",
            ">Educators</strong>",
            ">Reading and handwriting experts</strong>",
            "<a href=\"/create-account\" class=\"create-account\"",
            ">Create a free account</a>",
            "<a href=\"/privacy\" class=\"text-link\">Privacy</a>",
        ],
    );
    // The main button comes before the grown-ups' part (decision 0008
    // item 2), and a first visit says nothing about carrying on or a
    // session that ended.
    assert!(html.find(">Try a letter</a>") < html.find(">For grown-ups"));
    assert!(!html.contains("Carry on"));
    assert!(!html.contains("This learner session is over"));
    // The brand marks the page it is on.
    assert!(html.contains("class=\"brand\" aria-current=\"page\""));
    let letter = page("/letter");
    assert!(!letter.contains("class=\"brand\" aria-current"));
    assert!(letter.contains("<a href=\"/letter\" class=\"menu-item\" aria-current=\"page\""));
}

#[test]
fn home_draws_the_first_letter_as_the_practice_screen_does() {
    let html = page("/");
    let shape = letter(Letters::default(), 'b').unwrap_or_else(|| panic!("no b"));
    for stroke in crate::strokes::strokes(shape) {
        assert_has(
            &html,
            &[&format!("class=\"guide-letter\" d=\"{}\"", stroke.d)],
        );
    }
    // The cap, mean, base and beard lines, and no letter from a font.
    let picture = html.split("class=\"guide-lines\"").nth(1);
    let picture = picture.and_then(|rest| rest.split("</svg>").next());
    let picture = picture.unwrap_or_else(|| panic!("no picture"));
    assert_eq!(picture.matches("<line").count(), 4);
    assert!(!picture.contains("<text"));
    // It is the letter the practice opens with.
    assert_eq!(crate::state::DEFAULT_LETTER_SEQUENCES[0][0], "b");
    // The canvas's own colors.
    let css = include_str!("../public/assets/app.css");
    for (part, rule) in [
        ("paper", ".shell .guide-lines {"),
        ("lines", ".guide-lines line {"),
        ("eel", ".guide-lines .guide-letter {"),
    ] {
        let color = crate::canvas_js::CANVAS_JS
            .split(&format!("{part}: '#"))
            .nth(1)
            .and_then(|rest| rest.get(..6))
            .unwrap_or_else(|| panic!("no {part} in canvas.js"));
        assert!(
            css.lines()
                .any(|line| line.starts_with(rule) && line.contains(&format!("#{color}"))),
            "{rule} should use the canvas's {part}, #{color}"
        );
    }
}

#[test]
fn each_practice_page_waits_for_start_beside_an_empty_writing_area() {
    for path in ["/letter", "/word", "/capital"] {
        let html = page(path);
        assert_has(
            &html,
            &[
                "<span>Welcome!</span>",
                "<span>Click start when you are ready to begin.</span>",
                ">Start</button>",
                "<canvas id=\"eel-canvas\" class=\"practice-canvas\" aria-label=\"Writing area\"",
            ],
        );
        // Nothing to judge yet: no ✓, no Go and no experts' verdicts.
        for absent in ["aria-label=\"Done\"", ">Go</button>", "practice-compare"] {
            assert!(!html.contains(absent), "{path} shows {absent}");
        }
    }
}

#[test]
fn the_last_page_congratulates_and_starts_over_from_home() {
    assert_has(
        &page("/congratulations"),
        &[
            "<strong>Congratulations.</strong> You have graduated!",
            "<a href=\"/\" class=\"btn-primary\"",
            ">Start Over</a>",
        ],
    );
}

#[test]
fn a_wrong_address_says_so_and_goes_back_home() {
    for path in ["/nope", "/letter/b"] {
        assert_has(
            &page(path),
            &[
                "role=\"img\" aria-label=\"Sad face\"",
                "turned to the wrong page... <strong>(404)</strong>",
                "<a href=\"/\" class=\"btn-primary\"",
                ">Go back</a>",
            ],
        );
    }
}

#[test]
fn practice_settings_start_empty_on_tracing_with_todays_checks() {
    let html = settings_panel();
    assert_has(
        &html,
        &[
            "name=\"student\"",
            "maxlength=40 placeholder=\"Your name\" value=\"\"",
            "name=\"sequence\"",
            "maxlength=200 placeholder=\"b, d, hi\" value=\"\"",
            ">Save</button>",
        ],
    );
    // Each technique, with Tracing chosen.
    assert_has(
        &html,
        &[
            "<option value=\"Tracing\" selected=true>Tracing</option>",
            "<option value=\"Pattern\">Pattern</option>",
            "<option value=\"Freeform\">Freeform</option>",
        ],
    );
}

/// The expert's Practice lab (`experts/lab.rs`, sparkhill decision 0007
/// item 3).
#[cfg(not(feature = "native"))]
fn practice_lab() -> String {
    #[component]
    fn Open() -> Element {
        use_context_provider(|| SettingsSaved(Signal::new(0)));
        rsx! { crate::experts::lab::LabPage {} }
    }
    Screen::new(Open, (), &[]).html()
}

#[test]
fn practice_settings_no_longer_show_the_experts_modes() {
    let html = settings_panel();
    assert!(!html.contains("For domain experts"), "{html}");
    for key in [
        "tracing-check",
        "live-feedback",
        "letters",
        "look",
        "practice-screen",
    ] {
        assert!(!html.contains(&format!("name=\"{key}\"")), "{key}");
    }
}

// The native app offers every mode but the last, the practice screen.
#[cfg(not(feature = "native"))]
#[test]
fn the_experts_settings_show_each_mode_on_todays_choice() {
    let html = practice_lab();
    assert_has(
        &html,
        &[
            "<legend>For domain experts</legend>",
            // Check, While drawing, Letters, Aligned letters, Font, Look,
            // Practice screen.
            "<select name=\"tracing-check\"",
            "<option value=\"points\" selected=true>points</option>",
            "<option value=\"compare\">compare</option>",
            "<select name=\"live-feedback\"",
            "<select name=\"letters\"",
            "<option value=\"v0\" selected=true>v0 (traced)</option>",
            "<option value=\"v2\">v2 (latest)</option>",
            "<select name=\"aligned\"",
            "<select name=\"font\"",
            "<option value=\"system\" selected=true>system</option>",
            "<select name=\"look\"",
            "<option value=\"classic\" selected=true>classic</option>",
            "<select name=\"practice-screen\"",
            "<option value=\"canvas\" selected=true>canvas</option>",
            "<option value=\"bevy\">bevy</option>",
            // The version to quote in feedback about the shapes.
            "Lettering version v0 (traced). Please name it",
        ],
    );
    assert_eq!(html.matches("as today.").count(), 6, "{html}");
}

#[test]
fn the_compare_panel_asks_for_a_tracing_until_there_is_one() {
    let html = compare_panel(ComparePanelProps {
        compared: Vec::new(),
        last: None,
        lettering: "v2 (latest)".to_string(),
    });
    assert_has(
        &html,
        &[
            "aria-label=\"Both checks\"",
            "Lettering version v2 (latest)",
            "Press <span class=\"eel-icon\"><svg xmlns=\"http://www.w3.org/2000/svg\" class=\"ds-icon ds-icon-check\"",
            " to see both checks&#39; verdicts.",
        ],
    );
    assert!(!html.contains("Save this tracing"), "{html}");
}

#[test]
fn the_compare_panel_gives_both_verdicts_and_saves_with_a_label() {
    let html = compare_panel(ComparePanelProps {
        compared: vec![
            (
                "points",
                Verdict {
                    reasons: Vec::new(),
                    measures: vec![Measure::new("ink", 0.9)],
                },
            ),
            (
                "curves",
                Verdict {
                    reasons: vec![Reason::Size],
                    measures: vec![Measure::new("scale", 0.4)],
                },
            ),
        ],
        last: Some((
            "b".to_string(),
            Technique::Tracing,
            "[[[0,0],[1,1]]]".to_string(),
        )),
        lettering: "v0 (traced)".to_string(),
    });
    assert_has(
        &html,
        &[
            "<b>points: </b><span>passed</span>",
            "<small>ink 0.90</small>",
            "<b>curves: </b><span>missed: too small or too large</span>",
            "scale 0.40",
            "<select name=\"label\"",
            "<option value=\"right\" selected=true>Right</option>",
            "<option value=\"wrong-size\">Wrong: too big or too small</option>",
            ">Save this tracing</button>",
        ],
    );
    // Nothing is saved until the expert presses Save.
    assert!(!html.contains("role=\"status\""), "{html}");
}

#[test]
fn without_a_session_the_share_panel_says_where_sharing_is() {
    use crate::components::share_panel::{SharePanel, SharePanelProps};
    let html = Screen::new(
        SharePanel,
        SharePanelProps {
            learner: "Ada".into(),
            name: None,
            session: None,
        },
        &[],
    )
    .html();
    assert_has(
        &html,
        &[
            "Share with an expert",
            "a parent or guardian shares it from their account",
            "href=\"/sharing\"",
            "Nothing is shared from this device.",
        ],
    );
    // Decision 0005's device sharing is gone: no form, no tick box.
    assert!(!html.contains("type=\"email\"") && !html.contains(">Ask</button>"));
    assert!(!html.contains("I agree"));
}

#[test]
fn skip_to_content_comes_first_and_points_at_the_page() {
    let html = page("/letter");
    let skip = html.find(">Skip to content</a>");
    let header = html.find("<header");
    assert!(
        skip.is_some() && header.is_some() && skip < header,
        "Skip to content isn't the first stop for Tab"
    );
    assert_has(
        &html,
        &[
            "class=\"skip-link\" href=\"#content\"",
            "class=\"app-main\" id=\"content\" tabindex=\"-1\"",
        ],
    );
}

#[test]
fn the_sign_in_and_privacy_links_are_tall_text_links() {
    assert_has(&page("/sign-in"), &["class=\"text-link\""]);
    let privacy = page("/privacy");
    assert_eq!(privacy.matches("class=\"text-link\"").count(), 4);
}

#[test]
fn the_share_panel_never_names_the_default_learner() {
    use crate::components::share_panel::{SharePanel, SharePanelProps};
    let html = Screen::new(
        SharePanel,
        SharePanelProps {
            learner: crate::progress::DEFAULT_LEARNER.into(),
            name: None,
            session: None,
        },
        &[],
    )
    .html();
    assert_has(&html, &["asks to see this learner&#39;s practice"]);
    assert!(!html.contains(crate::progress::DEFAULT_LEARNER), "{html}");
}
