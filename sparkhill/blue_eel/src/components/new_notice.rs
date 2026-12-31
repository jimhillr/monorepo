//! What Blue Eel keeps has changed (standards decision 0057): an adult who
//! agreed to an older learner notice (decision 0006 item 6) reads what
//! changed and the whole list, and agrees, before Blue Eel keeps anything
//! new. My learners shows it in place of the family, My students above the
//! class. The Worker says when, with `GuardianPage::agree_again`, and
//! refuses anything new until then; seeing, saving and deleting never wait.

use crate::components::my_learners::NoticeList;
use crate::guardian_mode::wire::{GuardianAction, NoticeItem};
use dioxus::prelude::*;

/// What `changed`, the whole notice at version `notice`, and **Agree and
/// continue**.
#[component]
pub fn NewNotice(
    changed: String,
    notice: u32,
    items: Vec<NoticeItem>,
    busy: bool,
    on_action: EventHandler<GuardianAction>,
) -> Element {
    rsx! {
        section { class: "new-notice eel-card", "aria-labelledby": "new-notice-title",
            h2 { id: "new-notice-title", class: "eel-title eel-title-2", "What Blue Eel keeps has changed" }
            p { class: "eel-plain", "{changed}" }
            p { class: "eel-note",
                "Nothing new is kept until you agree. You can still see, save, correct or delete what is already kept."
            }
            details {
                summary { "Everything Blue Eel keeps (notice version {notice})" }
                NoticeList { items }
            }
            button {
                r#type: "button",
                class: "eel-button",
                disabled: busy,
                onclick: move |_| on_action.call(GuardianAction::AgreeNotice { notice }),
                "Agree and continue"
            }
        }
    }
}
