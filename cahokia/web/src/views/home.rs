use crate::route::Route;
use dioxus::prelude::*;
use ui::Hero;

#[component]
pub fn Home() -> Element {
    rsx! {
        Hero {
            Link { class: "hero-action", to: Route::FamilyTree {}, "See a family tree" }
        }
    }
}
