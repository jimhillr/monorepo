//! The pages wired to a Worker, used the way a person uses them: load,
//! press, pick and type, then check what was sent and what the page says.

use design_system_pretend_device::Screen;
use dioxus::prelude::*;
use serde_json::json;

use super::{DEC_12_2026, sample};
use crate::ui::account::{AccountGate, DeleteAccount, SignIn};
use crate::ui::client::pretend_worker::{calls, last_sent, will_answer, will_be_down};
use crate::ui::flags::tests::{flags_sample, personas_sample};
use crate::ui::flags::{FlagsAdmin, PersonaSwitcher, PersonasAdmin, stop_persona};
use crate::ui::{NoAccess, PeopleAndAccess};
use crate::wire::MyRequest;
use crate::wire::account::{AccountState, Refused};
use crate::wire::flags::{FlagsPage, PersonasPage, StateView};

const URL: &str = "/api/here";
const TOKEN: &str = "access-token";

fn open(root: fn() -> Element) -> Screen {
    Screen::new(root, (), &[])
}

fn people() -> Element {
    rsx! { PeopleAndAccess { url: URL, token: TOKEN } }
}

#[test]
fn auth_001_the_admin_approves_moves_and_removes_people() {
    will_answer(200, &sample());
    let mut screen = open(people);
    let load = &calls()[0];
    assert_eq!((load.url.as_str(), load.token.as_str()), (URL, TOKEN));
    assert_eq!(load.body, None);

    will_answer(200, &sample());
    screen.pick("Level for bob@example.com", "reviewer");
    screen.click("Approve");
    // The name Bob typed is what the admin starts from.
    assert_eq!(
        last_sent(),
        json!({"action": "approve", "sub": "auth0|bob", "relation": "reviewer", "label": "Bob"})
    );
    screen.assert_role("status", "Bob now has access as Reviewer.");

    will_answer(200, &sample());
    screen.pick("Level for Ann, therapist", "reviewer");
    assert_eq!(
        last_sent(),
        json!({"action": "change_level", "sub": "auth0|ann", "relation": "reviewer"})
    );
    // Picking the level she has already sends nothing.
    let before = calls().len();
    screen.pick("Level for Ann, therapist", "domain_expert");
    assert_eq!(calls().len(), before);

    will_answer(200, &sample());
    screen.click("Decline");
    assert_eq!(
        last_sent(),
        json!({"action": "decline", "sub": "auth0|bob"})
    );
}

fn people_with_lookup() -> Element {
    rsx! { PeopleAndAccess { url: URL, token: TOKEN, email_url: "/api/email".to_owned() } }
}

#[test]
fn auth_011_the_admin_looks_up_a_current_email() {
    will_answer(200, &sample());
    assert!(!open(people).has_role("button", "Show current email"));

    for (answer, words) in [
        (Some("ann@new.example"), "Signs in with ann@new.example"),
        (None, "They have no confirmed email now."),
    ] {
        will_answer(200, &sample());
        let mut screen = open(people_with_lookup);
        will_be_down("The app's server can't be reached.");
        screen.click("Show current email");
        screen.assert_role("alert", "The app's server can't be reached.");
        will_answer(200, &json!({ "email": answer }));
        screen.click("Show current email");
        assert_eq!(last_sent(), json!({"sub": "auth0|ann"}));
        assert_eq!(calls().last().unwrap().url, "/api/email");
        screen.assert_role("status", words);
        assert!(!screen.has_role("button", "Show current email"));
    }
}

#[test]
fn auth_001_removing_someone_asks_once_more() {
    will_answer(200, &sample());
    let mut screen = open(people);
    screen.click("Remove");
    assert!(screen.html().contains("Yes, remove"));
    screen.click("Keep");
    assert!(!screen.html().contains("Yes, remove"));
    assert_eq!(calls().len(), 1, "nothing is sent until they confirm");

    will_be_down("The app's server can't be reached.");
    screen.click("Remove");
    screen.click("Yes, remove");
    assert_eq!(last_sent(), json!({"action": "remove", "sub": "auth0|ann"}));
    // The people stay on the page beside what went wrong.
    screen.assert_role("alert", "The app's server can't be reached.");
    assert!(screen.html().contains("Ann, therapist"));
}

#[test]
fn a_page_that_cannot_load_says_why() {
    let refused = &json!({"error": "no"});
    let says = |page: fn() -> Element, words: &str| {
        will_answer(403, refused);
        open(page).assert_role("alert", words);
    };
    says(people, "Only the admin can see who has access.");
    says(flags, "Only the admin can see and change flags.");
    says(personas, "Only the admin and testers can use personas.");
    // The switcher in the account menu shows nothing instead.
    will_answer(403, refused);
    assert!(!open(switcher).html().contains("<button"));
}

fn no_access() -> Element {
    rsx! { NoAccess { app: "Blue Eel", email: "bob@example.com".to_owned(), url: URL, token: TOKEN } }
}

#[test]
fn asking_for_access_is_sent_once_they_press_the_button() {
    let mine = |requested_at| MyRequest {
        requested_at,
        account_id: "auth0|bob".to_owned(),
    };
    will_answer(200, &mine(None));
    let mut screen = open(no_access);
    assert_eq!(calls()[0].body, None);
    assert!(screen.html().contains("auth0|bob"));

    will_be_down("The app's server can't be reached.");
    screen.click("Request access");
    screen.assert_role("alert", "The app's server can't be reached.");
    assert!(screen.html().contains("auth0|bob"), "still there to copy");

    will_answer(200, &mine(Some(DEC_12_2026)));
    screen.type_in("name", " Bob ");
    screen.click("Request access");
    assert_eq!(
        calls().last().and_then(|c| c.body.clone()).as_deref(),
        Some(r#"{"name":"Bob"}"#)
    );
    screen.assert_role("status", "Request sent on Dec 12, 2026.");
    assert!(!screen.has_role("button", "Request access"));
}

fn flags() -> Element {
    rsx! { FlagsAdmin { url: URL, token: TOKEN } }
}

#[test]
fn auth_006_a_flag_changes_only_with_a_reason() {
    will_answer(200, &flags_sample());
    let mut screen = open(flags);
    for button in ["Save", "Clear", "Give them this choice"] {
        screen.click(button);
        screen.assert_role("alert", "Say why, for the history.");
    }
    assert_eq!(calls().len(), 1, "nothing is sent without a reason");
}

#[test]
fn auth_006_the_admin_sets_a_flag_for_everyone_or_one_person() {
    will_answer(200, &flags_sample());
    let mut screen = open(flags);
    // The fields have no name of their own: the reason is the first one.
    screen.type_in("", " trying it out ");

    let after = FlagsPage {
        flags: vec![],
        history: vec![],
        ..flags_sample()
    };
    will_answer(200, &flags_sample());
    screen.pick(
        "State of the sponsor flag for everyone",
        StateView::On.as_str(),
    );
    screen.click("Save");
    assert_eq!(
        last_sent(),
        json!({"action": "set_state", "flag": "sponsor", "state": "on", "why": "trying it out"})
    );
    screen.assert_role("status", "Saved. It works the next time they load a page.");

    will_answer(200, &flags_sample());
    screen.pick("Person for the sponsor flag", "auth0|ann");
    screen.pick("Their choice for the sponsor flag", "off");
    screen.click("Give them this choice");
    assert_eq!(
        last_sent(),
        json!({
            "action": "set_for", "sub": "auth0|ann", "flag": "sponsor",
            "choice": "off", "why": "trying it out", "ends_at": null
        })
    );

    will_be_down("The app's server can't be reached.");
    screen.click("Clear");
    screen.assert_role("alert", "The app's server can't be reached.");

    will_answer(200, &after);
    screen.click("Clear");
    assert_eq!(
        last_sent(),
        json!({"action": "clear_for", "sub": "auth0|ann", "flag": "sponsor", "why": "trying it out"})
    );
    let html = screen.html();
    assert!(html.contains("This app has no flags yet."), "{html}");
    assert!(html.contains("No changes yet."), "{html}");
}

fn personas() -> Element {
    rsx! { PersonasAdmin { url: URL, token: TOKEN } }
}

#[test]
fn auth_008_a_persona_starts_and_stops() {
    will_answer(200, &personas_sample(false));
    let mut screen = open(personas);

    will_answer(200, &personas_sample(true));
    screen.click("See the app as Guardian");
    assert_eq!(
        last_sent(),
        json!({"action": "start", "persona": "guardian"})
    );
    screen.assert_role("status", "Reload any open page to see it.");

    will_be_down("The app's server can't be reached.");
    screen.click("Stop");
    screen.assert_role("alert", "The app's server can't be reached.");

    will_answer(200, &personas_sample(false));
    screen.click("Stop");
    assert_eq!(last_sent(), json!({"action": "stop"}));
    screen.assert_role("status", "You're seeing the app as yourself again.");
}

/// The switcher in an app that keeps who is signed in in memory.
fn switcher() -> Element {
    let mut heard = use_signal(String::new);
    let on_change = move |page: PersonasPage| {
        heard.set(page.active.map_or("nobody".to_owned(), |a| a.name));
    };
    rsx! {
        p { "The app shows {heard}" }
        PersonaSwitcher { url: URL, token: TOKEN, on_change }
    }
}

#[test]
fn auth_008_the_switcher_tells_the_app_who_it_shows() {
    let mut two = personas_sample(false);
    let mut fan = two.personas[0].clone();
    (fan.key, fan.name) = ("new_fan".into(), "New fan".into());
    two.personas.push(fan);
    will_answer(200, &two);
    let mut screen = open(switcher);

    will_answer(200, &personas_sample(true));
    screen.pick("Persona to view the app as", "new_fan");
    screen.click("View as");
    assert_eq!(
        last_sent(),
        json!({"action": "start", "persona": "new_fan"})
    );
    screen.assert_role("paragraph", "The app shows Guardian");

    will_answer(200, &two);
    screen.click("Stop");
    screen.assert_role("paragraph", "The app shows nobody");
}

#[test]
fn the_banners_stop_answers_the_page_or_a_sentence() {
    will_answer(200, &personas_sample(false));
    let stop = || {
        let answer = std::cell::RefCell::new(None);
        let mut dom = VirtualDom::new(|| rsx! {});
        dom.rebuild_in_place();
        dom.in_scope(ScopeId::ROOT, || {
            let mut task = std::pin::pin!(stop_persona(URL, TOKEN));
            let mut context = std::task::Context::from_waker(std::task::Waker::noop());
            if let std::task::Poll::Ready(done) = task.as_mut().poll(&mut context) {
                *answer.borrow_mut() = Some(done);
            }
        });
        answer.into_inner().unwrap()
    };
    assert_eq!(stop(), Ok(personas_sample(false)));
    assert_eq!(last_sent(), json!({"action": "stop"}));
}

fn sign_in() -> SignIn {
    SignIn {
        url: URL.into(),
        access_token: TOKEN.into(),
        id_token: Some("id-token".into()),
    }
}

/// The delete button in an app that counts what it hears.
fn delete() -> Element {
    let mut heard = use_signal(String::new);
    rsx! {
        p { "Heard: {heard}" }
        DeleteAccount {
            app: "Cookbook",
            sign_in: sign_in(),
            on_sign_in_again: move |()| heard.set("sign in again".to_owned()),
            on_done: move |_| heard.set("deleted".to_owned()),
        }
    }
}

fn refused(sign_in_again: bool) -> Refused {
    Refused {
        error: "Try again in a minute.".into(),
        sign_in_again,
    }
}

const DELETED: AccountState = AccountState::Deleted {
    erase_at: DEC_12_2026 * 1000,
};

#[test]
fn auth_009_deleting_is_one_button_and_one_confirm() {
    let mut screen = open(delete);
    screen.click("Delete my account");
    screen.click("Cancel");
    assert!(calls().is_empty(), "nothing is sent until they confirm");

    screen.click("Delete my account");
    will_answer(503, &refused(false));
    screen.click("Delete my account");
    screen.assert_role("alert", "Try again in a minute.");

    will_answer(200, &DELETED);
    screen.click("Delete my account");
    assert_eq!(
        last_sent(),
        json!({"action": "delete", "id_token": "id-token"})
    );
    screen.assert_role("paragraph", "Heard: deleted");
    screen.assert_role("status", "erased for good on Dec 12, 2026");
}

#[test]
fn auth_009_erasing_now_with_an_old_sign_in_asks_for_a_new_one() {
    let mut screen = open(delete);
    screen.click("Delete my account");
    will_answer(403, &refused(true));
    screen.click("Erase now instead");
    assert_eq!(last_sent()["action"], "erase_now");
    screen.click("Sign in again");
    screen.assert_role("paragraph", "Heard: sign in again");
}

fn gate() -> Element {
    rsx! {
        AccountGate { sign_in: sign_in(), on_sign_in_again: |()| {}, p { "Their recipes" } }
    }
}

#[test]
fn auth_009_a_deleted_account_can_be_kept() {
    will_answer(200, &DELETED);
    let mut screen = open(gate);
    screen.assert_role("heading", "This account is deleted");
    assert!(!screen.html().contains("Their recipes"));

    will_answer(503, &refused(false));
    screen.click("Keep my account");
    screen.assert_role("alert", "Try again in a minute.");

    will_answer(403, &refused(true));
    screen.click("Erase now instead");
    screen.click("Sign in again");

    will_answer(200, &AccountState::Open);
    screen.click("Keep my account");
    assert_eq!(last_sent()["action"], "keep");
    screen.assert_role("paragraph", "Their recipes");
}
