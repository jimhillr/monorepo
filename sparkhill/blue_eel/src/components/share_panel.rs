//! "Share with an expert" (sparkhill decision 0005), in a guest's Practice
//! settings and a guardian's Sharing view (decision 0007 item 3): an adult types an expert's email, agrees to the plain list of
//! what is shared, and taps Share; the list below names each expert this
//! learner shares with, with Remove, and Stop sharing deletes everything.
//! Nothing is sent until the adult taps Share (`share.rs`).

use crate::share::{self, Shared, WHAT_IS_SHARED};
use dioxus::document::eval;
use dioxus::prelude::*;

const BUTTON_STYLE: &str = "background-color: #0E7A80; color: white; border: none; padding: 10px 12px; border-radius: 8px; font-size: 1rem; cursor: pointer;";
const WAITING_BUTTON_STYLE: &str = "background-color: #0E7A80; color: white; border: none; padding: 10px 12px; border-radius: 8px; font-size: 1rem; opacity: 0.5; cursor: not-allowed;";
const QUIET_BUTTON_STYLE: &str = "background: white; color: #0E7A80; border: 2px solid #0E7A80; padding: 6px 10px; border-radius: 8px; font-size: 0.9rem; cursor: pointer;";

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
/// called by `shown_name` in its words.
#[component]
pub fn SharePanel(learner: String, #[props(default)] name: Option<String>) -> Element {
    let shown = shown_name(&learner, name);
    let mut email = use_signal(String::new);
    let mut agreed = use_signal(|| false);
    let mut busy = use_signal(|| false);
    let mut shared = use_signal(Shared::default);
    let mut notice = use_signal(|| None::<Result<String, String>>);

    // Ask once who this learner already shares with; a learner who never
    // shared makes no request at all.
    let reading = learner.clone();
    use_future(move || {
        let learner = reading.clone();
        async move {
            let answer = eval(&share::grants_js(&learner, None))
                .join::<String>()
                .await
                .unwrap_or_default();
            if let Ok(now) = share::read(&answer) {
                shared.set(now);
            }
        }
    });

    let call = move |learner: String, action: String, done: &'static str| {
        spawn(async move {
            busy.set(true);
            let answer = eval(&share::grants_js(&learner, Some(&action)))
                .join::<String>()
                .await
                .unwrap_or_default();
            match share::read(&answer) {
                Ok(now) => {
                    shared.set(now);
                    notice.set(Some(Ok(done.to_owned())));
                    email.set(String::new());
                    agreed.set(false);
                }
                Err(words) => notice.set(Some(Err(words))),
            }
            busy.set(false);
        });
    };

    let sharer = learner.clone();
    let on_share = move |e: FormEvent| {
        e.prevent_default();
        call(
            sharer.clone(),
            share::grant(&email(), agreed()),
            "Shared. The expert will see this learner's practice from now on.",
        );
    };
    let stopper = learner.clone();
    let experts = shared().experts;
    let code = shared().code;

    rsx! {
        section {
            class: "share-panel",
            "aria-label": "Share with an expert",
            style: "border: 2px solid #0E7A80; border-radius: 8px; padding: 10px 12px 12px; margin-top: 18px; display: flex; flex-direction: column; gap: 12px; color: #072A40;",
            h3 { style: "margin: 0; color: #0E7A80; font-size: 1.1rem;", "Share with an expert" }
            p { style: "margin: 0; font-size: 0.9rem;",
                "For a grown-up: if one of Blue Eel's experts asks to see {shown}'s practice, type the email they sign in with. Nothing is shared until you do."
            }
            dl { class: "share-what", style: "margin: 0; font-size: 0.85rem; display: flex; flex-direction: column; gap: 6px;",
                for (title, words) in WHAT_IS_SHARED {
                    div {
                        dt { style: "font-weight: bold;", "{title}" }
                        dd { style: "margin: 0;", "{words}" }
                    }
                }
            }
            form {
                style: "display: flex; flex-direction: column; gap: 10px;",
                onsubmit: on_share,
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
                label { style: "display: flex; gap: 8px; align-items: flex-start; font-size: 0.9rem;",
                    input {
                        r#type: "checkbox",
                        name: "agreed",
                        checked: agreed(),
                        onchange: move |e| agreed.set(e.checked()),
                    }
                    "I'm this learner's parent, guardian or teacher, and I agree to share what is listed above."
                }
                button {
                    r#type: "submit",
                    style: if busy() || !agreed() || email().trim().is_empty() { WAITING_BUTTON_STYLE } else { BUTTON_STYLE },
                    disabled: busy() || !agreed() || email().trim().is_empty(),
                    "Share"
                }
            }
            if let Some(result) = notice() {
                p {
                    role: "status",
                    style: if result.is_ok() { "margin: 0; color: #0E7A80;" } else { "margin: 0; color: #9B1C1C;" },
                    {result.clone().unwrap_or_else(|words| words)}
                }
            }
            if !experts.is_empty() {
                div { class: "share-list", style: "display: flex; flex-direction: column; gap: 8px;",
                    p { style: "margin: 0; font-size: 0.9rem;",
                        "Shared with these experts. They see this learner as {code}."
                    }
                    ul { style: "margin: 0; padding: 0; list-style: none; display: flex; flex-direction: column; gap: 6px;",
                        for expert in experts {
                            li { style: "display: flex; justify-content: space-between; align-items: center; gap: 8px;",
                                span { style: "overflow-wrap: anywhere;", "{expert}" }
                                button {
                                    r#type: "button",
                                    style: QUIET_BUTTON_STYLE,
                                    disabled: busy(),
                                    "aria-label": "Stop sharing with {expert}",
                                    onclick: {
                                        let learner = learner.clone();
                                        let expert = expert.clone();
                                        move |_| call(learner.clone(), share::revoke(&expert), "Removed. That expert can't see this learner any more.")
                                    },
                                    "Remove"
                                }
                            }
                        }
                    }
                    button {
                        r#type: "button",
                        style: QUIET_BUTTON_STYLE,
                        disabled: busy(),
                        onclick: move |_| call(stopper.clone(), share::STOP.to_owned(), "Sharing stopped, and everything shared was deleted."),
                        "Stop sharing and delete what was shared"
                    }
                }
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
