//! The Flags and Personas pages drawn on the server: what an admin or a
//! tester reads, and what they never see.

use dioxus::prelude::*;

use super::{FlagsView, PersonaSwitcherView, PersonasView};
use crate::ui::Notice;
use crate::ui::client::read_page;
use crate::wire::HistoryLine;
use crate::wire::flags::{
    ActiveView, FlagView, FlagsPage, PersonOption, PersonaView, PersonasPage, SettingView,
    StateView,
};

const DEC_12_2026: u64 = 1_797_033_600;

pub(in crate::ui) fn flags_sample() -> FlagsPage {
    FlagsPage {
        flags: vec![FlagView {
            key: "sponsor".into(),
            description: "The sponsor buttons on the home page.".into(),
            choices: vec!["off".into(), "on".into()],
            default: "off".into(),
            on: "on".into(),
            people_only: None,
            state: StateView::Some,
            people: vec![SettingView {
                sub: "auth0|ann".into(),
                who: "ann@example.com".into(),
                choice: "on".into(),
                ends_at: Some(DEC_12_2026),
                why: "she asked to try it".into(),
            }],
        }],
        people: vec![
            PersonOption {
                sub: "auth0|jim".into(),
                who: "The admin".into(),
            },
            PersonOption {
                sub: "auth0|ann".into(),
                who: "ann@example.com".into(),
            },
        ],
        history: vec![HistoryLine {
            id: 1,
            at: DEC_12_2026,
            text: "The admin set the sponsor flag to on for ann@example.com.".into(),
        }],
    }
}

pub(in crate::ui) fn personas_sample(active: bool) -> PersonasPage {
    PersonasPage {
        personas: vec![PersonaView {
            key: "guardian".into(),
            name: "Guardian".into(),
            description: "A parent setting up practice.".into(),
            level: Some("Reviewer".into()),
            sample: Some("A sample guardian and two learners.".into()),
            flags: vec![("theme".into(), "bright".into())],
        }],
        active: active.then(|| ActiveView {
            key: "guardian".into(),
            name: "Guardian".into(),
            expires_at: DEC_12_2026 + 8 * 3600,
        }),
    }
}

#[component]
fn Flags(page: FlagsPage, notice: Option<Notice>) -> Element {
    rsx! { FlagsView { page, busy: false, notice, on_action: |_| {} } }
}

#[component]
fn Personas(page: PersonasPage) -> Element {
    rsx! { PersonasView { page, busy: false, notice: None, on_action: |_| {} } }
}

#[component]
fn Switcher(page: PersonasPage) -> Element {
    rsx! { PersonaSwitcherView { page, busy: false, on_action: |_| {} } }
}

fn draw<P: Clone + 'static>(root: fn(P) -> Element, props: P) -> String {
    let mut dom = VirtualDom::new_with_props(root, props);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom).replace("&#39;", "'")
}

fn text(html: &str) -> String {
    let mut out = String::new();
    let mut in_tag = false;
    for c in html.chars() {
        match c {
            '<' => in_tag = true,
            '>' => {
                in_tag = false;
                out.push(' ');
            }
            c if !in_tag => out.push(c),
            _ => {}
        }
    }
    out
}

fn flags_html() -> String {
    draw(
        Flags,
        FlagsProps {
            page: flags_sample(),
            notice: None,
        },
    )
}

#[test]
fn auth_006_the_flags_page_shows_each_flag_its_people_and_history() {
    let words = text(&flags_html());
    for expected in [
        "Flags",
        "The sponsor buttons on the home page.",
        "Only the people listed",
        "ann@example.com",
        "on, until Dec 12, 2026",
        "she asked to try it",
        "Clear",
        "Give them this choice",
        "Until (optional)",
        "History",
        "The admin set the sponsor flag to on for ann@example.com.",
    ] {
        assert!(words.contains(expected), "missing {expected:?} in {words}");
    }
    assert!(!words.contains("auth0|"), "no account IDs: {words}");
}

#[test]
fn auth_006_every_control_is_labeled_and_the_why_is_required() {
    let html = flags_html();
    for label in [
        r#"aria-label="State of the sponsor flag for everyone""#,
        r#"aria-label="Person for the sponsor flag""#,
        r#"aria-label="Their choice for the sponsor flag""#,
    ] {
        assert!(html.contains(label), "missing {label} in {html}");
    }
    assert!(html.contains("required"), "{html}");
}

#[test]
fn auth_008_the_personas_page_offers_each_persona_and_a_stop() {
    let off = text(&draw(
        Personas,
        PersonasProps {
            page: personas_sample(false),
        },
    ));
    for expected in [
        "Personas",
        "on your own account only",
        "Guardian",
        "Sees what a Reviewer sees",
        "On sample data: A sample guardian and two learners.",
        "See the app as Guardian",
    ] {
        assert!(off.contains(expected), "missing {expected:?} in {off}");
    }
    let on = text(&draw(
        Personas,
        PersonasProps {
            page: personas_sample(true),
        },
    ));
    assert!(
        on.contains("You're seeing the app as Guardian until Dec 12, 2026 08:00 UTC."),
        "{on}"
    );
    assert!(on.contains("Stop") && on.contains("On now"), "{on}");
}

#[test]
fn auth_008_sample_data_every_persona_shares_is_said_once() {
    let mut page = personas_sample(false);
    page.personas.push(PersonaView {
        key: "learner".into(),
        name: "Learner".into(),
        ..page.personas[0].clone()
    });
    let count = |page: &PersonasPage| {
        text(&draw(Personas, PersonasProps { page: page.clone() }))
            .matches("On sample data:")
            .count()
    };
    assert_eq!(count(&page), 1);
    // Each says its own when they differ.
    page.personas[1].sample = Some("A sample learner.".into());
    assert_eq!(count(&page), 2);
}

#[test]
fn auth_008_the_switcher_shows_a_picker_or_the_persona_and_stop() {
    let off = draw(
        Switcher,
        SwitcherProps {
            page: personas_sample(false),
        },
    );
    assert!(
        off.contains(r#"aria-label="Persona to view the app as""#),
        "{off}"
    );
    assert!(text(&off).contains("View as"));
    let on = text(&draw(
        Switcher,
        SwitcherProps {
            page: personas_sample(true),
        },
    ));
    assert!(
        on.contains("Viewing as Guardian") && on.contains("Stop"),
        "{on}"
    );
}

#[test]
fn auth_003_the_flags_pages_never_link_off_the_app() {
    let pages = [
        flags_html(),
        draw(
            Personas,
            PersonasProps {
                page: personas_sample(true),
            },
        ),
    ];
    for page in &pages {
        assert!(!page.to_lowercase().contains("github"), "{page}");
        assert!(!page.contains("href=\"http"), "{page}");
    }
}

#[test]
fn a_403_reads_as_who_may_use_the_page() {
    let refused = read_page::<FlagsPage>(403, "{}", "Only the admin can see and change flags.");
    assert_eq!(
        refused,
        Err("Only the admin can see and change flags.".to_owned())
    );
}

#[test]
fn a_flag_for_chosen_people_only_never_offers_everyone() {
    let mut page = flags_sample();
    page.flags[0].people_only = Some("sponsorship is live".into());
    let html = draw(Flags, FlagsProps { page, notice: None });
    assert!(!html.contains("On for everyone"), "{html}");
    assert!(html.contains("until sponsorship is live"), "{html}");
    assert!(html.contains("Only the people listed"), "{html}");
}
