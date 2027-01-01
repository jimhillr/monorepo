//! A week's plan page: the weekly theme (once curated), kitchen staples,
//! shopping list and recipes by date.

use chrono::{Local, NaiveDate};
use cookbook_core::Plan as WeekPlan;
use cookbook_core::calendar::{PlanDay, format_recipe_day};
use cookbook_core::shopping::{ShoppingList, staples_on_hand};
use cookbook_core::start_ahead;
use design_system_dioxus::{Icon, IconName};
use dioxus::prelude::*;

use crate::route::Route;
use crate::schedule::{get_week_plan, get_week_plan_days, get_week_shopping_list};

#[component]
pub fn Plan(week: u32) -> Element {
    rsx! {
        PlanOn { week, today: Local::now().date_naive() }
    }
}

/// The plan for `week` as it reads on `today`.
#[component]
fn PlanOn(week: u32, today: NaiveDate) -> Element {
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
    // A generated placeholder theme is left off until a curator sets one.
    let theme = plan.as_ref().and_then(WeekPlan::curated_theme);
    let plan_staples: &[String] = plan.as_ref().map_or(&[], |p| p.staples.as_slice());
    let recipes = get_week_plan_days(week, today);
    let placeholders = recipes.iter().filter(|d| d.placeholder).count();
    let shopping_list = get_week_shopping_list(week);
    // One staples list: the amounts the recipes use, then anything else the
    // plan assumes. The shopping list then holds only what to buy.
    let staples = staples_on_hand(plan_staples, &shopping_list.staples);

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

            {render_placeholder_note(placeholders, recipes.len())}
            // The dinners first: they are what the reader came for, and what
            // the staples and the shopping list are for.
            {render_plan_recipes(&recipes, today)}
            {render_plan_staples(&staples)}
            {render_shopping_list(&shopping_list, placeholders, recipes.len())}

            Link { to: Route::Home {}, class: "back-link", Icon { name: IconName::ArrowLeft } " Back to Home" }
        }
    }
}

/// Says plainly how many of the week's recipes are generated placeholders,
/// which the list marks and the shopping list leaves out.
fn render_placeholder_note(placeholders: usize, days: usize) -> Element {
    if placeholders == 0 {
        return rsx! {};
    }
    let text = placeholder_note(placeholders, days);

    rsx! {
        p {
            class: "placeholder-note plan-placeholder-note",
            role: "note",
            strong { "Not real recipes yet: " }
            "{text}"
        }
    }
}

/// The plan page's note for a week with `placeholders` of `days` not written yet.
fn placeholder_note(placeholders: usize, days: usize) -> String {
    if placeholders >= days {
        "this week's recipes are still being written. Please don't cook or shop from them yet."
            .to_string()
    } else if placeholders == 1 {
        "1 of this week's days is still being written. It's marked below and left off the shopping list."
            .to_string()
    } else {
        format!(
            "{placeholders} of this week's days are still being written. They're marked below and left off the shopping list."
        )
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
                "Assumed on hand. Check you have enough for this week's recipes."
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

fn render_shopping_list(shopping_list: &ShoppingList, placeholders: usize, days: usize) -> Element {
    let empty = if placeholders >= days && days > 0 {
        "Nothing to buy yet: none of this week's recipes are real yet."
    } else {
        "No ingredients needed for this week."
    };

    rsx! {
        div {
            class: "plan-shopping-list",
            h2 { "Shopping List" }

            if shopping_list.items.is_empty() {
                p { "{empty}" }
            } else {
                for (aisle, lines) in shopping_list.by_aisle() {
                    section {
                        class: "shopping-aisle",
                        h3 { "{aisle}" }
                        ul {
                            class: "shopping-list",
                            for line in lines {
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
}

fn render_plan_recipes(recipes: &[PlanDay], today: NaiveDate) -> Element {
    rsx! {
        div {
            class: "plan-recipes",
            h2 { "Recipes This Week" }

            if recipes.is_empty() {
                p { "No recipes available for this week." }
            } else {
                ul {
                    class: "recipe-list",
                    for recipe in recipes {
                        {render_plan_recipe(recipe, today)}
                    }
                }
            }
        }
    }
}

/// One day in the plan's recipe list; `today`'s is marked, and a placeholder
/// says it isn't real yet.
fn render_plan_recipe(recipe: &PlanDay, today: NaiveDate) -> Element {
    let day = recipe.day;
    let when = recipe
        .date
        .map_or_else(|| format!("Day {day}"), format_recipe_day);
    let is_today = recipe.date == Some(today);
    let class = if recipe.placeholder {
        "recipe-item placeholder"
    } else if is_today {
        "recipe-item today"
    } else {
        "recipe-item"
    };

    rsx! {
        li {
            class: "{class}",
            aria_current: is_today.then_some("date"),
            Link { to: Route::Recipe { day }, "{recipe.title}" }
            span { class: "recipe-day", " ({when})" }
            if is_today {
                span { class: "today-badge", "Today" }
            }
            if recipe.start_ahead_minutes.is_some() {
                span { class: "start-ahead-badge",
                    Icon { name: IconName::Moon }
                    " {start_ahead::night_before(recipe.date)}"
                }
            }
            if recipe.placeholder {
                span { class: "placeholder-badge", "Not a real recipe yet" }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::components::test_page;

    /// Week 48 of 2026, seen on Saturday 28 November and the week before.
    fn week_48(day: u32) -> Element {
        let today = NaiveDate::from_ymd_opt(2026, 11, day).unwrap();
        rsx! { PlanOn { week: 48, today } }
    }

    #[test]
    fn the_dinners_come_before_the_staples_and_the_shopping_list() {
        let page = test_page::render(|| week_48(28));
        let at = |heading: &str| {
            page.find(heading)
                .unwrap_or_else(|| panic!("{heading}: {page}"))
        };
        assert!(at("Recipes This Week") < at("Kitchen Staples"));
        assert!(at("Kitchen Staples") < at("Shopping List"));
    }

    #[test]
    fn only_todays_dinner_is_marked() {
        let page = test_page::render(|| week_48(28));
        let items: Vec<&str> = page.split("<li class=\"recipe-item").skip(1).collect();
        assert_eq!(items.len(), 7);
        for (i, item) in items.iter().enumerate() {
            assert_eq!(item.contains("aria-current=\"date\""), i == 5, "{item}");
            assert_eq!(item.contains(">Today<"), i == 5, "{item}");
        }
        assert!(!test_page::render(|| week_48(20)).contains("aria-current=\"date\""));
    }

    #[test]
    fn a_dinner_that_waits_overnight_names_the_night_to_start() {
        let page = test_page::render(|| {
            let today = NaiveDate::from_ymd_opt(2027, 6, 21).unwrap_or_default();
            rsx! { PlanOn { week: 25, today } }
        });
        let items: Vec<&str> = page.split("<li class=\"recipe-item").skip(1).collect();
        let starts = |dish: &str| {
            let item = items.iter().find(|item| item.contains(dish));
            item.and_then(|item| item.split_once("</svg> "))
                .map(|(_, rest)| rest.split('<').next().unwrap_or_default())
        };
        assert_eq!(starts("Jerk Chicken"), Some("Start Monday night"));
        assert_eq!(starts("Cuban Mojo Pork"), Some("Start Friday night"));
        assert_eq!(page.matches("start-ahead-badge").count(), 2, "{page}");
    }

    #[test]
    fn test_placeholder_note_says_how_many_days_are_not_real() {
        assert!(placeholder_note(7, 7).contains("still being written"));
        assert!(placeholder_note(7, 7).contains("don't cook or shop"));
        assert!(placeholder_note(1, 7).starts_with("1 of this week's days is"));
        assert!(placeholder_note(3, 7).starts_with("3 of this week's days are"));
        assert!(placeholder_note(3, 7).contains("left off the shopping list"));
    }
}
