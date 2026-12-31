//! Your partner. Sharing is the next phase of the MVP plan
//! (`../../../issues/mvp-partner-invite.md`).

use dioxus::prelude::*;

#[component]
pub fn Partner() -> Element {
    rsx! {
        h1 { "Partner" }
        p { "You can't share your list with a partner yet. Until then, nobody but you can see your lists." }
    }
}
