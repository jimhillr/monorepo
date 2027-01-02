//! The book viewer: the printed book, one page at a time, at its trim shape.
//!
//! Every page is in the document. The screen shows the current one, scaled to
//! fit the window; printing shows them all at the trim size (`book.css`), so
//! what you see is what prints. The layout is `cookbook_core::book`.

use std::sync::OnceLock;

use cookbook_core::Recipe;
use cookbook_core::book::{Book as BookLayout, BookRecipe, IndexLine, Page};
use design_system_dioxus::{Icon, IconName};
use dioxus::prelude::*;

use crate::components::MarkdownBlocks;
use crate::components::book_keys::{page_for_key, use_document_keys};
use crate::components::home::INTRO_MD;
use crate::content::{BOOK_PATH, Fetched, NotHere, use_file};
use crate::first_paint;
use crate::route::Route;
use crate::schedule::{get_week_plan, recipe_weekday_in_plan, written_ahead};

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

impl Placed {
    /// `recipe` where the year's plans put it, or `None` without a day.
    fn new(recipe: Recipe) -> Option<Self> {
        let day = recipe.id.strip_prefix("day-")?.parse().ok()?;
        let (week, weekday) = recipe_weekday_in_plan(day).unzip();
        let plan = week.and_then(get_week_plan);
        Some(Self {
            day,
            recipe,
            week,
            weekday,
            theme: plan.and_then(|plan| plan.curated_theme().map(str::to_string)),
        })
    }
}

/// The book, laid out once and kept until the page closes.
#[derive(Clone, Copy)]
pub struct LaidOut(&'static BookLayout<'static>);

/// There is only ever one, so none needs reading to compare.
impl PartialEq for LaidOut {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::eq(self.0, other.0)
    }
}

static PLACED: OnceLock<Vec<Placed>> = OnceLock::new();
static BOOK: OnceLock<BookLayout<'static>> = OnceLock::new();

/// The book made of the recipes in `files` ([`BOOK_PATH`]'s text), or
/// `None` when it holds none.
fn lay_out(files: &str) -> Option<LaidOut> {
    let placed = PLACED.get_or_init(|| {
        cookbook_data_md::recipes_in(files)
            .into_iter()
            .filter_map(Placed::new)
            .collect()
    });
    if placed.is_empty() {
        return None;
    }
    let recipes = placed.iter().map(|p| BookRecipe {
        recipe: &p.recipe,
        day: p.day,
        week: p.week,
        weekday: p.weekday,
        theme: p.theme.as_deref(),
    });
    Some(LaidOut(
        BOOK.get_or_init(|| BookLayout::new(recipes.collect())),
    ))
}

/// How many pages the book has, for writing each one's file.
#[cfg(not(target_arch = "wasm32"))]
pub fn book_pages() -> usize {
    crate::files::at(BOOK_PATH)
        .and_then(|files| lay_out(&files))
        .map_or(0, |book| book.0.len())
}

/// `/book`: the viewer at the title page.
#[component]
pub fn BookStart() -> Element {
    rsx! { Book { page: 1 } }
}

/// `/book/:page`: the viewer at one page, once the recipes have arrived.
#[component]
pub fn Book(page: usize) -> Element {
    let file = use_file(BOOK_PATH.to_string(), lay_out);
    // Turning back to the book needs no second wait.
    let here = BOOK.get().map(LaidOut);
    match (here, &file.fetched) {
        (Some(book), _) | (None, &Fetched::Ready(book)) => rsx! { BookPages { book, page } },
        (None, other) => rsx! {
            div {
                class: "book-viewer",
                nav {
                    class: "book-toolbar",
                    "aria-label": "Book pages",
                    Link { class: "book-back", to: Route::Home {}, Icon { name: IconName::ArrowLeft } " Cookbook" }
                }
                main {
                    NotHere {
                        what: "the book",
                        waiting: *other == Fetched::Waiting,
                        try_again: file.try_again,
                    }
                }
            }
        },
    }
}

#[component]
fn BookPages(book: LaidOut, page: usize) -> Element {
    let book = book.0;
    let page = book.clamp_page(page);
    let last = book.len();
    let mut overflows = use_signal(|| false);
    let nav = navigator();
    // A page written ahead holds the sheet on screen, not the whole book.
    let whole = !written_ahead();

    // Measure the page on screen: a page whose content runs past its bottom
    // edge would be cut off in print, so say so above it.
    use_effect(use_reactive!(|page| {
        first_paint::done();
        overflows.set(page_overflows(page));
    }));

    use_document_keys(use_callback(move |key: String| {
        if let Some(to) = page_for_key(&key, page, last) {
            nav.push(Route::Book { page: to });
        }
    }));

    rsx! {
        div {
            class: "book-viewer",
            nav {
                class: "book-toolbar",
                "aria-label": "Book pages",
                Link { class: "book-back", to: Route::Home {}, Icon { name: IconName::ArrowLeft } " Cookbook" }
                div {
                    class: "book-pager",
                    if page > 1 {
                        Link { class: "book-prev", to: Route::Book { page: page - 1 }, rel: "prev", Icon { name: IconName::ChevronLeft } " Previous" }
                    }
                    span { class: "book-position", "aria-live": "polite", "Page {page} of {last}" }
                    if page < last {
                        Link { class: "book-next", to: Route::Book { page: page + 1 }, rel: "next", "Next " Icon { name: IconName::ChevronRight } }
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
                for (i, content) in book.pages().iter().enumerate().filter(|(i, _)| whole || i + 1 == page) {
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
    use cookbook_core::RecipeStatus;

    fn book() -> &'static BookLayout<'static> {
        lay_out(&crate::files::at(BOOK_PATH).unwrap()).unwrap().0
    }

    fn placed_recipes() -> &'static [Placed] {
        book();
        PLACED.get().unwrap()
    }

    #[test]
    fn the_book_holds_every_written_recipe_and_no_placeholders() {
        let book = book();
        let written = cookbook_data_md::embedded::recipe_files()
            .into_iter()
            .filter_map(|(day, file)| cookbook_data_md::recipe_for_day(file, day).ok())
            .filter(|recipe| recipe.status != RecipeStatus::Placeholder)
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
            assert!(
                placed.week.is_some(),
                "day {} ({}) is in no week's plan",
                placed.day,
                placed.recipe.title
            );
        }
    }
}
