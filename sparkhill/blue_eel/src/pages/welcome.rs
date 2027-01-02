//! Welcome (sparkhill decision 0008 item 4): a new account is asked one
//! question, what brings you here. Three choices, each with one line on
//! what happens next, and **Carry on as a guest**. An account made
//! anywhere but on Create a free account is asked the person's age first
//! (`components/age.rs`). The chip's **Add a
//! role** opens the same page later. A choice starts that role's first
//! run: a guardian's is Set up your family on My learners
//! (`components/set_up_family.rs`), an expert's is asking to join on
//! the Experts page, and an educator's is Set up your students on My students
//! (`pages/my_students.rs`, item 6).

use crate::Route;
use crate::account::Role;
use crate::components::age::AgeFirst;
use crate::components::learner_session::SessionState;
use crate::components::page_head::{self, PageHead};
use crate::components::sign_in_here::SignInHere;
use dioxus::prelude::*;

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
                "Meet your students: make a program of letters and words, try it here, and share it as a link. Families can share their learners with you later."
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
            Choice::Educator => Route::MyStudents {},
            Choice::Expert => Route::Experts {},
        }
    }

    /// The role it starts, kept for this page load so its views open
    /// before its first run is done. An expert's waits for the admin.
    #[must_use]
    pub fn role(self) -> Option<Role> {
        match self {
            Choice::Guardian => Some(Role::Guardian),
            Choice::Educator => Some(Role::Educator),
            Choice::Expert => None,
        }
    }
}

#[component]
pub fn Welcome() -> Element {
    let state = use_context::<SessionState>();
    let signed_in = (state.account)().is_some();
    let nav = navigator();
    let pick = move |choice: Choice| {
        if let Some(started) = choice.role() {
            state.open_as(started);
        }
        nav.push(choice.route());
    };
    rsx! {
        PageHead { head: page_head::WELCOME.head }
        section {
            class: "eel-page",
            "aria-labelledby": "welcome-title",
            h1 { id: "welcome-title", class: "eel-title", "What brings you here?" }
            if signed_in {
                AgeFirst {
                    p { class: "eel-plain",
                        "Pick one to start. You can add another later from Add a role, in the menu at the top."
                    }
                    ul { class: "welcome-choices eel-list eel-stack eel-gap-10",
                        for choice in Choice::ALL {
                            li {
                                button {
                                    r#type: "button",
                                    class: "welcome-choice",
                                    onclick: move |_| pick(choice),
                                    span { class: "welcome-choice-name", "{choice.label()}" }
                                    span { class: "eel-note", "{choice.next()}" }
                                }
                            }
                        }
                    }
                }
                Link { to: Route::Home {}, class: "eel-way-back eel-start", "Carry on as a guest" }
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
        assert_eq!(Choice::Guardian.role(), Some(Role::Guardian));
        assert_eq!(Choice::Educator.route(), Route::MyStudents {});
        assert_eq!(Choice::Educator.role(), Some(Role::Educator));
        assert_eq!(Choice::Expert.role(), None);
    }
}
