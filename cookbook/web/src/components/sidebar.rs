//! The sidebar: the main links on phones, this week's recipes, nearby plans and the appearance picker.

use dioxus::prelude::*;

use crate::phone::{focus_page_heading, is_phone_width};
use crate::route::Route;
use crate::schedule::{
    get_current_day_of_year, get_current_week_of_year, get_sidebar_plan_weeks,
    get_sidebar_recipe_days,
};

#[component]
pub fn Sidebar() -> Element {
    let mut sidebar_visible = use_context::<Signal<bool>>();
    let recipe_days = get_sidebar_recipe_days();
    let plan_weeks = get_sidebar_plan_weeks();
    let today = get_current_day_of_year();
    let current_week = get_current_week_of_year();

    // On a phone the open menu pushes the page off the screen, so picking a
    // link closes it. The effect runs once the picked page is on screen.
    let mut picked = use_signal(|| false);
    use_effect(move || {
        if picked() {
            picked.set(false);
            focus_page_heading();
        }
    });
    let on_pick = move |_: MouseEvent| {
        if is_phone_width() {
            sidebar_visible.set(false);
            picked.set(true);
        }
    };

    rsx! {
        aside {
            id: "sidebar",
            class: if !sidebar_visible() { "hidden" } else { "" },
            // The header's links, shown here only below 768 px, where the
            // header hides them to stay on one row.
            nav {
                class: "sidebar-nav",
                "aria-label": "Main",
                Link { to: Route::Home {}, onclick: on_pick, "Home" }
                Link { to: Route::Recipe { day: today }, onclick: on_pick, "Recipes" }
                Link { to: Route::Plan { week: current_week }, onclick: on_pick, "Plans" }
            }
            h2 { "Quick Navigation" }

            div {
                class: "sidebar-section",
                h3 { "Daily Recipes" }
                for (day, formatted_date) in recipe_days {
                    Link { to: Route::Recipe { day }, onclick: on_pick, "{formatted_date}" }
                }
            }

            div {
                class: "sidebar-section",
                h3 { "Weekly Plans" }
                for (week, formatted_date) in plan_weeks {
                    Link { to: Route::Plan { week }, onclick: on_pick, "Week {week}: {formatted_date}" }
                }
            }

            div {
                class: "sidebar-appearance",
                design_system_dioxus::ThemePicker {}
            }
        }
    }
}
