//! The app's pages. They only render what they are given, so the SSR tests
//! below check them natively.

use cookbook_core::RecipeStatus;
use dioxus::prelude::*;

use crate::access::Access;
use crate::library::{BOOK_RECIPES, Library, status_label};

/// The public cookbook, linked from the pages for people who aren't curators.
pub const PUBLIC_SITE: &str = "https://jimhillr-cookbook.pages.dev";

/// The whole page for where the app stands with this person.
#[component]
pub fn Shell(
    access: Access,
    library: Library,
    on_sign_in: EventHandler<()>,
    on_sign_out: EventHandler<()>,
) -> Element {
    // Anyone signed in can sign out: a curator on a shared computer, or
    // someone on the wrong account who wants to switch.
    let signed_in = matches!(access, Access::Curator { .. } | Access::NotCurator { .. });
    rsx! {
        header { class: "manage-header",
            p { class: "manage-title", "The Engineer's 365 Cookbook" }
            p { class: "manage-subtitle", "Management app" }
            if let Access::Curator { name } = &access {
                p { class: "manage-user", "Signed in as {name}" }
            }
            if signed_in {
                button {
                    class: "manage-button manage-sign-out",
                    onclick: move |_| on_sign_out.call(()),
                    "Sign out"
                }
            }
        }
        main { class: "manage-main",
            match access {
                Access::Curator { .. } => rsx! { LibraryView { library } },
                Access::SignedOut => rsx! { SignIn { on_sign_in } },
                Access::NotCurator { sub } => rsx! { NoAccess { sub } },
                Access::NotConfigured => rsx! { NotConfigured {} },
                Access::Unavailable(words) => rsx! { Notice { title: "Something went wrong", words } },
            }
        }
    }
}

#[component]
fn SignIn(on_sign_in: EventHandler<()>) -> Element {
    rsx! {
        section { class: "manage-card",
            h1 { "Sign in" }
            p { "This is where the cookbook's curators log what they cooked, fix recipes and arrange the weeks on the way to the book." }
            button { class: "manage-button", onclick: move |_| on_sign_in.call(()), "Sign in with jimhillr" }
        }
    }
}

#[component]
fn NoAccess(sub: String) -> Element {
    rsx! {
        section { class: "manage-card",
            h1 { "You can't use this app" }
            p { "The management app is only for the cookbook's two curators, and this account isn't one of them." }
            p {
                "If you are a curator setting up, send Jim this account ID: "
                code { class: "manage-account-id", "{sub}" }
            }
            p {
                "Every recipe is free to cook from on "
                a { href: PUBLIC_SITE, "the cookbook" }
                "."
            }
        }
    }
}

#[component]
fn NotConfigured() -> Element {
    rsx! {
        Notice {
            title: "Sign-in isn't set up yet",
            words: "Sign-in for the management app is still being set up. Try again later, or tell Jim.",
        }
    }
}

#[component]
fn Notice(title: String, words: String) -> Element {
    rsx! {
        section { class: "manage-card",
            h1 { "{title}" }
            p { "{words}" }
        }
    }
}

/// Which list the library shows.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Tab {
    Recipes,
    Weeks,
}

#[component]
pub fn LibraryView(library: Library) -> Element {
    let mut tab = use_signal(|| Tab::Recipes);
    let mut filter = use_signal(|| None::<RecipeStatus>);
    let progress = library.progress();
    let book_ready = progress.count(RecipeStatus::BookReady);
    let percent = progress.percent_book_ready();
    let complete_weeks = library.complete_weeks();
    let weeks = library.weeks.len();

    rsx! {
        section { class: "manage-progress", aria_label: "Progress toward the book",
            h1 { "Toward the book" }
            p { class: "manage-progress-summary",
                "{book_ready} of {BOOK_RECIPES} recipes are book-ready ({percent}%), and {complete_weeks} of {weeks} weeks are complete."
            }
            ul { class: "manage-tiles",
                for status in RecipeStatus::ALL {
                    li { class: "manage-tile status-{status}",
                        span { class: "manage-tile-count", "{progress.count(status)}" }
                        span { class: "manage-tile-label", "{status_label(status)}" }
                    }
                }
            }
        }
        nav { class: "manage-tabs", aria_label: "Library",
            button {
                class: "manage-tab",
                aria_pressed: "{tab() == Tab::Recipes}",
                onclick: move |_| tab.set(Tab::Recipes),
                "Recipes"
            }
            button {
                class: "manage-tab",
                aria_pressed: "{tab() == Tab::Weeks}",
                onclick: move |_| tab.set(Tab::Weeks),
                "Weeks"
            }
        }
        if tab() == Tab::Recipes {
            div { class: "manage-filters", role: "group", aria_label: "Show recipes by status",
                button {
                    class: "manage-filter",
                    aria_pressed: "{filter().is_none()}",
                    onclick: move |_| filter.set(None),
                    "All ({progress.total()})"
                }
                for status in RecipeStatus::ALL {
                    button {
                        class: "manage-filter",
                        aria_pressed: "{filter() == Some(status)}",
                        onclick: move |_| filter.set(Some(status)),
                        "{status_label(status)} ({progress.count(status)})"
                    }
                }
            }
            table { class: "manage-table",
                caption { "Recipes" }
                thead {
                    tr {
                        th { scope: "col", "Day" }
                        th { scope: "col", "Recipe" }
                        th { scope: "col", "Status" }
                        th { scope: "col", "Source" }
                    }
                }
                tbody {
                    for row in library.recipes_with(filter()) {
                        tr { key: "{row.uuid}",
                            td { {row.day.map(|d| d.to_string()).unwrap_or_default()} }
                            td { "{row.title}" }
                            td { span { class: "manage-status status-{row.status}", "{status_label(row.status)}" } }
                            td { {row.source.clone().unwrap_or_default()} }
                        }
                    }
                }
            }
        } else {
            table { class: "manage-table",
                caption { "Weeks" }
                thead {
                    tr {
                        th { scope: "col", "Week" }
                        th { scope: "col", "Book-ready" }
                        th { scope: "col", "State" }
                    }
                }
                tbody {
                    for week in library.weeks.iter() {
                        tr { key: "{week.week}",
                            td { "Week {week.week}" }
                            td { "{week.book_ready()} of 7" }
                            td {
                                if week.is_complete() {
                                    "Complete"
                                } else if week.missing() > 0 {
                                    "{week.missing()} missing"
                                } else {
                                    "In progress"
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cookbook_core::{Plan, Recipe};

    #[component]
    fn Harness(access: Access, library: Library) -> Element {
        rsx! { Shell { access, library, on_sign_in: |()| {}, on_sign_out: |()| {} } }
    }

    fn render(access: Access, library: Library) -> String {
        let mut dom = VirtualDom::new_with_props(Harness, HarnessProps { access, library });
        dom.rebuild_in_place();
        dioxus_ssr::render(&dom).replace("&#39;", "'")
    }

    fn small_library() -> Library {
        let mut bread = Recipe::new("day-1".into(), "Sourdough Loaf".into());
        bread.tags = vec!["day-1".into()];
        bread.status = RecipeStatus::BookReady;
        bread.source = Some("Grandma Hill".into());
        let mut soup = Recipe::new("day-2".into(), "Lentil Soup".into());
        soup.tags = vec!["day-2".into()];
        let uuids = vec![bread.uuid; 7];
        let plan = Plan::new(1, uuids).unwrap_or_else(|e| panic!("{e}"));
        Library::new(&[bread, soup], &[plan])
    }

    #[test]
    fn a_curator_sees_the_library_and_the_counts() {
        let html = render(Access::Curator { name: "Jim".into() }, small_library());
        assert!(html.contains("Signed in as Jim"));
        assert!(
            html.contains("1 of 365 recipes are book-ready (0%), and 1 of 1 weeks are complete.")
        );
        assert!(html.contains("Sourdough Loaf"));
        assert!(html.contains("Grandma Hill"));
        assert!(html.contains("Lentil Soup"));
        assert!(html.contains("All (2)"));
    }

    #[test]
    fn nobody_else_sees_any_content() {
        for access in [
            Access::SignedOut,
            Access::NotCurator {
                sub: "auth0|x".into(),
            },
            Access::NotConfigured,
            Access::Unavailable("down".into()),
        ] {
            let html = render(access.clone(), small_library());
            assert!(!html.contains("Sourdough Loaf"), "{access:?}");
            assert!(!html.contains("Toward the book"), "{access:?}");
        }
    }

    #[test]
    fn each_state_says_what_it_is() {
        assert!(render(Access::SignedOut, Library::default()).contains("Sign in with jimhillr"));
        let stranger = render(
            Access::NotCurator {
                sub: "auth0|x".into(),
            },
            Library::default(),
        );
        assert!(stranger.contains("You can't use this app"));
        assert!(
            stranger.contains("auth0|x"),
            "a new curator can send Jim their ID"
        );
        let not_configured = render(Access::NotConfigured, Library::default());
        assert!(not_configured.contains("Sign-in isn't set up yet"));
        assert!(
            !not_configured.contains("infra"),
            "curators get plain words, not the technical reason"
        );
    }

    #[test]
    fn anyone_signed_in_can_sign_out() {
        let curator = render(Access::Curator { name: "Jim".into() }, small_library());
        assert!(curator.contains(">Sign out</button>"));
        let stranger = render(
            Access::NotCurator {
                sub: "auth0|x".into(),
            },
            Library::default(),
        );
        assert!(stranger.contains(">Sign out</button>"));
        for access in [
            Access::SignedOut,
            Access::NotConfigured,
            Access::Unavailable("down".into()),
        ] {
            let html = render(access.clone(), Library::default());
            assert!(!html.contains("Sign out"), "{access:?}");
        }
    }
}
