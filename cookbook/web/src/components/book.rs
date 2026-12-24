//! The book viewer: the printed book, one page at a time, at its trim shape.
//!
//! Every page is in the document. The screen shows the current one, scaled to
//! fit the window; printing shows them all at the trim size (`book.css`), so
//! what you see is what prints. The layout is `cookbook_core::book`.

use std::sync::OnceLock;

use cookbook_core::book::{Book as BookLayout, BookRecipe, IndexLine, Page};
use cookbook_core::{PlanReader, Recipe, RecipeReader};
use cookbook_data_md::embedded::{EmbeddedPlanStore, EmbeddedRecipeStore};
use dioxus::prelude::*;

use crate::components::MarkdownBlocks;
use crate::components::home::INTRO_MD;
use crate::route::Route;

/// The book's title, as printed on its title page.
pub const BOOK_TITLE: &str = "The Engineer's 365 Cookbook";
/// The author, as printed on the title page.
pub const BOOK_AUTHOR: &str = "Jim R. Hill";

/// A recipe with where the year's plan puts it, owned so the book can borrow it.
struct Placed {
    day: u32,
    recipe: Recipe,
    week: Option<u32>,
    weekday: Option<usize>,
    theme: Option<String>,
}

/// Every day's recipe with its week, weekday and theme, read once.
fn placed_recipes() -> &'static [Placed] {
    static PLACED: OnceLock<Vec<Placed>> = OnceLock::new();
    PLACED.get_or_init(|| {
        let recipes = EmbeddedRecipeStore::global();
        let plans = EmbeddedPlanStore::global();
        let plans: Vec<_> = (1..=53)
            .filter_map(|week| plans.get_by_week(week).ok())
            .collect();
        (1..=365)
            .filter_map(|day| {
                let recipe = recipes.get_by_id(&format!("day-{day}")).ok()?;
                let slot = plans.iter().find_map(|plan| {
                    let weekday = plan.recipe_uuids.iter().position(|u| *u == recipe.uuid)?;
                    Some((plan.week, weekday, plan.curated_theme().map(str::to_string)))
                });
                let (week, weekday, theme) = match slot {
                    Some((week, weekday, theme)) => (Some(week), Some(weekday), theme),
                    None => (None, None, None),
                };
                Some(Placed {
                    day,
                    recipe,
                    week,
                    weekday,
                    theme,
                })
            })
            .collect()
    })
}

/// The book laid out from the embedded content, once.
pub fn book() -> &'static BookLayout<'static> {
    static BOOK: OnceLock<BookLayout<'static>> = OnceLock::new();
    BOOK.get_or_init(|| {
        BookLayout::new(
            placed_recipes()
                .iter()
                .map(|p| BookRecipe {
                    recipe: &p.recipe,
                    day: p.day,
                    week: p.week,
                    weekday: p.weekday,
                    theme: p.theme.as_deref(),
                })
                .collect(),
        )
    })
}

/// `/book`: the viewer at the title page.
#[component]
pub fn BookStart() -> Element {
    rsx! { Book { page: 1 } }
}

/// `/book/:page`: the viewer at one page.
#[component]
pub fn Book(page: usize) -> Element {
    let book = book();
    let page = book.clamp_page(page);
    let last = book.len();
    let mut overflows = use_signal(|| false);
    let nav = navigator();

    // Measure the page on screen: a page whose content runs past its bottom
    // edge would be cut off in print, so say so above it.
    use_effect(use_reactive!(|page| {
        overflows.set(page_overflows(page));
    }));

    let go = move |to: usize| {
        if (1..=last).contains(&to) && to != page {
            nav.push(Route::Book { page: to });
        }
    };

    rsx! {
        div {
            class: "book-viewer",
            tabindex: "0",
            onkeydown: move |event: KeyboardEvent| match event.key() {
                Key::ArrowRight | Key::PageDown => go(page + 1),
                Key::ArrowLeft | Key::PageUp => go(page.saturating_sub(1)),
                Key::Home => go(1),
                Key::End => go(last),
                _ => {}
            },
            nav {
                class: "book-toolbar",
                "aria-label": "Book pages",
                Link { class: "book-back", to: Route::Home {}, "← Cookbook" }
                div {
                    class: "book-pager",
                    if page > 1 {
                        Link { class: "book-prev", to: Route::Book { page: page - 1 }, rel: "prev", "‹ Previous" }
                    }
                    span { class: "book-position", "aria-live": "polite", "Page {page} of {last}" }
                    if page < last {
                        Link { class: "book-next", to: Route::Book { page: page + 1 }, rel: "next", "Next ›" }
                    }
                }
                div {
                    class: "book-jumps",
                    Link { to: Route::Book { page: 2 }, "Intro" }
                    if let Some(index) = book.index_start() {
                        Link { to: Route::Book { page: index }, "Index" }
                    }
                    button {
                        class: "book-print",
                        r#type: "button",
                        onclick: move |_| print(),
                        "Print"
                    }
                }
            }
            p {
                class: "book-status",
                "{book.recipe_count()} of 365 recipes written so far (placeholders are left out) · prints at 7 × 10 inches"
            }
            if overflows() {
                p {
                    class: "book-overflow",
                    role: "alert",
                    strong { "Too long for one page: " }
                    "this page runs past its bottom edge and would be cut off when printed."
                }
            }
            main {
                class: "book-stage",
                for (i, content) in book.pages().iter().enumerate() {
                    section {
                        key: "{i}",
                        class: if i + 1 == page { "book-sheet is-current" } else { "book-sheet" },
                        id: "book-page-{i + 1}",
                        "aria-label": "Page {i + 1}",
                        "data-page": "{i + 1}",
                        div {
                            class: "book-page {page_kind(content)}",
                            {render_page(content, i + 1)}
                        }
                    }
                }
            }
        }
    }
}

/// A class naming the kind of page, for its layout.
fn page_kind(page: &Page<'_>) -> &'static str {
    match page {
        Page::Title => "book-title-page",
        Page::Intro => "book-intro-page",
        Page::Recipe(_) => "book-recipe-page",
        Page::Index(_) => "book-index-page",
    }
}

fn render_page(page: &Page<'static>, number: usize) -> Element {
    match page {
        Page::Title => rsx! {
            div {
                class: "book-title-block",
                h1 { class: "book-title", "{BOOK_TITLE}" }
                p { class: "book-subtitle", "A year of weekly meal plans, one recipe a day" }
                p { class: "book-author", "{BOOK_AUTHOR}" }
            }
        },
        Page::Intro => rsx! {
            h2 { class: "book-heading", "Introduction" }
            div { class: "book-intro", MarkdownBlocks { markdown: INTRO_MD } }
            p {
                class: "book-safety book-safety-caveat",
                "Allergens and diet tags are worked out from the ingredient lists, so treat them as a guide and check the labels on what you buy."
            }
            p { class: "book-folio", "{number}" }
        },
        Page::Recipe(r) => render_recipe(r, number),
        Page::Index(lines) => rsx! {
            h2 { class: "book-heading", "Index" }
            ul {
                class: "book-index",
                for line in lines.iter() {
                    match line {
                        IndexLine::Letter(letter) => rsx! {
                            li { class: "book-index-letter", "{letter}" }
                        },
                        IndexLine::Entry { title, page } => rsx! {
                            li {
                                class: "book-index-entry",
                                Link { to: Route::Book { page: *page }, span { class: "book-index-title", "{title}" } }
                                span { class: "book-index-leader" }
                                span { class: "book-index-page", "{page}" }
                            }
                        },
                    }
                }
            }
            p { class: "book-folio", "{number}" }
        },
    }
}

fn render_recipe(r: &BookRecipe<'static>, number: usize) -> Element {
    let recipe = r.recipe;
    let facts = r.facts();
    let safety = r.safety();
    rsx! {
        p { class: "book-running-head", "{r.running_head()}" }
        h2 { class: "book-recipe-title", "{recipe.title}" }
        if let Some(description) = &recipe.description {
            p { class: "book-headnote", "{description}" }
        }
        if !facts.is_empty() {
            p { class: "book-facts", "{facts}" }
        }
        if !safety.is_empty() {
            p { class: "book-safety", "{safety}" }
        }
        div {
            class: "book-recipe-body",
            div {
                class: "book-ingredients",
                h3 { "Ingredients" }
                ul {
                    for item in recipe.ingredients.iter() {
                        li { "{item}" }
                    }
                }
                if !recipe.equipment.is_empty() {
                    h3 { "Equipment" }
                    ul {
                        for item in recipe.equipment.iter() {
                            li { "{item}" }
                        }
                    }
                }
            }
            div {
                class: "book-method",
                h3 { "Method" }
                ol {
                    for step in recipe.instructions.iter() {
                        li { "{step}" }
                    }
                }
            }
        }
        if let Some(source) = &recipe.source {
            p { class: "book-source", "{source}" }
        }
        p { class: "book-folio", "{number}" }
    }
}

/// Whether page `page`'s content is taller than the page, measured in the
/// browser. Always `false` off the web.
fn page_overflows(page: usize) -> bool {
    #[cfg(target_arch = "wasm32")]
    {
        let selector = format!("#book-page-{page} .book-page");
        web_sys::window()
            .and_then(|w| w.document())
            .and_then(|d| d.query_selector(&selector).ok().flatten())
            .is_some_and(|el| el.scroll_height() > el.client_height() + 1)
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = page;
        false
    }
}

/// Opens the browser's print dialog, which prints every page at trim size.
fn print() {
    #[cfg(target_arch = "wasm32")]
    if let Some(window) = web_sys::window() {
        let _ = window.print();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_book_holds_every_written_recipe_and_no_placeholders() {
        let book = book();
        let written = placed_recipes()
            .iter()
            .filter(|p| p.recipe.status != cookbook_core::RecipeStatus::Placeholder)
            .count();
        assert_eq!(book.recipe_count(), written);
        assert!(book.recipe_count() > 0, "some real recipes are written");
        assert_eq!(book.pages()[0], Page::Title);
        assert_eq!(book.pages()[1], Page::Intro);
    }

    #[test]
    fn every_recipe_in_the_book_is_in_the_index_once() {
        let book = book();
        let entries: Vec<usize> = book
            .pages()
            .iter()
            .filter_map(|p| match p {
                Page::Index(lines) => Some(lines),
                _ => None,
            })
            .flatten()
            .filter_map(|line| match line {
                IndexLine::Entry { page, .. } => Some(*page),
                IndexLine::Letter(_) => None,
            })
            .collect();
        assert_eq!(entries.len(), book.recipe_count());
        for page in entries {
            assert!(matches!(book.pages()[page - 1], Page::Recipe(_)));
        }
    }

    #[test]
    fn written_recipes_have_their_week_from_the_plans() {
        for placed in placed_recipes() {
            if placed.recipe.status != cookbook_core::RecipeStatus::Placeholder {
                assert!(
                    placed.week.is_some(),
                    "day {} ({}) is in no week's plan",
                    placed.day,
                    placed.recipe.title
                );
            }
        }
    }
}
