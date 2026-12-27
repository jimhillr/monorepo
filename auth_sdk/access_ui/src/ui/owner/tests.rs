use design_system_pretend_device::Screen;

use super::*;
use crate::ui::NoAccess;
use crate::ui::client::pretend_worker::{calls, will_answer, will_be_down};
use crate::wire::MyRequest;

const REQUEST: &str = "/api/access/request";
const OWNER: &str = "/api/access/owner";
const BUTTON: &str = "Become an admin";

fn page() -> Element {
    rsx! {
        NoAccess {
            app: "Blue Eel",
            email: "jim@example.com".to_owned(),
            url: REQUEST,
            token: "access-token",
            owner_url: OWNER.to_owned(),
        }
    }
}

/// The "no access" page for someone the Worker says may, or may not,
/// become an admin.
fn open(may_become_admin: bool) -> Screen {
    // The page asks for their request, then whether they are the owner.
    will_answer(
        200,
        &MyRequest {
            requested_at: None,
            account_id: String::new(),
        },
    );
    will_answer(200, &OwnerPage { may_become_admin });
    let screen = Screen::new(page, (), &[]);
    let asked: Vec<_> = calls().into_iter().map(|c| (c.url, c.body)).collect();
    assert_eq!(
        asked,
        [(REQUEST.to_owned(), None), (OWNER.to_owned(), None)],
        "opening the page only looks"
    );
    screen
}

#[test]
fn auth_010_the_owner_presses_once_to_become_an_admin() {
    let mut screen = open(true);
    will_be_down("The app's server can't be reached.");
    screen.click(BUTTON);
    screen.assert_role("alert", "The app's server can't be reached.");

    will_answer(200, &OwnerPage::default());
    screen.click(BUTTON);
    let last = calls().pop().unwrap();
    assert_eq!((last.url.as_str(), last.body.as_deref()), (OWNER, Some("")));
    screen.assert_role("status", "You're an admin of Blue Eel now.");
    assert!(!screen.has_role("button", BUTTON));
}

#[test]
fn auth_010_anyone_else_never_sees_the_owners_button() {
    let screen = open(false);
    assert!(!screen.has_role("button", BUTTON));
    assert!(!screen.html().contains("owner"), "{}", screen.html());
    assert!(screen.has_role("button", "Request access"));
}
