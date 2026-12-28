//! What Blue Eel reads and says about schools, from the Worker's
//! `tests/schools-wire.json`.

use super::*;

const WIRE: &str = include_str!("../../../blue_eel_manage_worker/tests/schools-wire.json");

#[derive(serde::Deserialize)]
struct Wire {
    actions: Vec<SchoolsAction>,
    session_actions: Vec<serde_json::Value>,
    page: SchoolsPage,
}

fn wire() -> Wire {
    serde_json::from_str(WIRE).unwrap()
}

#[test]
fn the_schools_wire_file_is_what_blue_eel_reads_and_writes() {
    let json: serde_json::Value = serde_json::from_str(WIRE).unwrap();
    let wire = wire();
    assert_eq!(wire.actions.len(), 13);
    assert_eq!(
        serde_json::to_value(&wire.actions).unwrap(),
        json["actions"]
    );
    // Every field the Worker sends is one Blue Eel knows.
    assert_eq!(serde_json::to_value(&wire.page).unwrap(), json["page"]);
}

#[test]
fn only_learners_no_guardian_claimed_are_deleted() {
    let page = wire().page;
    let learners = &page.schools[0].classes[0].learners;
    let (robin, sam) = (learners[0].id.clone(), learners[1].id.clone());
    assert!(!learners[0].claimed && learners[1].claimed);
    let remove = |learner: &str| SchoolsAction::RemoveLearner {
        learner: learner.into(),
    };
    let end = |school: &str| SchoolsAction::EndSchool {
        school: school.into(),
    };
    assert_eq!(deletes(&page, &remove(&robin)), [robin.as_str()]);
    assert_eq!(deletes(&page, &end("5c1f")), [robin.as_str()]);
    let class = |class: &str| SchoolsAction::DeleteClass {
        class: class.into(),
    };
    assert_eq!(deletes(&page, &class("c1a5")), [robin.as_str()]);
    let leave = SchoolsAction::LeaveSchool {
        school: "5c1f".into(),
    };
    for nothing in [
        remove(&sam),
        remove("nobody"),
        end("another"),
        class("another"),
        leave,
    ] {
        assert!(deletes(&page, &nothing).is_empty(), "{nothing:?}");
    }
}

#[test]
fn an_only_teachers_account_takes_the_learners_nobody_claimed() {
    let mut page = wire().page;
    let robin = page.schools[0].classes[0].learners[0].id.clone();
    let gone = |page: &SchoolsPage| {
        deleted_with_account(200, &serde_json::to_string(page).unwrap()).unwrap()
    };
    // The file's school has another teacher, so it goes on without them.
    assert_eq!(page.schools[0].educators, 2);
    assert!(gone(&page).is_empty());
    page.schools[0].educators = 1;
    assert_eq!(gone(&page), [robin]);
}

#[test]
fn a_teachers_learners_are_unknown_unless_the_worker_says() {
    let refused = |words: &str| serde_json::json!({ "error": words }).to_string();
    let off = refused(SCHOOLS_OFF);
    assert_eq!(deleted_with_account(403, &off), Some(Vec::new()));
    let worker = include_str!("../../../blue_eel_manage_worker/src/schools.rs");
    assert!(worker.contains(&format!("SCHOOLS_OFF: &str = \"{SCHOOLS_OFF}\";")));
    let deleted = refused("this account is deleted");
    for (status, body) in [
        (0, ""),
        (403, deleted.as_str()),
        (500, "{}"),
        (200, "{}"),
        (200, "not JSON"),
    ] {
        assert_eq!(deleted_with_account(status, body), None, "{status} {body}");
    }
}

#[test]
fn blue_eels_copy_of_the_types_is_the_workers() {
    // From the first type on, both files hold the same text.
    let worker = include_str!("../../../blue_eel_manage_worker/src/schools/wire.rs");
    let ours = include_str!("wire.rs");
    let types = |file: &'static str| {
        file.split_once("/// What an educator asks for.")
            .map(|(_, t)| t)
            .unwrap()
    };
    assert_eq!(types(ours), types(worker));
    for limit in [
        "pub const MAX_SCHOOLS: usize = 3;",
        "pub const MAX_CLASSES: usize = 20;",
        "pub const MAX_CLASS_LEARNERS: usize = 40;",
        "pub const MAX_SCHOOL_EDUCATORS: usize = 10;",
        "pub const MAX_YEAR: usize = 20;",
    ] {
        assert!(ours.contains(limit) && worker.contains(limit), "{limit}");
    }
}

#[test]
fn a_teachers_session_is_asked_for_as_the_worker_reads_it() {
    use crate::learner_session as session;
    let running = session::Session {
        learner: "0a1b2c3d4e5f60718293a4b5c6d7e8f9".into(),
        nickname: "Robin".into(),
        avatar: "otter".into(),
        ends_at: 100,
        shares: true,
        drawings: false,
        school: true,
    };
    let taps = ["bee", "owl", "cat"].map(str::to_owned);
    let sent = [
        session::school_start_action(&running.learner, 15, &taps),
        session::check_action(&running),
        session::tried_action(&running.learner, "letter", "a", true),
        session::end_action(&running),
    ];
    for (ours, theirs) in sent.iter().zip(&wire().session_actions) {
        let ours: serde_json::Value = serde_json::from_str(ours).unwrap();
        assert_eq!(&ours, theirs);
    }
    let worker = include_str!("../../../blue_eel_manage_worker/src/sessions/wire.rs");
    assert!(worker.contains("LENGTHS: [u16; 4] = [15, 30, 45, 60];"));
    assert_eq!(wire::SESSION_LENGTHS, [15, 30, 45, 60]);
}

#[test]
fn schools_open_only_on_a_clear_yes() {
    assert!(is_on(
        r#"{"flags":{"learner_sharing":"off","school_accounts":"on"},"persona":null}"#
    ));
    for off in [
        r#"{"flags":{"learner_sharing":"on","school_accounts":"off"},"persona":null}"#,
        r#"{"flags":{},"persona":null}"#,
        "",
        "not json",
    ] {
        assert!(!is_on(off), "{off}");
    }
    let flags = include_str!("../../../authz/flags.toml");
    assert!(flags.contains(&format!("key = \"{SCHOOL_ACCOUNTS}\"")));
}

#[test]
fn refusals_read_as_sentences_and_say_when_the_page_is_out_of_date() {
    let changed = read(
        409,
        r#"{"error":"the school notice changed; read it again first"}"#,
    );
    assert_eq!(
        changed,
        Err(Refusal {
            words: "The school notice changed; read it again first.".into(),
            stale: true
        })
    );
    let refused = read(400, r#"{"error":"a class can have up to 40 learners"}"#).unwrap_err();
    assert_eq!(refused.words, "A class can have up to 40 learners.");
    assert!(!refused.stale);
    assert_eq!(read(-1, "").unwrap_err().words, UNREADABLE);
    assert_eq!(read(200, "?").unwrap_err().words, UNREADABLE);
    assert!(read(401, "").unwrap_err().words.contains("Sign in again"));
}

#[test]
fn the_list_to_send_home_copies_every_item_as_text() {
    let notice = include_str!("../../../docs/privacy/school-notice.toml");
    assert!(notice.contains("[home]"));
    let home = wire().page.home;
    let text = home_text(&home);
    assert!(text.starts_with(&format!("{}\n\n{KEPT}\n- ", home.title)));
    for item in home.shares.iter().chain(&home.who_sees).chain(&home.never) {
        assert!(text.contains(&format!("- {item}\n")), "{item}");
    }
    assert!(text.contains(&format!("{HOW_LONG}\n{}\n", home.kept)));
}

#[test]
fn each_answer_shows_where_it_was_asked_for_and_says_what_happened() {
    let Wire { actions, page, .. } = wire();
    let mut after = page.clone();
    after.schools[0].id = "new".into();
    after.schools[0].name = "Lake School".into();
    let expect = [
        (TOP, "Hill School is added. Now add a class."),
        (
            "5c1f",
            "Thank you. You can add learners and start sessions again.",
        ),
        ("5c1f", "Room 4 is added. Now add its learners."),
        ("c1a5", "Robin is added."),
        ("c1a5", "The code for Robin's family is ready."),
        ("c1a5", "Robin is out of the class."),
        (TOP, "Hill School has ended."),
        ("5c1f", "The code for another teacher is ready, below."),
        (TOP, "You now act for Lake School too."),
        (TOP, "You no longer act for Hill School."),
        (
            "c1a5",
            "Picture codes are on. Each learner's three pictures are beside their name.",
        ),
        ("c1a5", "How the class is doing is below."),
        ("5c1f", "Room 4 is deleted."),
    ];
    for (action, (at, words)) in actions.iter().zip(expect) {
        assert_eq!(place(&page, action), at, "{action:?}");
        assert_eq!(done(&page, action, &after), words, "{action:?}");
    }
    // A code from a school they already act for changes nothing.
    assert_eq!(
        done(&page, &actions[8], &page),
        "You already act for that school."
    );
}

#[test]
fn a_schools_years_are_its_classes_labels() {
    let mut school = wire().page.schools.remove(0);
    let mut more = |id: &str, year: &str| {
        let mut class = school.classes[0].clone();
        (class.id, class.year) = (id.into(), year.into());
        school.classes.push(class);
    };
    more("next", "2027-28");
    more("also", "2026-27");
    more("old", "");
    assert_eq!(years(&school), ["2026-27", "2027-28", ""]);
    let ids = |year| -> Vec<&str> { in_year(&school, year).iter().map(|c| &*c.id).collect() };
    assert_eq!(ids("2026-27"), ["c1a5", "also"]);
    assert_eq!(ids(""), ["old"]);
    assert_eq!(
        year_done("2026-27", 0, None),
        "You deleted the 2026-27 school year."
    );
    assert_eq!(
        year_done("", 1, Some("Try later.")),
        "Try later. 1 class is still to delete."
    );
}

#[test]
fn a_learner_in_any_of_the_teachers_classes_is_theirs() {
    let json: serde_json::Value = serde_json::from_str(WIRE).unwrap();
    let body = json["page"].to_string();
    for learner in wire()
        .page
        .schools
        .iter()
        .flat_map(|s| &s.classes)
        .flat_map(|c| &c.learners)
    {
        assert!(has_learner(&body, &learner.id), "{}", learner.id);
    }
    assert!(!has_learner(&body, "someone-else"));
    assert!(!has_learner(&body, ""));
    assert!(!has_learner("not json", "someone-else"));
}
