//! What a person reads on the way out, and on the way back.

use super::*;
use crate::wire::account::Action;

const DEC_12_2026: u64 = 1_797_033_600_000;

#[component]
fn DeletePage(step: Step, export: Option<String>) -> Element {
    rsx! {
        DeleteAccountView {
            app: "Cookbook",
            export,
            step,
            on_open: |_| {},
            on_ask: |_| {},
            on_sign_in_again: |()| {},
        }
    }
}

#[component]
fn KeepPage(gate: Gate) -> Element {
    rsx! { KeepAccountView { gate, busy: false, on_ask: |_| {}, on_sign_in_again: |()| {} } }
}

fn html(mut dom: VirtualDom) -> String {
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

fn delete_page(step: Step, export: Option<&str>) -> String {
    let export = export.map(str::to_owned);
    html(VirtualDom::new_with_props(
        DeletePage,
        DeletePageProps { step, export },
    ))
}

fn keep_page(gate: Gate) -> String {
    html(VirtualDom::new_with_props(KeepPage, KeepPageProps { gate }))
}

#[test]
fn auth_009_one_button_then_one_screen_that_says_what_goes() {
    let idle = delete_page(Step::Idle, None);
    assert_eq!(idle.matches("<button").count(), 1);
    assert!(idle.contains("Delete my account"));

    let confirm = delete_page(Step::Confirm(None), None);
    for words in ["every other app", "90 days", "Erase now instead", "Cancel"] {
        assert!(confirm.contains(words), "{words}: {confirm}");
    }
    assert!(!confirm.contains("Download my data"));
    let with_export = delete_page(Step::Confirm(None), Some("/export"));
    assert!(with_export.contains(r#"href="/export""#));
}

#[test]
fn an_old_sign_in_only_offers_a_new_one() {
    let page = delete_page(Step::SignInAgain, None);
    assert!(page.contains("Sign in again"));
    assert!(!page.contains("Erase now"));
}

#[test]
fn answers_lead_to_the_right_step() {
    let refused = |sign_in_again| Refused {
        error: "Try later.".into(),
        sign_in_again,
    };
    assert_eq!(Step::from_answer(Err(refused(true))), Step::SignInAgain);
    let failed = Step::from_answer(Err(refused(false)));
    assert!(delete_page(failed, None).contains("Try later."));
    let done = Step::from_answer(Ok(AccountState::Deleted {
        erase_at: DEC_12_2026,
    }));
    assert!(delete_page(done, None).contains("Dec 12, 2026"));
}

#[test]
fn auth_009_a_deleted_account_sees_only_how_to_keep_it() {
    let state = AccountState::Deleted {
        erase_at: DEC_12_2026,
    };
    let page = keep_page(Gate::Known(state, None));
    assert!(page.contains("Keep my account") && page.contains("Erase now instead"));
    assert_eq!(page.matches("<button").count(), 2);

    let again = keep_page(Gate::SignInAgain(state));
    assert!(again.contains("Sign in again") && !again.contains("Erase now instead"));
    let erasing = keep_page(Gate::Known(AccountState::Erasing, None));
    assert_eq!(erasing.matches("<button").count(), 0);
}

#[test]
fn the_id_token_goes_only_where_it_is_needed() {
    let sign_in = SignIn {
        url: "/api/account/deletion".into(),
        access_token: "a".into(),
        id_token: Some("i".into()),
    };
    assert_eq!(ask(&sign_in, Action::Keep).id_token, None);
    assert_eq!(ask(&sign_in, Action::Delete).id_token, Some("i".into()));
}
