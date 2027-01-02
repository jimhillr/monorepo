//! The words of the recipes, the plans and the book, fetched when a page
//! shows them. Each is a file next to the page, the same one agents read
//! (WEB-203): `/recipe/42.md`, `/plan/48.md` and `/book.md`. `files.rs`
//! writes them.

use cookbook_core::Recipe;
use cookbook_core::plan_sheet::PlanSheet;
use dioxus::prelude::*;

use crate::first_paint;

/// Every written recipe, one after another.
pub const BOOK_PATH: &str = "/book.md";

/// The file of recipe `day`.
pub fn recipe_path(day: u32) -> String {
    format!("/recipe/{day}.md")
}

/// The file of the plan for `week`.
pub fn plan_path(week: u32) -> String {
    format!("/plan/{week}.md")
}

/// How far a file has come.
#[derive(Debug, Clone, PartialEq)]
pub enum Fetched<T> {
    /// On its way.
    Waiting,
    /// Here, and read.
    Ready(T),
    /// It didn't arrive, or isn't what it should be.
    Missing,
}

/// A file a page shows, and a way to ask for it again.
#[derive(Clone, PartialEq)]
pub struct File<T: 'static> {
    pub fetched: Fetched<T>,
    pub try_again: Callback<()>,
}

/// Recipe `day`.
pub fn use_recipe(day: u32) -> File<Recipe> {
    use_file(recipe_path(day), |text| {
        cookbook_data_md::recipes_in(text).pop()
    })
}

/// The staples and the shopping list for `week`.
pub fn use_plan_sheet(week: u32) -> File<PlanSheet> {
    use_file(plan_path(week), PlanSheet::parse)
}

/// The file at `path`, understood by `read`.
pub fn use_file<T: Clone + PartialEq + 'static>(
    path: String,
    read: fn(&str) -> Option<T>,
) -> File<T> {
    let mut tries = use_signal(|| 0_u32);
    let try_again = use_callback(move |()| tries += 1);
    let wanted = (path, tries());
    let fetched = use_fetched(wanted, read);

    // The page is whole now, so it can take the place of its copy.
    let waiting = fetched == Fetched::Waiting;
    use_effect(use_reactive!(|waiting| {
        if !waiting {
            first_paint::done();
        }
    }));
    File { fetched, try_again }
}

#[cfg(target_arch = "wasm32")]
fn use_fetched<T: Clone + PartialEq + 'static>(
    wanted: (String, u32),
    read: fn(&str) -> Option<T>,
) -> Fetched<T> {
    let asked = wanted.clone();
    let got = use_resource(use_reactive!(|asked| async move {
        let text = fetch(&asked.0).await;
        (asked, text.as_deref().and_then(read))
    }));
    // An answer for the page the reader has just left is not this page's.
    match &*got.read() {
        Some((asked, Some(value))) if *asked == wanted => Fetched::Ready(value.clone()),
        Some((asked, None)) if *asked == wanted => Fetched::Missing,
        _ => Fetched::Waiting,
    }
}

/// Native builds (the prerender and the tests) read the files as they are
/// written.
#[cfg(not(target_arch = "wasm32"))]
fn use_fetched<T>((path, _): (String, u32), read: fn(&str) -> Option<T>) -> Fetched<T> {
    crate::files::at(&path)
        .as_deref()
        .and_then(read)
        .map_or(Fetched::Missing, Fetched::Ready)
}

/// The text of the file at `path` on this site. The browser's own `fetch`,
/// asked the way the page's `<link rel="preload">` asks, so a file already
/// on its way is not fetched twice.
#[cfg(target_arch = "wasm32")]
async fn fetch(path: &str) -> Option<String> {
    use wasm_bindgen_futures::JsFuture;
    use web_sys::wasm_bindgen::JsCast;

    let response = JsFuture::from(web_sys::window()?.fetch_with_str(path)).await;
    let response: web_sys::Response = response.ok()?.dyn_into().ok()?;
    if !response.ok() {
        return None;
    }
    JsFuture::from(response.text().ok()?)
        .await
        .ok()?
        .as_string()
}

/// What stands where a file's words will be: a line while `waiting`, then,
/// if they never came, what to do about it. `what` is "this recipe".
#[component]
pub fn NotHere(what: String, waiting: bool, try_again: Callback<()>) -> Element {
    if waiting {
        return rsx! {
            p { class: "content-note {first_paint::WAITING_CLASS}", role: "status", "Loading {what}…" }
        };
    }
    rsx! {
        div {
            class: "content-note",
            role: "alert",
            p { "We couldn't load {what}. Check your connection, then try again." }
            button { r#type: "button", onclick: move |_| try_again.call(()), "Try again" }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::components::test_page;

    fn note(waiting: bool) -> Element {
        rsx! { NotHere { what: "this recipe", waiting, try_again: |()| {} } }
    }

    #[test]
    fn a_page_says_it_is_loading_then_offers_another_try() {
        let waiting = test_page::render(|| note(true));
        assert!(waiting.contains("Loading this recipe…"), "{waiting}");
        assert!(waiting.contains(first_paint::WAITING_CLASS), "{waiting}");
        let missing = test_page::render(|| note(false));
        assert!(missing.contains("Try again"), "{missing}");
        assert!(!missing.contains(first_paint::WAITING_CLASS), "{missing}");
    }
}
