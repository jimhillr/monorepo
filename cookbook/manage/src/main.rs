//! The cookbook's management app: where the two curators look after the
//! content on its way to the book (roadmap, "The management app"). It reads
//! the same content as the public site through `cookbook_core` and
//! `cookbook_data_md`, so the two can never disagree on what a recipe is.

// Natively only the tests use the sign-in half of these.
#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
mod access;
mod library;
mod views;

#[cfg(target_arch = "wasm32")]
mod session;

use dioxus::prelude::*;

use access::Access;
use library::Library;

const MANAGE_CSS: Asset = asset!("/assets/manage.css");

/// The cookbook's brand theme (Jim, 2026-11-28: "This is our brand").
const THEME: &str = "earthy";

/// The Auth0 tenant both cookbook apps sign in with.
pub const AUTH0_DOMAIN: &str = "https://account.jimhillr.com/";

/// The management app's own Auth0 application (a single-page app, so the ID
/// is public, not a secret): `auth0_client.cookbook_manage` in the `infra`
/// auth0 stack. Empty until Jim approves the apply that creates it
/// (`cookbook/issues/manage-auth0-spa-client.md`); until then the app says
/// sign-in isn't set up.
pub const CLIENT_ID: &str = "";

/// The Auth0 API the access token is for, exactly as the `infra` auth0
/// stack names it (`ManagementApi` in `infra/src/constructs.rs`, decision
/// 0018). It is an identifier, not an address anything calls: the app and
/// its Worker are served from workers.dev. Its server (`../manage_worker`)
/// checks this audience on every call.
pub const AUDIENCE: &str = "https://jimhillr-cookbook-manage.pages.dev/api";

/// Scripts and wasm from self, calls to self and Auth0, styles and fonts
/// from self, nothing inline. `public/_headers` sends the same policy plus
/// `frame-ancestors`, and a test keeps the two in step.
const CONTENT_SECURITY_POLICY: &str = "default-src 'none'; script-src 'self' 'wasm-unsafe-eval'; connect-src 'self' https://account.jimhillr.com; img-src 'self'; style-src 'self'; font-src 'self'; base-uri 'self'; form-action 'self'";

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    #[cfg(target_arch = "wasm32")]
    let (access, on_sign_in, on_sign_out) = {
        let session = use_resource(session::start);
        let access = session.read().as_ref().map(|s| s.access.clone());
        let on_sign_in = EventHandler::new(move |()| {
            if let Some(session) = &*session.read() {
                session.sign_in();
            }
        });
        let on_sign_out = EventHandler::new(move |()| {
            if let Some(session) = &*session.read() {
                session.sign_out();
            }
        });
        (access, on_sign_in, on_sign_out)
    };
    // Natively (cargo test, SSR) there is no browser to sign in with.
    #[cfg(not(target_arch = "wasm32"))]
    let (access, on_sign_in, on_sign_out) = (
        Some(Access::SignedOut),
        EventHandler::new(|()| {}),
        EventHandler::new(|()| {}),
    );

    // The library is built from the embedded content only for a curator.
    let library = match &access {
        Some(Access::Curator { .. }) => load_library(),
        _ => Library::default(),
    };

    rsx! {
        if cfg!(target_arch = "wasm32") {
            document::Meta { http_equiv: "Content-Security-Policy", content: CONTENT_SECURITY_POLICY }
        }
        design_system_dioxus::Stylesheets { default_theme: THEME }
        document::Link { rel: "stylesheet", href: MANAGE_CSS }
        match access {
            Some(access) => rsx! { views::Shell { access, library, on_sign_in, on_sign_out } },
            None => rsx! { p { class: "manage-loading", "Loading…" } },
        }
    }
}

/// Every recipe and plan in the content the app was built with.
fn load_library() -> Library {
    use cookbook_core::{PlanReader, RecipeReader};
    use cookbook_data_md::embedded::{EmbeddedPlanStore, EmbeddedRecipeStore};
    let recipes = EmbeddedRecipeStore::global().get_all().unwrap_or_default();
    let plans = EmbeddedPlanStore::global().get_all().unwrap_or_default();
    Library::new(&recipes, &plans)
}

#[cfg(test)]
mod tests {
    use super::*;

    const HEADERS: &str = include_str!("../public/_headers");

    fn header(name: &str) -> Option<&'static str> {
        let prefix = format!("{name}:");
        HEADERS
            .lines()
            .skip_while(|line| line.trim() != "/*")
            .skip(1)
            .take_while(|line| line.starts_with(char::is_whitespace))
            .find_map(|line| line.trim().strip_prefix(prefix.as_str()))
            .map(str::trim)
    }

    #[test]
    fn headers_csp_is_the_meta_csp_plus_frame_ancestors() {
        assert_eq!(
            header("Content-Security-Policy"),
            Some(format!("{CONTENT_SECURITY_POLICY}; frame-ancestors 'none'").as_str())
        );
    }

    #[test]
    fn csp_reaches_only_self_and_the_auth0_tenant() {
        assert!(CONTENT_SECURITY_POLICY.contains(AUTH0_DOMAIN.trim_end_matches('/')));
        assert!(!CONTENT_SECURITY_POLICY.contains("unsafe-inline"));
        assert!(!CONTENT_SECURITY_POLICY.contains("posthog"));
    }

    #[test]
    fn headers_keep_the_app_out_of_search_and_frames() {
        assert_eq!(header("X-Robots-Tag"), Some("noindex, nofollow"));
        assert_eq!(header("X-Frame-Options"), Some("DENY"));
        assert_eq!(header("Referrer-Policy"), Some("no-referrer"));
        assert_eq!(header("X-Content-Type-Options"), Some("nosniff"));
    }

    #[test]
    fn the_audience_is_the_management_api_infra_makes() {
        // infra/src/constructs.rs, ManagementApi::new("cookbook", ..).identifier
        assert_eq!(AUDIENCE, "https://jimhillr-cookbook-manage.pages.dev/api");
    }
}
