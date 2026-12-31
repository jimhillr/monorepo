//! The Data page on given answers, rendered with SSR, and the JSON it
//! shares with the Worker (`tests/rights-wire.json`).

use super::*;
use crate::guardian_mode::wire::GuardianPage;

/// The Worker's files of the JSON both sides use.
const RIGHTS: &str = include_str!("../../../../blue_eel_manage_worker/tests/rights-wire.json");
const GUARDIANS: &str =
    include_str!("../../../../blue_eel_manage_worker/tests/guardians-wire.json");

#[derive(serde::Deserialize)]
struct Rights {
    data: DataPage,
    export: ExportFile,
}

#[derive(serde::Deserialize)]
struct Guardians {
    page: GuardianPage,
}

fn rights() -> Rights {
    serde_json::from_str(RIGHTS).unwrap_or_else(|e| panic!("tests/rights-wire.json: {e}"))
}

fn page() -> GuardianPage {
    serde_json::from_str::<Guardians>(GUARDIANS)
        .unwrap_or_else(|e| panic!("tests/guardians-wire.json: {e}"))
        .page
}

#[component]
fn Harness(page: GuardianPage, data: Option<DataPage>) -> Element {
    let picked = page.learners.first().map(|l| l.id.clone());
    rsx! {
        DataPanel { page, picked, data, error: None, busy: false, on_pick: |_| {}, on_action: |_| {} }
    }
}

fn render(page: GuardianPage, data: Option<DataPage>) -> String {
    let mut dom = VirtualDom::new_with_props(Harness, HarnessProps { page, data });
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom).replace("&#39;", "'")
}

#[test]
fn the_data_page_shows_everything_kept_and_every_right() {
    let html = render(page(), Some(rights().data));
    for words in [
        "Nickname: Robin.",
        "Looked after by: You and another guardian.",
        "Shared with: nobody.",
        "History (5)",
        "Another guardian joined as a second guardian.",
        "You started a learner session.",
        "Practice and drawings: none kept by Blue Eel.",
        "Their educator opened this learner's shared practice.",
        "Save a copy of Robin's data",
        "Pause Robin",
        "Correct the nickname or picture",
        "Delete Robin…",
        "Save a copy of everything",
    ] {
        assert!(html.contains(words), "{words}: {html}");
    }
    assert!(!html.contains("auth0|"), "no account IDs");
}

#[test]
fn a_kept_consent_form_is_listed_never_shown() {
    let mut data = rights().data;
    data.consent_forms = vec![crate::guardian_mode::wire::DataForm {
        grant: "g1".into(),
        method: "signed-form".into(),
        confirmed_at: 1_797_033_600,
        content_type: "application/pdf".into(),
        bytes: 182_400,
        sha256: "9f86d081884c7d659a2feaa0c55ad015".into(),
    }];
    let html = render(page(), Some(data));
    assert!(html.contains(
        "Signed consent form, uploaded 2026-12-12 by the expert or educator: a PDF of 183 KB. Blue Eel keeps it only to show your consent. Fingerprint 9f86d081884c…."
    ), "{html}");
}

#[test]
fn a_learners_program_says_what_it_practices_and_who_set_it() {
    let mut data = rights().data;
    // The wire file's two: the family's own, and an educator's for them.
    let html = render(page(), Some(data.clone()));
    assert!(html.contains("Program: At home (a), set by you"), "{html}");
    assert!(html.contains("set by an educator on"), "{html}");
    data.programs.clear();
    assert!(!render(page(), Some(data.clone())).contains("Program:"));
    data.programs = vec![crate::guardian_mode::wire::DataProgram {
        name: "Week 2".into(),
        practice: vec!["b".into(), "d".into(), "bed".into()],
        technique: "Freeform".into(),
        set_by: "an educator".into(),
        set_at: 1_797_033_600,
    }];
    let html = render(page(), Some(data));
    assert!(
        html.contains(
            "Program: Week 2 (b, d, bed, with Freeform), set by an educator on 2026-12-12."
        ),
        "{html}"
    );
}

#[test]
fn practice_a_share_kept_is_counted_and_named_by_whom() {
    let mut data = rights().data;
    let html = render(page(), Some(data.clone()));
    assert!(
        html.contains("Practice and drawings: none kept by Blue Eel."),
        "{html}"
    );
    let grant = data.grants.first().map(|g| (g.id.clone(), g.email.clone()));
    let (id, email) = grant.unwrap_or_else(|| ("g-ended".into(), String::new()));
    data.practice = vec![crate::guardian_mode::wire::DataPractice {
        grant: id,
        letters: Vec::new(),
        drawings: Vec::new(),
    }];
    let html = render(page(), Some(data));
    assert!(!html.contains("none kept by Blue Eel"));
    assert!(
        html.contains("since it started: 0 letters and words practiced, 0 drawings."),
        "{html}"
    );
    if !email.is_empty() {
        assert!(html.contains(&format!("Practice kept for the share with {email}")));
    }
}

#[test]
fn a_paused_learner_offers_resume() {
    let mut data = rights().data;
    data.learner.paused = true;
    let html = render(page(), Some(data));
    assert!(html.contains("Resume Robin") && html.contains("Paused: no learner session"));
    assert!(!html.contains("Pause Robin"));
}

#[test]
fn with_no_learners_the_account_can_still_be_exported() {
    let mut empty = page();
    empty.learners.clear();
    let html = render(empty, None);
    assert!(html.contains("You don't look after any learners yet"));
    assert!(html.contains("Save a copy of everything"));
}

#[test]
fn an_export_downloads_the_workers_zip_as_its_file_name() {
    let js = download_js(&rights().export);
    assert!(js.starts_with(r#"[["file.saveBase64","blue-eel-robin-2026-12-12.zip","UEsFBg"#));
    assert!(js.ends_with(r#","application/zip"]]"#));
    let device = include_str!("../../device.js");
    assert!(device.contains("setTimeout(() => URL.revokeObjectURL(url), 1000);"));
}

#[test]
fn history_rows_read_as_plain_words() {
    let event = |event: &str, who: &str| DataEvent {
        at: 1_797_033_600,
        who: who.into(),
        event: event.into(),
        detail: String::new(),
    };
    assert_eq!(
        event_words(&event("learner_paused", "you")),
        "2026-12-12 You paused this learner."
    );
    assert_eq!(
        event_words(&event("something_new", "another guardian")),
        "2026-12-12 Another guardian something new."
    );
    assert_eq!(date(951_782_400), "2000-02-29");
}
