//! A week's plan page: the weekly theme, kitchen staples, shopping list and recipes by date.

use chrono::Local;
use cookbook_core::calendar::format_recipe_day;
use cookbook_core::shopping::ShoppingList;
use dioxus::prelude::*;

use crate::route::Route;
use crate::schedule::{get_week_plan, get_week_plan_days, get_week_shopping_list};

#[component]
pub fn Plan(week: u32) -> Element {
    if !(1..=53).contains(&week) {
        return rsx! {
            div {
                class: "plan-container",
                h1 { "Invalid Week" }
                p { "Week {week} is not valid. Please select a week between 1 and 53." }
                Link { to: Route::Home {}, "Back to Home" }
            }
        };
    }

    let plan = get_week_plan(week);
    let theme = plan.as_ref().and_then(|p| p.theme.as_deref());
    let staples: &[String] = plan.as_ref().map_or(&[], |p| p.staples.as_slice());
    let recipes: Vec<(u32, String, String)> = get_week_plan_days(week, Local::now().date_naive())
        .into_iter()
        .map(|(day, title, date)| {
            let when = date.map_or_else(|| format!("Day {day}"), format_recipe_day);
            (day, title, when)
        })
        .collect();
    let shopping_list = get_week_shopping_list(week);

    rsx! {
        div {
            class: "plan-container",
            h1 { "Meal Plan for Week {week}" }

            if let Some(theme) = theme {
                p {
                    class: "plan-theme",
                    span { class: "plan-theme-label", "Theme: " }
                    "{theme}"
                }
            }

            {render_plan_staples(staples)}
            {render_shopping_list(&shopping_list)}
            {render_plan_recipes(&recipes)}

            Link { to: Route::Home {}, class: "back-link", "← Back to Home" }
        }
    }
}

fn render_plan_staples(staples: &[String]) -> Element {
    if staples.is_empty() {
        return rsx! {};
    }

    rsx! {
        div {
            class: "plan-staples",
            h2 { "Kitchen Staples" }
            p {
                class: "plan-staples-note",
                "Assumed on hand for this week's recipes."
            }
            ul {
                class: "staples-list",
                for staple in staples {
                    li {
                        class: "staple-item",
                        "{staple}"
                    }
                }
            }
        }
    }
}

fn render_shopping_list(shopping_list: &ShoppingList) -> Element {
    rsx! {
        div {
            class: "plan-shopping-list",
            h2 { "Shopping List" }

            if shopping_list.is_empty() {
                p { "No ingredients needed for this week." }
            } else {
                ul {
                    class: "shopping-list",
                    for line in shopping_list.items.iter() {
                        li {
                            class: "shopping-item",
                            "{line}"
                        }
                    }
                }
                if !shopping_list.staples.is_empty() {
                    h3 { "Staples" }
                    p {
                        class: "shopping-staples-note",
                        "You may already have these."
                    }
                    ul {
                        class: "shopping-list shopping-staples",
                        for line in shopping_list.staples.iter() {
                            li {
                                class: "shopping-item",
                                "{line}"
                            }
                        }
                    }
                }
            }
        }
    }
}

fn render_plan_recipes(recipes: &[(u32, String, String)]) -> Element {
    rsx! {
        div {
            class: "plan-recipes",
            h2 { "Recipes This Week" }

            if recipes.is_empty() {
                p { "No recipes available for this week." }
            } else {
                ul {
                    class: "recipe-list",
                    for (day, title, when) in recipes {
                        li {
                            class: "recipe-item",
                            Link { to: Route::Recipe { day: *day }, "{title}" }
                            span { class: "recipe-day", " ({when})" }
                        }
                    }
                }
            }
        }
    }
}
