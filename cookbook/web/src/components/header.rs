//! The header and the page layout around every route.

use chrono::NaiveDate;
use design_system_dioxus::{Icon, IconName};
use dioxus::prelude::*;

use crate::auth::render_auth_section;
use crate::components::{Footer, Sidebar};
use crate::route::Route;
use crate::schedule::{iso_week, recipe_day_for_date, today};

/// The links to the site's main pages: home, `today`'s recipe and this
/// week's plan. A page written ahead doesn't know which those are, so its
/// last two lead nowhere until the app starts.
#[component]
pub fn MainLinks(
    today: Option<NaiveDate>,
    #[props(default)] onclick: EventHandler<MouseEvent>,
) -> Element {
    rsx! {
        Link { to: Route::Home {}, onclick, "Home" }
        if let Some(today) = today {
            Link { to: Route::Recipe { day: recipe_day_for_date(today) }, onclick, "Recipes" }
            Link { to: Route::Plan { week: iso_week(today) }, onclick, "Plans" }
        } else {
            a { "Recipes" }
            a { "Plans" }
        }
    }
}

#[component]
pub fn Header() -> Element {
    let mut sidebar_visible = use_context::<Signal<bool>>();

    let today = today();

    rsx! {
        header {
            id: "header",
            div {
                class: "header-left",
                button {
                    class: "hamburger-btn",
                    onclick: move |_| {
                        sidebar_visible.set(!sidebar_visible());
                    },
                    "aria-label": "Menu",
                    "aria-expanded": "{sidebar_visible}",
                    Icon { name: IconName::Menu }
                }
                // The site's name, not a heading: each page has its own h1.
                Link { to: Route::Home {}, class: "header-title", "Cookbook" }
            }
            // Below 768 px these links move into the sidebar (see Sidebar),
            // so the header stays on one row.
            nav {
                class: "header-nav",
                "aria-label": "Main",
                MainLinks { today }
            }
            div {
                class: "header-auth",
                { render_auth_section() }
            }
        }

        Sidebar {}

        div {
            id: "content",
            class: if !sidebar_visible() { "sidebar-hidden" } else { "" },
            main { Outlet::<Route> {} }
            Footer {}
        }
    }
}
