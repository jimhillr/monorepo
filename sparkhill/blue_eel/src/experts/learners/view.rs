//! The Learners page: the learners guardians share with the signed-in
//! expert, through grants they approve (`held.rs`). [`LearnersIntro`] only
//! renders what it is given, so the SSR tests check it natively.

use dioxus::prelude::*;

use super::held::HeldGrants;

/// The page, for the expert with `token`.
#[component]
pub fn LearnersView(token: String) -> Element {
    let grants_on = use_signal(|| false);
    // The heading stays while the grants load or fail, so the view always
    // has its one h1, named as the left bar names it.
    rsx! {
        section { class: "learners", "aria-labelledby": "learners-title",
            h1 { id: "learners-title", "Learners shared with me" }
            LearnersIntro { on: grants_on() }
            HeldGrants { token, on: grants_on, kind: crate::grants::wire::Kind::Expert }
        }
    }
}

/// What the page says above the grants: while sharing is off (the Worker
/// answers 503), that it isn't open yet.
#[component]
pub fn LearnersIntro(on: bool) -> Element {
    rsx! {
        p { class: "manage-lead",
            "Learners whose parent or guardian shared them with you. A guardian approves each share for one learner, and you confirm it with the consent form they signed. They can stop it at any time."
        }
        if !on {
            p { class: "learners-quiet", role: "status",
                "Sharing a learner isn't open yet. Learners appear here once it is and a guardian shares one with you."
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn render(on: bool) -> String {
        let mut dom = VirtualDom::new_with_props(LearnersIntro, LearnersIntroProps { on });
        dom.rebuild_in_place();
        dioxus_ssr::render(&dom).replace("&#39;", "'")
    }

    #[test]
    fn while_sharing_is_off_the_page_says_so() {
        let off = render(false);
        assert!(off.contains("Sharing a learner isn't open yet."), "{off}");
        let on = render(true);
        assert!(!on.contains("isn't open yet"), "{on}");
        // Decision 0005's device sharing is gone from the page's words.
        for html in [off, on] {
            assert!(html.contains("A guardian approves each share"));
            assert!(!html.contains("Share with an expert"));
            assert!(!html.contains("settings"));
        }
    }
}
