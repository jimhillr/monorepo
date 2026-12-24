//! What a person reads when a sign-in didn't finish.

use super::*;
use crate::wire::sign_in::{AUTH0_BLOCKED, Ended, Refusals};

#[component]
fn Card(outcome: Outcome) -> Element {
    rsx! {
        SignInStopped {
            outcome,
            on_sign_in: |()| {},
            on_leave: |()| {},
            on_help: |()| {},
            blocked: rsx! { "Ask the front desk." },
            p { "Carry on as a guest" }
        }
    }
}

fn card(outcome: Outcome) -> String {
    let mut dom = VirtualDom::new_with_props(Card, CardProps { outcome });
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

/// The words on each button, in order.
fn buttons(html: &str) -> Vec<&str> {
    html.split("</button>")
        .filter_map(|part| part.split_once("<button")?.1.rsplit('>').next())
        .collect()
}

#[test]
fn every_outcome_is_announced_with_its_heading_and_next_step() {
    for (outcome, heading, next) in [
        (
            Outcome::ConfirmEmail,
            "Confirm your email to carry on",
            vec!["Sign in again"],
        ),
        (
            Outcome::Blocked,
            "This account can&#39;t sign in",
            vec!["Back to the app"],
        ),
        (Outcome::Left, "You left before signing in", vec!["Sign in"]),
        (
            Outcome::Elsewhere,
            "That sign-in started somewhere else",
            vec!["Sign in"],
        ),
        (
            Outcome::Unreachable,
            "We couldn&#39;t reach sign-in",
            vec!["Try again"],
        ),
        (
            Outcome::Other(Some("server_error".into())),
            "Sign-in didn&#39;t finish",
            vec!["Try again", "Get help"],
        ),
    ] {
        let html = card(outcome);
        assert!(html.contains(r#"role="alert""#), "{html}");
        assert!(html.contains(&format!("<h1>{heading}</h1>")), "{html}");
        assert_eq!(buttons(&html), next, "{html}");
        assert!(html.contains("Carry on as a guest"));
    }
}

#[test]
fn the_app_says_what_a_blocked_account_should_know_and_an_odd_code_can_be_told() {
    let blocked = card(Outcome::Blocked);
    assert!(blocked.contains("Ask the front desk."));
    let other = card(Outcome::Other(Some("server_error".into())));
    assert!(other.contains("<code>server_error</code>"));
    assert!(!other.contains("front desk"));
    assert!(!card(Outcome::Other(None)).contains("<code>"));
}

#[test]
fn words_written_into_a_link_are_never_drawn() {
    for code in ["access_denied", "unauthorized", "server_error", "Call 555"] {
        let ended = Ended {
            code: code.into(),
            description: "Call 555 0100 to unlock <b>your account</b>".into(),
            ..Ended::default()
        };
        let html = card(ended.outcome(&Refusals {
            unconfirmed: &[],
            blocked: &[AUTH0_BLOCKED],
        }));
        assert!(!html.contains("555") && !html.contains("unlock"), "{html}");
    }
}
