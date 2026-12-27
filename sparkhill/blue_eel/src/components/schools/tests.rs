//! Your schools on the pretend device (`test_device.rs`), answered from
//! the Worker's `tests/schools-wire.json`.

use super::*;
use crate::forget::clear_js;
use crate::learner_session::call_path_js;
use crate::schools::wire::SCHOOLS_PATH;
use crate::schools::{FLAGS_PATH, home_text};
use crate::test_device::{Screen, assert_has};
use serde_json::{Value, json};

const TOKEN: &str = "t0ken";
/// 2026-12-23.
const NOW: u64 = 1_797_984_000;
const ROBIN: &str = "0a1b2c3d4e5f60718293a4b5c6d7e8f9";
const KIT: &str = "1f2e3d4c5b6a79880a1b2c3d4e5f6071";
/// Claimed by a guardian.
const SAM: &str = "f9e8d7c6b5a4938271605f4e3d2c1b0a";

/// The wire file's page with no code just made.
fn page() -> Value {
    let wire: Value = serde_json::from_str(include_str!(
        "../../../../blue_eel_manage_worker/tests/schools-wire.json"
    ))
    .unwrap();
    let mut page = wire["page"].clone();
    page["code"] = Value::Null;
    page["invite"] = Value::Null;
    page["progress"] = Value::Null;
    page
}

fn wire_progress() -> Value {
    let wire: Value = serde_json::from_str(include_str!(
        "../../../../blue_eel_manage_worker/tests/schools-wire.json"
    ))
    .unwrap();
    wire["page"]["progress"].clone()
}

fn call(path: &str, action: Option<&Value>) -> String {
    call_path_js(path, TOKEN, action.map(Value::to_string).as_deref())
}

/// The Worker's answer with `status` and `body`.
fn answer(status: i64, body: &Value) -> String {
    json!({ "status": status, "body": body.to_string() }).to_string()
}

#[component]
fn Class() -> Element {
    let mut changes = use_signal(|| 0);
    rsx! {
        MySchools { token: TOKEN.to_owned(), on_changed: move |()| changes += 1 }
        p { "changed {changes} times" }
    }
}

/// My class with schools `on`, `page` read first, and `then` answering the
/// actions sent.
fn screen(on: &str, page: &Value, then: &[(Value, String)]) -> Screen {
    let flags = json!({ "flags": { "school_accounts": on }, "persona": null });
    let mut answers = vec![
        (call(FLAGS_PATH, None), answer(200, &flags)),
        (call(SCHOOLS_PATH, None), answer(200, page)),
        (r#"[["clock.now"]]"#.to_owned(), NOW.to_string()),
    ];
    for (action, reply) in then {
        // Sent as Blue Eel writes it, fields in the type's order.
        let typed: SchoolsAction = serde_json::from_value(action.clone()).unwrap();
        let body = serde_json::to_string(&typed).unwrap();
        answers.push((
            call_path_js(SCHOOLS_PATH, TOKEN, Some(&body)),
            reply.clone(),
        ));
    }
    Screen::new(Class, (), &answers)
}

fn words(screen: &Screen) -> String {
    screen.html().replace("&#39;", "'")
}

#[test]
fn nothing_shows_and_nothing_is_asked_while_schools_are_off() {
    let screen = screen("off", &page(), &[]);
    let html = screen.html();
    assert!(!html.contains("school"), "{html}");
    assert!(!screen.ran_containing(SCHOOLS_PATH));
}

#[test]
fn a_first_school_is_added_only_once_its_terms_are_agreed() {
    let mut empty = page();
    empty["schools"] = json!([]);
    let add = json!({ "action": "add_school", "name": "Hill School", "notice": 1 });
    let mut screen = screen("on", &empty, &[(add, answer(200, &page()))]);
    let html = words(&screen);
    assert_has(
        &html,
        &[
            "I am 18 or over and I teach at this school.",
            "Your child's drawings: they stay on the tablet.",
            "disabled=true>Add the school</button>",
        ],
    );
    // The list to print comes with the first school.
    assert!(!html.contains("Print the list"));
    screen.type_in("school-name", " Hill School ");
    assert_has(&words(&screen), &["disabled=true>Add the school</button>"]);
    screen.pick("school-agree", "true");
    screen.submit("The school's name");
    let html = words(&screen);
    assert_has(
        &html,
        &[
            "Hill School is added. Now add a class.",
            ">Print the list</button>",
            "changed 1 times",
        ],
    );
}

#[test]
fn a_school_shows_its_teachers_classes_and_who_is_claimed() {
    let screen = screen("on", &page(), &[]);
    let html = words(&screen);
    assert_has(
        &html,
        &[
            "You and 1 other teacher act for it.",
            "School year 2026-27",
            "Blue Eel keeps these classes until you delete them",
            "<strong>Robin</strong>",
            "Not claimed yet",
            "Claimed by their guardian",
            "Add a learner to Room 4",
            // The next class is most often of the same year.
            "value=\"2026-27\"",
        ],
    );
    screen.assert_role("button", "Make a code for Robin's family");
    assert!(!screen.has_role("button", "Make a code for Sam's family"));
}

#[test]
fn a_learner_is_added_with_a_nickname_and_a_picture_only() {
    let add =
        json!({ "action": "add_learner", "class": "c1a5", "nickname": "Kit", "avatar": "eel" });
    let mut after = page();
    after["schools"][0]["classes"][0]["learners"]
        .as_array_mut()
        .unwrap()
        .push(json!({ "id": "k", "nickname": "Kit", "avatar": "fox", "claimed": false }));
    let mut screen = screen("on", &page(), &[(add, answer(200, &after))]);
    screen.type_in("school-nickname", "Kit");
    screen.submit("Nickname");
    assert_has(&words(&screen), &["Kit is added.", "<strong>Kit</strong>"]);
    // Ready for the next learner.
    assert_has(
        &words(&screen),
        &[
            "name=\"school-nickname\" autocomplete=\"off\" maxlength=24",
            "disabled=true>Add the learner</button>",
        ],
    );
}

#[test]
fn a_familys_code_shows_once_as_a_link_a_qr_code_and_words() {
    let ask = json!({ "action": "claim_code", "learner": ROBIN });
    let mut after = page();
    after["code"] = json!({ "learner": ROBIN, "code": "ABCDE23456", "expires_at": 1_798_243_200 });
    let mut screen = screen("on", &page(), &[(ask, answer(200, &after))]);
    screen.click("Make a code for Robin's family");
    assert_has(
        &words(&screen),
        &[
            "Give it only to Robin's parent or legal guardian.",
            "https://blue-eel.jimhillr.com/join#code=ABCDE23456",
            "aria-label=\"QR code of the link\"",
            "ABCD-E234-56",
            "until 2026-12-26",
        ],
    );
    screen.click("Copy the link");
    assert!(screen.ran(&copy_js(
        "https://blue-eel.jimhillr.com/join#code=ABCDE23456"
    )));
}

#[test]
fn taking_a_learner_out_says_what_is_deleted_and_asks_first() {
    let remove = json!({ "action": "remove_learner", "learner": ROBIN });
    let mut after = page();
    after["schools"][0]["classes"][0]["learners"]
        .as_array_mut()
        .unwrap()
        .remove(0);
    let mut screen = screen("on", &page(), &[(remove, answer(200, &after))]);
    screen.click("Take out Sam");
    assert_has(
        &words(&screen),
        &[
            "Sam's guardian claimed them, so they keep Sam",
            "Their practice stays on this tablet unless you clear it first.",
        ],
    );
    screen.click("Cancel");
    screen.click("Take out Robin");
    assert_has(
        &words(&screen),
        &[
            "everything Blue Eel keeps about them are deleted at once, with their practice on this tablet.",
            "Another tablet keeps its copy. This can't be undone.",
        ],
    );
    assert!(!screen.ran_containing("remove_learner"));
    screen.click("Yes, take out Robin");
    let html = words(&screen);
    assert_has(&html, &["Robin is out of the class."]);
    assert!(!html.contains("<strong>Robin</strong>"));
    assert!(screen.ran(&clear_js(ROBIN)));
    assert!(!screen.ran(&clear_js(SAM)));
}

#[test]
fn a_claimed_learner_taken_out_or_a_refusal_clears_nothing_from_the_tablet() {
    let remove = |learner: &str| json!({ "action": "remove_learner", "learner": learner });
    let mut after = page();
    after["schools"][0]["classes"][0]["learners"]
        .as_array_mut()
        .unwrap()
        .remove(1);
    let no = json!({ "error": "try again in a minute" });
    let mut screen = screen(
        "on",
        &page(),
        &[
            (remove(SAM), answer(200, &after)),
            (remove(ROBIN), answer(503, &no)),
        ],
    );
    screen.click("Take out Sam");
    screen.click("Yes, take out Sam");
    assert_has(&words(&screen), &["Sam is out of the class."]);
    screen.click("Take out Robin");
    screen.click("Yes, take out Robin");
    screen.assert_role("alert", "Try again in a minute.");
    assert!(!screen.ran_containing("forget.learner"));
}

#[test]
fn a_teacher_clears_one_learner_from_the_tablet_and_keeps_them_in_the_class() {
    let mut screen = screen("on", &page(), &[]);
    screen.click("Clear Robin from this tablet…");
    screen.assert_role("alert", "Clear Robin from this tablet?");
    screen.click("Yes, clear Robin");
    assert!(screen.ran(&clear_js(ROBIN)));
    assert!(!screen.ran(&clear_js(SAM)));
    let html = words(&screen);
    assert_has(&html, &["<strong>Robin</strong>", "changed 0 times"]);
    // One the class shares with their guardian can be cleared here too.
    screen.assert_role("button", "Clear Sam from this tablet…");
}

#[test]
fn a_second_teacher_is_invited_with_a_code_shown_once() {
    let ask = json!({ "action": "invite_educator", "school": "5c1f" });
    let mut after = page();
    after["invite"] =
        json!({ "school": "5c1f", "code": "FGHJK23456", "expires_at": 1_798_243_200 });
    let mut screen = screen("on", &page(), &[(ask, answer(200, &after))]);
    screen.click("Invite another teacher to Hill School");
    assert_has(
        &words(&screen),
        &[
            "FGHJ-K234-56",
            "they will see and change every class and learner there",
            "It works once, until 2026-12-26.",
        ],
    );
    screen.click("Copy the code");
    assert!(screen.ran(&copy_js("FGHJ-K234-56")));
}

#[test]
fn a_teacher_joins_a_school_with_a_code_after_the_terms() {
    let mut empty = page();
    empty["schools"] = json!([]);
    let join = json!({ "action": "join_school", "code": "FGHJK23456", "notice": 1 });
    let mut screen = screen("on", &empty, &[(join, answer(200, &page()))]);
    screen.type_in("school-code", "nope");
    screen.submit("The code you were given");
    assert_has(&words(&screen), &["A code is 10 letters and numbers"]);
    assert!(!screen.ran_containing("join_school"));
    screen.type_in("school-code", "fghj-k234-56");
    screen.submit("The code you were given");
    assert_has(&words(&screen), &["You now act for Hill School too."]);
}

#[test]
fn a_teacher_leaves_a_school_others_act_for_and_the_only_one_ends_it() {
    let mut gone = page();
    gone["schools"] = json!([]);
    let leave = json!({ "action": "leave_school", "school": "5c1f" });
    let mut two = screen("on", &page(), &[(leave, answer(200, &gone))]);
    two.click("Leave Hill School");
    assert_has(&words(&two), &["They stay with its other teachers."]);
    two.click("Yes, leave Hill School");
    assert_has(&words(&two), &["You no longer act for Hill School."]);

    let mut alone = page();
    alone["schools"][0]["educators"] = json!(1);
    let end = json!({ "action": "end_school", "school": "5c1f" });
    let mut one = screen("on", &alone, &[(end, answer(200, &gone))]);
    assert!(!one.has_role("button", "Leave Hill School"));
    one.click("End Hill School");
    assert_has(
        &words(&one),
        &[
            "1 learner no guardian claimed: deleted at once, with their practice on this tablet.",
            "1 learner a guardian claimed: kept by their guardian.",
        ],
    );
    one.click("Yes, end Hill School");
    assert_has(&words(&one), &["Hill School has ended."]);
    assert!(one.ran(&clear_js(ROBIN)));
    assert!(!one.ran(&clear_js(SAM)));
}

/// The wire page with Room 5 of 2026-27, with Kit, and Room 6 of 2027-28.
fn two_years() -> Value {
    let mut page = page();
    let classes = page["schools"][0]["classes"].as_array_mut().unwrap();
    let kit = json!({ "id": KIT, "nickname": "Kit", "avatar": "owl", "claimed": false });
    classes.push(json!({ "id": "c1a6", "name": "Room 5", "year": "2026-27", "learners": [kit] }));
    classes.push(json!({ "id": "c1a7", "name": "Room 6", "year": "2027-28", "learners": [] }));
    page
}

/// `page` without the class `id`.
fn without(page: &Value, id: &str) -> Value {
    let mut page = page.clone();
    let classes = page["schools"][0]["classes"].as_array_mut().unwrap();
    classes.retain(|c| c["id"] != id);
    page
}

#[test]
fn a_school_year_is_deleted_class_by_class_after_asking() {
    let delete = |class: &str| json!({ "action": "delete_class", "class": class });
    let all = two_years();
    let one = without(&all, "c1a5");
    let none = without(&one, "c1a6");
    let mut screen = screen(
        "on",
        &all,
        &[
            (delete("c1a5"), answer(200, &one)),
            (delete("c1a6"), answer(200, &none)),
        ],
    );
    screen.click("Delete the 2026-27 school year");
    assert_has(
        &words(&screen),
        &[
            "This deletes Room 4, Room 5 at Hill School, for every teacher there.",
            "2 learners no guardian claimed: deleted at once, with their practice on this tablet.",
            "1 learner a guardian claimed: kept by their guardian.",
        ],
    );
    assert!(!screen.ran_containing("delete_class"));
    screen.click("Yes, delete the 2026-27 school year");
    let html = words(&screen);
    assert_has(
        &html,
        &[
            "You deleted the 2026-27 school year.",
            "School year 2027-28",
            "changed 1 times",
        ],
    );
    assert!(!html.contains("School year 2026-27"));
    for (learner, cleared) in [(ROBIN, true), (KIT, true), (SAM, false)] {
        assert_eq!(screen.ran(&clear_js(learner)), cleared, "{learner}");
    }
}

#[test]
fn a_school_year_stopped_part_way_says_what_is_left() {
    let delete = |class: &str| json!({ "action": "delete_class", "class": class });
    let all = two_years();
    let no = json!({ "error": "try again in a minute" });
    let mut screen = screen(
        "on",
        &all,
        &[
            (delete("c1a5"), answer(200, &without(&all, "c1a5"))),
            (delete("c1a6"), answer(503, &no)),
        ],
    );
    screen.click("Delete the 2026-27 school year");
    screen.click("Yes, delete the 2026-27 school year");
    screen.assert_role(
        "alert",
        "Try again in a minute. 1 class is still to delete.",
    );
    // Room 5 is still there to delete, and Kit's practice with it.
    screen.assert_role("button", "Delete the 2026-27 school year");
    assert!(screen.ran(&clear_js(ROBIN)));
    assert!(!screen.ran(&clear_js(KIT)));
}

#[test]
fn new_school_terms_are_agreed_to_before_another_learner() {
    let mut changed = page();
    changed["notice"] = json!(2);
    let agree = json!({ "action": "agree_terms", "school": "5c1f", "notice": 2 });
    let mut after = changed.clone();
    after["schools"][0]["terms"] = json!(2);
    let mut screen = screen("on", &changed, &[(agree, answer(200, &after))]);
    let html = words(&screen);
    assert_has(
        &html,
        &[
            "The school terms changed.",
            "Learners can now practice at school.",
        ],
    );
    assert!(!html.contains("Add a learner to Room 4"));
    // Nor does anyone practice until they agree.
    assert!(!html.contains("Practice in Room 4"));
    screen.submit("Agree for Hill School");
    let html = words(&screen);
    assert_has(
        &html,
        &[
            "You can add learners and start sessions again.",
            "Add a learner to Room 4",
            "Practice in Room 4",
        ],
    );
    assert!(!html.contains("The school terms changed."));
}

#[test]
fn a_refusal_shows_beside_the_class() {
    let add =
        json!({ "action": "add_learner", "class": "c1a5", "nickname": "K1t", "avatar": "eel" });
    let no = json!({ "error": "a nickname is 1 to 24 letters" });
    let mut refused = screen("on", &page(), &[(add, answer(400, &no))]);
    refused.type_in("school-nickname", "K1t");
    refused.submit("Nickname");
    let html = words(&refused);
    assert_has(
        &html,
        &[
            "A nickname is 1 to 24 letters.",
            "value=\"K1t\"",
            "changed 0 times",
        ],
    );
}

#[test]
fn how_the_class_is_doing_opens_when_asked_with_no_drawing() {
    let ask = json!({ "action": "class_progress", "class": "c1a5" });
    let mut after = page();
    after["progress"] = wire_progress();
    let mut screen = screen("on", &page(), &[(ask, answer(200, &after))]);
    assert!(!words(&screen).contains("tries passed"));
    screen.click("See how Room 4 is doing");
    assert_has(
        &words(&screen),
        &[
            "a: 3 of 5 tries passed, last on 2026-12-23",
            "b: 0 of 1 try passed, last on 2026-12-22",
            "Hasn't practiced at school yet.",
            "Blue Eel keeps no drawings.",
        ],
    );
}

#[test]
fn picture_codes_show_each_learners_three_pictures_and_turn_off() {
    let off = json!({ "action": "picture_codes", "class": "c1a5", "on": false });
    let mut after = page();
    for learner in after["schools"][0]["classes"][0]["learners"]
        .as_array_mut()
        .unwrap()
    {
        learner["pictures"] = json!([]);
    }
    let mut screen = screen("on", &page(), &[(off, answer(200, &after))]);
    assert_has(&words(&screen), &["Taps, in this order:"]);
    screen.click("Turn off picture codes for Room 4");
    let html = words(&screen);
    assert_has(
        &html,
        &["Picture codes are off.", "Turn on picture codes for Room 4"],
    );
    assert!(!html.contains("Taps, in this order:"));
}

#[test]
fn the_list_to_send_home_prints_alone_and_copies_as_text() {
    let mut screen = screen("on", &page(), &[]);
    screen.click("Print the list");
    assert!(screen.ran(r#"[["page.print","home-list"]]"#));
    let css = include_str!("../../../public/assets/app.css");
    assert!(css.contains(r#":root[data-print="home-list"] .home-list"#));
    screen.click("Copy the words");
    let home = serde_json::from_value(page()["home"].clone()).unwrap();
    assert!(screen.ran(&copy_js(&home_text(&home))));
}
