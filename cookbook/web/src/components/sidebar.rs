//! The sidebar: the main links on phones, this week's recipes, nearby plans and the appearance picker.

use cookbook_core::calendar::{WEEKDAYS, format_recipe_day};
use dioxus::prelude::*;

use crate::components::header::MainLinks;
use crate::phone::{focus_page_heading, is_phone_width};
use crate::route::Route;
use crate::schedule::{sidebar_plan_weeks, this_weeks_dinners, today};

/// The weekly plans in a page written ahead, which can't number them yet.
const COMING_WEEKS: [&str; 4] = ["This week", "Next week", "In two weeks", "In three weeks"];

#[component]
pub fn Sidebar() -> Element {
    let mut sidebar_visible = use_context::<Signal<bool>>();
    let today = today();
    let dinners = today.map(this_weeks_dinners);
    let plan_weeks = today.map(sidebar_plan_weeks);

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
                MainLinks { today, onclick: on_pick }
            }
            h2 { "Quick Navigation" }

            div {
                class: "sidebar-section",
                h3 { "Daily Recipes" }
                if dinners.is_none() {
                    for weekday in WEEKDAYS {
                        a { span { class: "sidebar-date", "{weekday}" } }
                    }
                }
                for dinner in dinners.into_iter().flatten() {
                    Link {
                        to: Route::Recipe { day: dinner.day },
                        onclick: on_pick,
                        if let Some(date) = dinner.date {
                            span { class: "sidebar-date", {format_recipe_day(date)} }
                            " "
                        }
                        span { class: "sidebar-dish", "{dinner.title}" }
                    }
                }
            }

            div {
                class: "sidebar-section",
                h3 { "Weekly Plans" }
                if plan_weeks.is_none() {
                    for week in COMING_WEEKS {
                        a { "{week}" }
                    }
                }
                for (week, formatted_date) in plan_weeks.into_iter().flatten() {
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
