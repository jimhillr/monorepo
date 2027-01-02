//! A recipe page, by recipe day (1-365).

use cookbook_core::calendar::WEEKDAYS;
use cookbook_core::credit::credit;
use cookbook_core::duration;
use cookbook_core::safety::{allergen_line, label_line, undercooked_notes};
use cookbook_core::start_ahead;
use cookbook_core::{Recipe as Dish, RecipeStatus};
use design_system_dioxus::{Icon, IconName};
use dioxus::prelude::*;

use crate::components::head::{recipe_description, set_description};
use crate::content::{Fetched, NotHere, use_recipe};
use crate::index::Index;
use crate::route::Route;
use crate::schedule::{adjacent_recipe_days, recipe_day_in_plan, recipe_weekday_in_plan, today};

#[component]
pub fn Recipe(day: u32) -> Element {
    let Some(known) = Index::global().recipe(day) else {
        return rsx! {
            div {
                class: "recipe-container",
                h1 { "Invalid Day" }
                p { "Day {day} is not valid. Please select a day between 1 and 365." }
                Link { to: Route::Home {}, "Back to Home" }
            }
        };
    };
    let placeholder = known.status == RecipeStatus::Placeholder;
    rsx! { RecipeOn { day, title: known.title.clone(), placeholder } }
}

/// The page of recipe `day`, called `title`: its name and the days around
/// it at once, and the recipe itself when its file arrives.
#[component]
fn RecipeOn(day: u32, title: String, placeholder: bool) -> Element {
    let recipe = use_recipe(day);
    let description = match &recipe.fetched {
        Fetched::Ready(recipe) => Some(recipe_description(recipe)),
        _ => None,
    };
    use_effect(use_reactive!(|description| {
        if let Some(description) = description {
            set_description(&description);
        }
    }));

    // The day and week the plan puts this recipe on, so a shared link says
    // when it's for and leads to the week's shopping list.
    let today = today();
    let in_plan = today.and_then(|today| recipe_day_in_plan(day, today));
    let (previous_day, next_day) = adjacent_recipe_days(day, in_plan.map(|(_, date)| date));

    rsx! {
        div {
            class: "recipe-container",
            h1 { "{title}" }

            // A generated placeholder holds the day's place; say so before
            // anyone cooks or shops from it.
            if placeholder {
                p {
                    class: "placeholder-note recipe-placeholder-note",
                    role: "note",
                    strong { "Not a real recipe yet: " }
                    "this day is still being written. Please don't cook from it yet; it's left off the week's shopping list."
                }
            }

            if let Some((week, date)) = in_plan {
                p {
                    class: "recipe-when",
                    time { datetime: "{date}", {date.format("%A %-d %B").to_string()} }
                    " · "
                    Link { to: Route::Plan { week }, "Week {week}'s plan and shopping list" }
                }
            } else if let Some((week, weekday)) = recipe_weekday_in_plan(day) {
                p {
                    class: "recipe-when",
                    "{WEEKDAYS[weekday]} · "
                    Link { to: Route::Plan { week }, "Week {week}'s plan and shopping list" }
                }
            }

            match &recipe.fetched {
                Fetched::Ready(recipe) => render_recipe(recipe),
                other => rsx! {
                    NotHere {
                        what: "this recipe",
                        waiting: *other == Fetched::Waiting,
                        try_again: recipe.try_again,
                    }
                },
            }

            nav {
                class: "recipe-day-nav",
                "aria-label": "Other days",
                Link { to: Route::Recipe { day: previous_day }, rel: "prev", Icon { name: IconName::ArrowLeft } " Previous day" }
                Link { to: Route::Recipe { day: next_day }, rel: "next", "Next day " Icon { name: IconName::ArrowRight } }
            }

            Link { to: Route::Home {}, class: "back-link", Icon { name: IconName::ArrowLeft } " Back to Home" }
        }
    }
}

/// Everything the recipe's file says, from its description to its source.
fn render_recipe(recipe: &Dish) -> Element {
    rsx! {
        if let Some(description) = &recipe.description {
            p { class: "recipe-description", "{description}" }
        }

        if let Some(ahead) = recipe.start_ahead_minutes {
            p {
                class: "recipe-start-ahead",
                Icon { name: IconName::Moon }
                strong { " {start_ahead::advice(ahead)}." }
            }
        }

        div {
            class: "recipe-metadata",
            if let Some(prep_time) = recipe.prep_time_minutes {
                span { class: "metadata-item", Icon { name: IconName::Timer } " Prep: {duration::short(prep_time)}" }
            }
            if let Some(cook_time) = recipe.cook_time_minutes {
                span { class: "metadata-item", Icon { name: IconName::Flame } " Cook: {duration::short(cook_time)}" }
            }
            if let Some(servings) = recipe.servings {
                span { class: "metadata-item", Icon { name: IconName::Servings } " Servings: {servings}" }
            }
            if let Some(yields) = &recipe.yields {
                span { class: "metadata-item", Icon { name: IconName::Pot } " Makes: {yields}" }
            }
        }

        // Safety facts for a real recipe: allergens worked out
        // from the ingredients and the USDA safe temperature.
        if recipe.status != RecipeStatus::Placeholder {
            div {
                class: "recipe-safety",
                if let Some(temperature) = &recipe.safe_temperature {
                    p {
                        class: "recipe-safe-temperature",
                        strong { "Safe internal temperature: " }
                        "{temperature}, checked with an instant-read thermometer."
                    }
                }
                // Right under the safe temperature, so two
                // numbers on the page never just disagree.
                for note in undercooked_notes(recipe) {
                    p { class: "recipe-undercooked", "{note}" }
                }
                if let Some(allergens) = allergen_line(recipe) {
                    p { class: "recipe-allergens", strong { "{allergens}" } }
                }
                if let Some(labels) = label_line(recipe) {
                    p { class: "recipe-label-check", "{labels}" }
                }
                p {
                    class: "recipe-safety-caveat",
                    "Allergens and diet tags are worked out from the ingredient list, so treat them as a guide and check the labels on what you buy."
                }
                if recipe.status == RecipeStatus::Draft {
                    p {
                        class: "recipe-draft-note",
                        "Not yet kitchen-tested: we haven't cooked this one from this page yet."
                    }
                }
            }
        }

        if !recipe.ingredients.is_empty() {
            div {
                class: "recipe-section",
                h2 { "Ingredients" }
                ul {
                    class: "recipe-list",
                    for ingredient in &recipe.ingredients {
                        li { "{ingredient}" }
                    }
                }
            }
        }

        if !recipe.equipment.is_empty() {
            div {
                class: "recipe-section",
                h2 { "Equipment" }
                ul {
                    class: "recipe-list",
                    for item in &recipe.equipment {
                        li { "{item}" }
                    }
                }
            }
        }

        if !recipe.instructions.is_empty() {
            div {
                class: "recipe-section",
                h2 { "Instructions" }
                ol {
                    class: "recipe-list",
                    for instruction in &recipe.instructions {
                        li { "{instruction}" }
                    }
                }
            }
        }

        if recipe.tags.iter().any(|tag| !tag.starts_with("day-")) {
            div {
                class: "recipe-tags",
                // `day-N` is an internal ID, not a tag for readers.
                for tag in recipe.tags.iter().filter(|tag| !tag.starts_with("day-")) {
                    span { class: "tag", "{tag}" }
                }
            }
        }

        if let Some(source) = &recipe.source {
            Source { source: source.clone() }
        }
    }
}

/// Who the recipe came from, with a link to theirs.
#[component]
fn Source(source: String) -> Element {
    let credit = credit(&source);
    rsx! {
        p {
            class: "recipe-source",
            "{credit.before}"
            if let Some(link) = credit.link {
                a { href: "{link.url}", rel: "noopener noreferrer", "{link.site}" }
            }
            "{credit.after}"
        }
    }
}

#[cfg(test)]
mod tests {
    use std::rc::Rc;

    use dioxus::history::{History, MemoryHistory};

    use super::*;
    use cookbook_core::RecipeReader;
    use cookbook_data_md::embedded::EmbeddedRecipeStore;

    /// Just the recipe page, without the site's header and footer.
    #[derive(Clone, Routable, Debug, PartialEq)]
    enum Page {
        #[route("/recipe/:day", Recipe)]
        Recipe { day: u32 },
    }

    fn render(day: u32) -> String {
        fn app() -> Element {
            rsx! { Router::<Page> {} }
        }
        let history: Rc<dyn History> =
            Rc::new(MemoryHistory::with_initial_path(Page::Recipe { day }));
        let mut dom = VirtualDom::new(app).with_root_context(history);
        dom.rebuild_in_place();
        dioxus_ssr::render(&dom)
    }

    #[test]
    fn a_step_below_the_usda_temperature_is_called_a_choice() {
        let steak = render(365);
        assert!(steak.contains("145°F (63°C) for the steak"), "{steak}");
        assert!(
            steak.contains("Step 3 stops at 125°F, for medium-rare. That is a choice"),
            "{steak}"
        );
        assert!(!render(357).contains("recipe-undercooked"));
    }

    #[test]
    fn a_dish_that_waits_overnight_says_when_to_start() {
        let london_broil = render(188);
        assert!(
            london_broil.contains("Start the night before, or at least 6 hours before you cook."),
            "{london_broil}"
        );
        assert!(!render(357).contains("recipe-start-ahead"));
    }

    #[test]
    fn a_recipe_shows_what_to_cook_with_and_links_to_who_inspired_it() {
        let roast = render(357);
        let at = |text: &str| {
            roast
                .find(text)
                .unwrap_or_else(|| panic!("{text}: {roast}"))
        };
        assert!(at("Large Dutch oven with a lid") < at(">Instructions<"));
        assert!(at(">Instructions<") < at("Inspired by "));
        assert!(roast.contains(r#"rel="noopener noreferrer""#), "{roast}");
    }

    #[test]
    fn a_recipe_says_what_it_makes_when_servings_do_not() {
        let made = (1..=365).find_map(|day| {
            let store = EmbeddedRecipeStore::global();
            let recipe = store.get_by_id(&format!("day-{day}")).ok()?;
            Some((day, recipe.yields?))
        });
        assert!(
            made.is_some_and(|(day, yields)| {
                render(day).contains(&format!("Makes: {yields}<"))
            })
        );
    }

    #[test]
    fn slow_dishes_show_their_cook_time_in_hours() {
        for (day, title, cook) in [
            (357, "Classic Pot Roast", "Cook: 3 h 30 min<"),
            (349, "Beef and Barley Stew", "Cook: 2 h<"),
            (174, "", "Cook: 4 h<"),
        ] {
            let page = render(day);
            assert!(page.contains(title), "day {day}: {page}");
            assert!(page.contains(cook), "day {day}: {page}");
        }
    }
}
