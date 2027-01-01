//! Bear Down's admin page, `/admin`: what is wrong with the live service
//! right now, who has access, the flags and how many people came (standards
//! decision 0044: one app, every role's pages in it).
//!
//! It is a bundle of its own, not a place in `../web`, so the fans' pages
//! carry no sign-in code and never call Auth0. Fans need no account.
//!
//! The person signs in with the Bear Down application in Auth0, asking for
//! the live Worker's admin API, and the Worker (`../live/src/staff.rs`) says
//! what they may do. This page only shows what it said; the Worker is what
//! keeps everyone else out. The token stays in memory, so a reload signs
//! them out here.

// A native build signs nobody in, so only the browser and the tests use all of it.
#[cfg_attr(not(any(target_arch = "wasm32", test)), allow(dead_code))]
mod account;
mod problems;
mod session;
mod traffic;
mod views;

use design_system_dioxus::Stylesheets;
use dioxus::prelude::*;

use views::Page;

/// Bear Down's own theme, the fans' pages' file.
const THEME_CSS: Asset = asset!("/design/theme.css");
const ADMIN_CSS: Asset = asset!("/src/admin.css");

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    let session = session::use_session();
    let token = session.standing.admin_token();
    // Asked once an admin is signed in: nobody else gets an answer.
    let live = use_resource(use_reactive!(|token| async move {
        match token {
            Some(token) => Some(problems::read(&token).await),
            None => None,
        }
    }));
    rsx! {
        Stylesheets {
            default_theme: "bears",
            app_stylesheet: THEME_CSS.to_string(),
            custom: Some(("bears".to_string(), "Chicago Bears".to_string())),
            offer_standard: false,
        }
        document::Link { rel: "stylesheet", href: ADMIN_CSS }
        Page {
            standing: session.standing,
            live: live.read().clone().flatten(),
            on_sign_in: session.on_sign_in,
            on_sign_out: session.on_sign_out,
        }
    }
}

#[cfg(test)]
mod tests {
    /// `asset!` only takes a file inside this crate.
    #[test]
    fn the_theme_is_the_fans_pages_theme() {
        let (ours, theirs) = (
            include_str!("../design/theme.css"),
            include_str!("../../web/design/theme.css"),
        );
        assert!(ours == theirs, "run: cp web/design/theme.css admin/design/");
    }
}
