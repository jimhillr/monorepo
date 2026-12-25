//! The expert agreement (sparkhill decision 0006 item 2): what an
//! appointed expert accepts at their first sign-in after the admin
//! approved them, before any learner's practice reaches them (decision
//! 0008 item 7; the Worker keeps when they agreed and to which version).
//! When it changes they are asked again before any of their pages
//! (standards decision 0057). The admin vets each
//! person before appointing them.
//! The wording is a plain draft; the legal review (HUM-EQXE) replaces it
//! when it answers (Jim, 2026-12-14: pending, not blocking).

use dioxus::prelude::*;

// What an expert agrees to, from `../docs/privacy/expert-agreement.toml`:
// `VERSION`, `CHANGED` and `TERMS`, written by build.rs.
include!(concat!(env!("OUT_DIR"), "/expert_agreement.rs"));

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
