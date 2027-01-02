//! The page for an address that matches no route.

use chrono::NaiveDate;
use dioxus::prelude::*;

use crate::route::Route;
use crate::schedule::{iso_week, recipe_day_for_date, today};

#[component]
pub fn PageNotFound(route: Vec<String>) -> Element {
    rsx! {
        NotFoundOn { address: route.join("/"), today: today() }
    }
}

/// The page for the missing `address`, with ways on to what the reader most
/// likely came for on `today`. Written ahead, it is the page for every
/// missing address and names none.
#[component]
fn NotFoundOn(address: String, today: Option<NaiveDate>) -> Element {
    rsx! {
        div {
            class: "not-found",
            h1 { "Page not found" }
            p {
                "There is no page at "
                if today.is_some() {
                    code { "/{address}" }
                } else {
                    "this address"
                }
                ". The address may be mistyped. You could try one of these:"
            }
            ul {
                if let Some(today) = today {
                    li { Link { to: Route::Recipe { day: recipe_day_for_date(today) }, "Today's recipe" } }
                    li { Link { to: Route::Plan { week: iso_week(today) }, "This week's plan and shopping list" } }
                }
                li { Link { to: Route::Home {}, "Back to Home" } }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::components::test_page;

    #[test]
    fn a_missing_page_leads_to_dinner_and_dumps_no_route() {
        let page = test_page::render(|| {
            let today = NaiveDate::from_ymd_opt(2026, 11, 28).unwrap();
            rsx! { NotFoundOn { address: "recipes/<b>", today: Some(today) } }
        });
        assert!(page.contains("/recipes/&#60;b&#62;"), "{page}");
        assert!(!page.contains("Attempted"), "{page}");
        for href in ["/recipe/335", "/plan/48", "/"] {
            assert!(page.contains(&format!("href=\"{href}\"")), "{href}: {page}");
        }
    }
}
