//! What is around every page, and the page for people who aren't signed in.

use auth_sdk_access_ui::ui::AccountGate;
use design_system_dioxus::{AccountButton, FooterLink, SIGN_IN_LABEL, SiteFooter};
use dioxus::prelude::*;

use crate::Route;
use crate::pages::{Agreed, Deleted};
use crate::parts::Waiting;
use crate::session::{CameFrom, Session, use_sign};
use crate::sharing::{self, use_ours};
use crate::words;

/// The product's name (`build.rs`).
pub const APP: &str = env!("CUED_NAME");

const PAGES: [(Route, &str); 5] = [
    (Route::Watchlist {}, "Watchlist"),
    (Route::UpNext {}, "Up next"),
    (Route::Watched {}, "Watched"),
    (Route::Partner {}, "Partner"),
    (Route::Account {}, "Account"),
];

#[component]
pub fn Frame() -> Element {
    let sign = use_sign();
    let came_from = use_context::<CameFrom>().0;
    // Auth0 sends people back to `/`; put them where they pressed Sign in.
    use_effect(move || {
        if let Some(route) = came_from() {
            navigator().replace(route);
        }
    });
    // Asked again on every page, so a suggestion shows up as they go about.
    let route = use_route::<Route>();
    let mut here = use_signal(|| route.clone());
    if *here.peek() != route {
        here.set(route);
    }
    sharing::provide(move || drop(here.read()));
    let ours = use_ours();
    let waiting = ours.waiting();
    let signed_in = matches!(&*sign.session.read(), Session::In { .. });
    rsx! {
        a { class: "cued-skip", href: "#cued-main", "Skip to the page" }
        header { class: "cued-header",
            Link { class: "cued-name", to: Route::Watchlist {}, {APP} }
            if signed_in {
                nav { class: "cued-nav", aria_label: "Pages",
                    for (route, name) in PAGES {
                        Link { key: "{name}", active_class: "cued-here", to: route.clone(),
                            // Pressing the page they are on asks again too.
                            onclick: move |_| ours.refresh.call(()),
                            "{name}"
                            if route == (Route::Partner {}) && waiting > 0 {
                                span { class: "cued-count", aria_hidden: "true", "{waiting}" }
                                span { class: "cued-aside", {words::waiting(waiting)} }
                            }
                        }
                    }
                }
            }
            AccountButton {
                state: sign.session.read().account(),
                on_sign_in: sign.sign_in,
                on_sign_out: sign.sign_out,
            }
        }
        main { id: "cued-main", class: "cued-main-page", tabindex: "-1", Outlet::<Route> {} }
        SiteFooter {
            app: APP,
            links: vec![
                FooterLink::help("/help"),
                FooterLink::about(),
                FooterLink::privacy("/privacy"),
            ],
        }
    }
}

/// The pages about one person: signed out, they all say what Cued is, and
/// a deleted account sees only how to keep it.
#[component]
pub fn Personal() -> Element {
    let sign = use_sign();
    let session = sign.session;
    let deleted = use_context_provider(|| Deleted(Signal::new(0))).0;
    let invited = matches!(use_route::<Route>(), Route::Invite { .. });
    match &*session.read() {
        Session::Loading => rsx! { Waiting {} },
        Session::SignedOut => rsx! { Welcome { invited } },
        Session::Failed(words) => rsx! {
            p { class: "cued-trouble", role: "alert", "{words}" }
            Welcome { invited }
        },
        Session::In { .. } => rsx! {
            if let Some(sign_in) = session.read().sign_in() {
                AccountGate { key: "{deleted}", sign_in, on_sign_in_again: sign.sign_in_again,
                    Agreed { Outlet::<Route> {} }
                }
            }
        },
    }
}

/// The first screen, for someone who isn't signed in.
#[component]
pub fn Welcome(#[props(default)] invited: bool) -> Element {
    let sign = use_sign();
    rsx! {
        section { class: "cued-welcome",
            h1 { "Know what to watch next" }
            p { class: "cued-lead",
                "Cued keeps your watchlist, remembers which episodes and movies you watched, and shows you what is left of everything you started."
            }
            if invited {
                p {
                    strong { "Someone invited you to share watchlists. " }
                    "Sign in to see what that shares, and then accept it or not."
                }
            }
            button { class: "cued-button cued-main", onclick: move |_| sign.sign_in.call(()), {SIGN_IN_LABEL} }
            ul { class: "cued-points",
                li { "Search for any movie or show and add it to your list." }
                li { "Tick off an episode, a season or a whole show." }
                li { "Up next is only the rest of what you started: the seasons left, or the last film of a trilogy. Never an ad, never a guess." }
            }
            p { class: "cued-quiet",
                "Cued is free and open to anyone with a jimhillr account. What you watch is yours: "
                a { href: "/privacy", "how Cued keeps it private" }
                "."
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{html, text};

    #[test]
    fn cued_015_signed_out_the_first_screen_says_what_cued_is_and_offers_sign_in() {
        let mut dom = VirtualDom::new(crate::App);
        dom.rebuild_in_place();
        let page = dioxus_ssr::render(&dom);
        let words = text(&page);
        assert!(words.contains("Cued keeps your watchlist"), "{words}");
        assert!(words.contains("Sign in with jimhillr"), "{words}");
        assert!(words.contains("anyone with a jimhillr account"), "{words}");
        // No page of a person's own, and no link to one.
        assert!(!page.contains(r#"href="/watched""#), "{page}");
    }

    #[test]
    fn the_footer_links_to_the_privacy_page() {
        let page = html(|| rsx! { Welcome {} });
        assert!(page.contains(r#"href="/privacy""#), "{page}");
    }
}
