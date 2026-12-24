//! "Share with an expert" in Practice settings (`share.rs`). During a
//! guardian's learner session, with guardian features back on, the
//! guardian types an expert's email and taps Ask: a request for this
//! learner that they approve under Sharing (sparkhill decision 0006 item
//! 5), where they also share directly, answer requests and stop sharing.
//! Without a session there is no learner to ask for, so the panel says
//! where sharing is. Nothing is shared from this panel.

use crate::Route;
use crate::components::learner_session::SessionState;
use crate::grown_ups::{GrownUpsPart, Part};
use crate::share;
use dioxus::prelude::*;

const BUTTON_STYLE: &str = "background-color: #0E7A80; color: white; border: none; padding: 10px 12px; border-radius: 8px; font-size: 1rem; cursor: pointer;";
const WAITING_BUTTON_STYLE: &str = "background-color: #0E7A80; color: white; border: none; padding: 10px 12px; border-radius: 8px; font-size: 1rem; opacity: 0.5; cursor: not-allowed;";

/// How the panel names the learner to a grown-up: their `name`, else the
/// Student name the key was made from, but never an internal key (the
/// default learner, `progress::DEFAULT_LEARNER`, or a session learner's
/// `@<id>`), which reads as a name nobody typed: then "this learner".
fn shown_name(learner: &str, name: Option<String>) -> String {
    name.map(|name| name.trim().to_owned())
        .filter(|name| !name.is_empty())
        .or_else(|| {
            (learner != crate::progress::DEFAULT_LEARNER && !learner.starts_with('@'))
                .then(|| learner.to_owned())
        })
        .unwrap_or_else(|| "this learner".to_owned())
}

/// The panel for `learner`, the key the learner's practice is kept under,
/// called by `shown_name` in its words. `session` is the ID of the
/// learner in a guardian's session on this device, if one runs.
#[component]
pub fn SharePanel(
    learner: String,
    #[props(default)] name: Option<String>,
    #[props(default)] session: Option<String>,
) -> Element {
    let shown = shown_name(&learner, name);
    let state = try_use_context::<SessionState>();
    let token = state.and_then(|s| (s.phase)().guardian_token().map(str::to_owned));
    rsx! {
        section {
            class: "share-panel",
            "aria-label": "Share with an expert",
            style: "border: 2px solid #0E7A80; border-radius: 8px; padding: 10px 12px 12px; margin-top: 18px; display: flex; flex-direction: column; gap: 12px; color: #072A40;",
            h2 { style: "margin: 0; color: #0E7A80; font-size: 1.1rem;", "Share with an expert" }
            if let (Some(session), Some(token)) = (session, token) {
                GrownUpsPart { part: Part::AskToShare { shown, session, token } }
            } else {
                p { style: "margin: 0; font-size: 0.9rem;",
                    "If one of Blue Eel's experts asks to see {shown}'s practice, a parent or guardian shares it from their account: sign in, add the learner under My learners, then share under "
                    SharingLink {}
                    ". Nothing is shared from this device."
                }
            }
        }
    }
}

/// A link to the guardian's Sharing view: the router's, which keeps the
/// guardian's token in memory, or a plain one outside it (a test of the
/// panel alone).
#[component]
fn SharingLink() -> Element {
    if try_use_context::<dioxus::router::RouterContext>().is_some() {
        rsx! { Link { to: Route::Sharing {}, "Sharing" } }
    } else {
        rsx! { a { href: "/sharing", "Sharing" } }
    }
}

/// The email form for the session's learner `session`, with the
/// guardian's `token`.
#[component]
pub fn AskForm(shown: String, session: String, token: String) -> Element {
    let mut email = use_signal(String::new);
    let mut busy = use_signal(|| false);
    let mut notice = use_signal(|| None::<Result<&'static str, String>>);
    let on_ask = move |e: FormEvent| {
        e.prevent_default();
        let action = share::ask(&session, &email());
        let token = token.clone();
        spawn(async move {
            busy.set(true);
            match crate::grants::send(&token, Some(&action)).await {
                Ok(_) => {
                    notice.set(Some(Ok(share::ASKED)));
                    email.set(String::new());
                }
                Err(words) => notice.set(Some(Err(words))),
            }
            busy.set(false);
        });
    };
    let waiting = busy() || email().trim().is_empty();
    rsx! {
        p { style: "margin: 0; font-size: 0.9rem;",
            "If one of Blue Eel's experts asks to see {shown}'s practice, type the email they sign in with. This only asks: you approve it under "
            SharingLink {}
            ", after reading what it shares."
        }
        form {
            style: "display: flex; flex-direction: column; gap: 10px;",
            onsubmit: on_ask,
            label { style: "display: flex; flex-direction: column; gap: 6px;",
                "Expert's email"
                input {
                    r#type: "email",
                    name: "expert-email",
                    autocomplete: "off",
                    maxlength: 254,
                    required: true,
                    value: "{email}",
                    style: "font-size: 1rem; padding: 8px 10px; border: 2px solid #178CA4; border-radius: 8px; background: white;",
                    oninput: move |e| email.set(e.value()),
                }
            }
            button {
                r#type: "submit",
                style: if waiting { WAITING_BUTTON_STYLE } else { BUTTON_STYLE },
                disabled: waiting,
                "Ask"
            }
        }
        if let Some(result) = notice() {
            p {
                role: "status",
                style: if result.is_ok() { "margin: 0; color: #0E7A80;" } else { "margin: 0; color: #9B1C1C;" },
                {result.clone().map_or_else(|words| words, str::to_owned)}
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::shown_name;
    use crate::progress::{DEFAULT_LEARNER, session_learner};

    #[test]
    fn an_internal_key_is_never_shown_as_a_name() {
        assert_eq!(shown_name(DEFAULT_LEARNER, None), "this learner");
        assert_eq!(shown_name(&session_learner("l1"), None), "this learner");
        assert_eq!(
            shown_name(DEFAULT_LEARNER, Some("  ".into())),
            "this learner"
        );
    }

    #[test]
    fn a_name_a_grown_up_typed_is_shown() {
        assert_eq!(shown_name("Ada", None), "Ada");
        assert_eq!(shown_name(&session_learner("l1"), Some("Bo".into())), "Bo");
    }
}
