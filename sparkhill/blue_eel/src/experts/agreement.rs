//! The expert agreement (sparkhill decision 0006 item 2): what an
//! appointed expert accepts at their first sign-in after the admin
//! approved them, before any learner's practice reaches them (decision
//! 0008 item 7; the Worker keeps when they agreed). The admin vets each
//! person before appointing them.
//! The wording is a plain draft; the legal review (HUM-EQXE) replaces it
//! when it answers (Jim, 2026-12-14: pending, not blocking).

use dioxus::prelude::*;

/// What an expert agrees to, in order. The first is the age rule every
/// role but learner has (decision 0006 item 2).
pub const TERMS: [&str; 5] = [
    "You are 18 or over.",
    "You use what learners share with you only to review their practice for Blue Eel.",
    "You never try to find out who a learner is: you see a code, never a name, and you keep it that way.",
    "You don't copy, save or pass on a learner's drawings, and you stop looking at them once a guardian stops sharing.",
    "Blue Eel uses the notes and answers you write to decide what to change. The admin can let an agent, an AI assistant, read them without your name to write to-dos. Your words stay stored in Blue Eel, and you never write about a learner in them.",
];

/// The agreement, as a card.
#[component]
pub fn ExpertAgreement() -> Element {
    rsx! {
        section { class: "manage-card expert-agreement", "aria-labelledby": "expert-agreement-title",
            h2 { id: "expert-agreement-title", "The expert agreement" }
            p { "As one of Blue Eel's domain experts, you agree that:" }
            ul {
                for (i, term) in TERMS.iter().enumerate() { li { key: "{i}", "{term}" } }
            }
            p { class: "manage-note",
                "This is draft wording until our legal review approves it."
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_agreement_says_experts_are_adults_first() {
        let mut dom = VirtualDom::new(ExpertAgreement);
        dom.rebuild_in_place();
        let html = dioxus_ssr::render(&dom).replace("&#39;", "'");
        assert!(TERMS[0].contains("18 or over"));
        for term in TERMS {
            assert!(html.contains(term), "{term}");
        }
        assert!(html.contains("draft wording"));
        // Agents read what experts write (expert feedback phase 4).
        assert!(html.contains("an agent, an AI assistant, read them without your name"));
    }
}
