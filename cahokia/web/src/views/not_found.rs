use crate::route::Route;
use dioxus::prelude::*;

/// Shown for any address no other route matches, such as a mistyped link.
/// `segments` is that address; the page never repeats it.
#[component]
pub fn NotFound(segments: Vec<String>) -> Element {
    rsx! {
        div {
            class: "page-content",
            h2 { "Page not found" }
            p {
                "There's nothing at this address. It may be mistyped, or the page may have moved."
            }
            ul {
                li {
                    Link { to: Route::Home {}, "Go to the home page" }
                }
                li {
                    Link { to: Route::FamilyTree {}, "See the family tree" }
                }
            }
        }
    }
}
