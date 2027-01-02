//! Each page's title and description, so a browser tab, a bookmark and a
//! search result say which page it is (WEB-101 in `standards/docs/web.md`).

use cookbook_core::Recipe;
use dioxus::prelude::*;

use crate::canonical_url;
use crate::curators;
use crate::index::Index;
use crate::route::Route;
use crate::schedule::get_week_plan;

/// The home page's title and description. `index.html` has the same; release
/// puts each page's own in its file (`site.rs`).
const HOME: (&str, &str) = (
    "The Engineer's 365 Cookbook",
    "A recipe for every day of the year, and a meal plan with one shopping list for every week.",
);

/// The longest title, in characters; a longer one leaves out the site's name.
const TITLE_MAX: usize = 60;
/// The longest description, in characters.
const DESCRIPTION_MAX: usize = 160;

/// A page's title and description.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Words {
    pub title: String,
    /// `None` for a recipe, whose file says ([`recipe_description`]).
    pub description: Option<String>,
}

impl Words {
    /// A page named `page`: `Pumpkin Bread · Cookbook`.
    fn new(page: &str, description: &str) -> Self {
        let named = format!("{page} · Cookbook");
        Self {
            title: if named.chars().count() > TITLE_MAX {
                page.to_string()
            } else {
                named
            },
            description: Some(shortened(description)),
        }
    }
}

/// `text`, cut after a whole word when a search result would cut it anyway.
fn shortened(text: &str) -> String {
    if text.chars().count() <= DESCRIPTION_MAX {
        return text.to_string();
    }
    let cut: String = text.chars().take(DESCRIPTION_MAX).collect();
    let words = cut
        .rsplit_once(' ')
        .map_or(cut.as_str(), |(words, _)| words);
    format!("{}…", words.trim_end_matches([',', ';', ':', '.']))
}

/// The title and description of `route`.
pub fn words(route: &Route) -> Words {
    match route {
        Route::Home {} => Words {
            title: HOME.0.to_string(),
            description: Some(HOME.1.to_string()),
        },
        Route::Recipe { day } => recipe_words(*day),
        Route::Plan { week } => plan_words(*week),
        Route::BookStart {} => book_words(1),
        Route::Book { page } => book_words(*page),
        Route::Privacy {} => Words::new(
            "Privacy",
            "What the cookbook keeps in your browser and sends, and how to have it deleted.",
        ),
        Route::Curators {} if curators::ON => Words::new(
            "Curators",
            "Where the cookbook's curators see how far each recipe has come.",
        ),
        Route::Curators {} | Route::PageNotFound { .. } => not_found_words(),
    }
}

fn not_found_words() -> Words {
    Words::new("Page not found", "There is no page at this address.")
}

fn recipe_words(day: u32) -> Words {
    Index::global()
        .recipe(day)
        .map_or_else(not_found_words, |recipe| Words {
            description: None,
            ..Words::new(&recipe.title, "")
        })
}

/// What a search result says about `recipe`.
pub fn recipe_description(recipe: &Recipe) -> String {
    let description = recipe.description.as_deref();
    description.map_or_else(|| format!("How to cook {}.", recipe.title), shortened)
}

fn plan_words(week: u32) -> Words {
    let Some(plan) = get_week_plan(week) else {
        return not_found_words();
    };
    let theme = plan
        .curated_theme()
        .map(|theme| format!(" ({theme})"))
        .unwrap_or_default();
    Words::new(
        &format!("Week {week} plan"),
        &format!("Seven dinners and one shopping list for week {week}{theme}."),
    )
}

fn book_words(page: usize) -> Words {
    Words::new(
        &format!("The book, page {page}"),
        &format!("Page {page} of the cookbook as it will print."),
    )
}

/// Sets the title, the description and the canonical link for the page on
/// screen.
///
/// Not `document::Title`: Dioxus sets that through `eval`, which the site's
/// CSP refuses, so the title would stay as it was. Nor `document::Link`,
/// which would add a second canonical link to the one in the page's file.
/// This writes to the page itself, each time the route changes.
#[component]
pub fn PageHead() -> Element {
    let route = use_route::<Route>();
    let words = words(&route);
    let canonical = canonical_url(&route);
    use_effect(use_reactive!(|(words, canonical)| {
        set_head(&words.title, canonical.as_deref());
        if let Some(description) = &words.description {
            set_description(description);
        }
    }));
    rsx! {}
}

#[cfg(target_arch = "wasm32")]
fn set_head(title: &str, canonical: Option<&str>) {
    let Some(document) = web_sys::window().and_then(|window| window.document()) else {
        return;
    };
    document.set_title(title);

    // A courtesy to search engines: the page works the same without it.
    let link = document.query_selector("link[rel=\"canonical\"]");
    match (link.ok().flatten(), canonical) {
        (Some(link), Some(href)) => {
            let _ = link.set_attribute("href", href);
        }
        (Some(link), None) => link.remove(),
        (None, Some(href)) => {
            if let (Some(head), Ok(link)) = (document.head(), document.create_element("link")) {
                let _ = link.set_attribute("rel", "canonical");
                let _ = link.set_attribute("href", href);
                let _ = head.append_child(&link);
            }
        }
        (None, None) => {}
    }
}

/// Sets the page's description.
#[cfg(target_arch = "wasm32")]
pub fn set_description(description: &str) {
    let document = web_sys::window().and_then(|window| window.document());
    // `index.html` always has the tag.
    if let Some(Ok(Some(meta))) =
        document.map(|document| document.query_selector("meta[name=\"description\"]"))
    {
        let _ = meta.set_attribute("content", description);
    }
}

/// Outside a browser there is no page to name.
#[cfg(not(target_arch = "wasm32"))]
fn set_head(_title: &str, _canonical: Option<&str>) {}

/// Outside a browser there is no page to describe.
#[cfg(not(target_arch = "wasm32"))]
pub fn set_description(_description: &str) {}

#[cfg(test)]
mod tests {
    use super::*;
    use cookbook_core::RecipeReader;

    #[test]
    fn each_page_is_named_then_the_site() {
        for (path, title) in [
            ("/", "The Engineer's 365 Cookbook"),
            ("/recipe/170", "Jerk Chicken · Cookbook"),
            ("/plan/48", "Week 48 plan · Cookbook"),
            ("/book", "The book, page 1 · Cookbook"),
            ("/book/12", "The book, page 12 · Cookbook"),
            ("/privacy", "Privacy · Cookbook"),
            ("/recipe/0", "Page not found · Cookbook"),
            ("/plan/54", "Page not found · Cookbook"),
            ("/no/such/page", "Page not found · Cookbook"),
        ] {
            let route = path.parse::<Route>().ok();
            let words = route.as_ref().map(words);
            assert_eq!(
                words.as_ref().map(|w| w.title.as_str()),
                Some(title),
                "{path}"
            );
            let described = words.and_then(|w| w.description);
            assert_eq!(described.is_none(), path == "/recipe/170", "{path}");
        }
    }

    #[test]
    fn every_recipe_has_its_own_title_and_description_of_a_length_search_shows() {
        let mut titles = std::collections::BTreeSet::new();
        for day in 1..=365 {
            let title = recipe_words(day).title;
            let store = cookbook_data_md::embedded::EmbeddedRecipeStore::global();
            let description = recipe_description(&store.get_by_id(&format!("day-{day}")).unwrap());
            assert!(!description.is_empty(), "{title}");
            assert!(title.chars().count() <= TITLE_MAX, "{title}");
            assert!(
                description.chars().count() <= DESCRIPTION_MAX,
                "{description}"
            );
            assert!(titles.insert(title.clone()), "{title} twice");
        }
    }

    #[test]
    fn a_plans_description_names_its_theme() {
        let plan = get_week_plan(48).and_then(|plan| plan.curated_theme().map(str::to_string));
        let description = plan_words(48).description.unwrap();
        assert!(plan.is_some_and(|theme| description.contains(&theme)));
    }

    /// `dx` fills `{app_title}` from `Dioxus.toml`, and adds it to any other
    /// title, which made every page "CookbookCookbook".
    #[test]
    fn the_page_before_the_app_starts_has_one_title_and_the_home_description() {
        let html = include_str!("../../index.html");
        let dioxus = include_str!("../../Dioxus.toml");
        assert!(html.contains("<title>{app_title}</title>"));
        assert!(dioxus.contains(&format!("title = \"{}\"", HOME.0)));
        assert!(html.contains(&format!(
            "<meta name=\"description\" content=\"{}\">",
            HOME.1
        )));
    }
}
