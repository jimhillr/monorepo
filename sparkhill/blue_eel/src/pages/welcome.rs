//! Welcome (sparkhill decision 0008 item 4): a new account is asked one
//! question, what brings you here. Three choices, each with one line on
//! what happens next, and **Carry on as a guest**. The chip's **Add a
//! role** opens the same page later. A choice starts that role's first
//! run: a guardian's is Set up your family on My learners
//! (`components/set_up_family.rs`), an expert's is asking to join on
//! the Experts page, and an educator's is Set up your class on My class
//! (`pages/my_class.rs`, item 6).

use crate::Route;
use crate::account::Role;
use crate::actor::save_role_js;
use crate::components::learner_session::SessionState;
use crate::components::page_head::{self, PageHead};
use crate::components::sign_in_here::SignInHere;
use dioxus::document::eval;
use dioxus::prelude::*;

const CHOICE: &str = "display: flex; flex-direction: column; align-items: flex-start; gap: 4px; width: 100%; text-align: left; background: white; border: 2px solid #178CA4; border-radius: 12px; padding: 12px 14px; color: #072A40; font: inherit; cursor: pointer; min-height: 44px; box-sizing: border-box;";
const QUIET: &str = "align-self: flex-start; color: #0E7A80; font-weight: 600;";

/// One answer to "what brings you here?".
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Choice {
    Guardian,
    Educator,
    Expert,
}

impl Choice {
    pub const ALL: [Choice; 3] = [Choice::Guardian, Choice::Educator, Choice::Expert];

    /// What the button says.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Choice::Guardian => "I'm a parent or guardian",
            Choice::Educator => "I teach",
            Choice::Expert => "I'm a reading or handwriting expert",
        }
    }

    /// What happens next, in one line.
    #[must_use]
    pub fn next(self) -> &'static str {
        match self {
            Choice::Guardian => {
                "Set up your family in four short steps: about you, what Blue Eel keeps, your first learner, then their first session."
            }
            Choice::Educator => {
                "Set up your class: make a program of letters and words, try it here, and share it as a link. Families can share their learners with you later."
            }
            Choice::Expert => {
                "Ask to join. Blue Eel appoints its experts, and you'll see where your request stands each time you sign in."
            }
        }
    }

    /// Where the choice goes.
    #[must_use]
    pub fn route(self) -> Route {
        match self {
            Choice::Guardian => Route::MyLearners {},
            Choice::Educator => Route::MyClass {},
            Choice::Expert => Route::Experts {},
        }
    }

    /// The role it starts, kept for this page load so its views open
    /// before its first run is done. An expert's waits for the admin.
    #[must_use]
    pub fn role(self) -> Option<(Role, &'static str)> {
        match self {
            Choice::Guardian => Some((Role::Guardian, "Guardian")),
            Choice::Educator => Some((Role::Educator, "Educator")),
            Choice::Expert => None,
        }
    }
}

#[component]
pub fn Welcome() -> Element {
    let state = use_context::<SessionState>();
    let mut account = state.account;
    let mut role = state.role;
    let signed_in = account().is_some();
    let nav = navigator();
    let mut pick = move |choice: Choice| {
        if let Some((started, word)) = choice.role() {
            account.with_mut(|a| {
                if let Some(a) = a.as_mut()
                    && !a.starting.contains(&started)
                {
                    a.starting.push(started);
                }
            });
            role.set(Some(word.to_owned()));
            eval(&save_role_js(word));
        }
        nav.push(choice.route());
    };
    rsx! {
        PageHead { head: page_head::WELCOME }
        section {
            "aria-labelledby": "welcome-title",
            style: "max-width: 560px; margin: 0 auto; color: #072A40; display: flex; flex-direction: column; gap: 14px;",
            h1 { id: "welcome-title", style: "margin: 0; color: #178CA4; font-size: 1.4rem;", "What brings you here?" }
            if signed_in {
                p { style: "margin: 0;",
                    "Pick one to start. You can add another later from Add a role, in the menu at the top."
                }
                ul { class: "welcome-choices", style: "list-style: none; margin: 0; padding: 0; display: flex; flex-direction: column; gap: 10px;",
                    for choice in Choice::ALL {
                        li {
                            button {
                                r#type: "button",
                                class: "welcome-choice",
                                style: CHOICE,
                                onclick: move |_| pick(choice),
                                span { style: "font-weight: 700; font-size: 1.05rem;", "{choice.label()}" }
                                span { style: "font-size: 0.9rem; color: #3D5A6C;", "{choice.next()}" }
                            }
                        }
                    }
                }
                Link { to: Route::Home {}, style: QUIET, "Carry on as a guest" }
            } else {
                SignInHere {
                    purpose: "Sign in, or make a free account, and Blue Eel asks what brings you here: a parent or guardian, a teacher, or a reading or handwriting expert.",
                    back: Route::Welcome {},
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_choice_says_what_happens_next_and_where_it_goes() {
        for choice in Choice::ALL {
            assert!(!choice.label().is_empty() && choice.next().ends_with('.'));
        }
        assert_eq!(Choice::Guardian.route(), Route::MyLearners {});
        assert_eq!(Choice::Expert.route(), Route::Experts {});
        assert_eq!(Choice::Guardian.role().map(|r| r.1), Some("Guardian"));
        assert_eq!(Choice::Educator.route(), Route::MyClass {});
        assert_eq!(Choice::Educator.role().map(|r| r.1), Some("Educator"));
        assert_eq!(Choice::Expert.role(), None);
    }
}
