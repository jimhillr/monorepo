//! Blue Eel's management app: where the domain experts review Blue Eel's
//! letters at each lettering version (the management app plan,
//! `../docs/plans/2026-12-blue-eel-management-app.md`). It draws the
//! letters through `sparkhill_tracing`, the same crate Blue Eel draws them
//! with, so an expert sees exactly what a learner sees.
//!
//! Adults sign in with a jimhillr account; the app's server decides who
//! may use it from Blue Eel's access schema (sparkhill decision 0002).

// Natively only the tests use the sign-in half of these.
#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
mod access;
mod agreement;
mod feedback;
mod glyph;
mod guardians;
mod learners;
mod letters;
mod setup;
mod sheets;
mod tracings;
mod views;

#[cfg(target_arch = "wasm32")]
mod session;

use dioxus::prelude::*;

#[cfg(not(target_arch = "wasm32"))]
use access::Access;

const MANAGE_CSS: Asset = asset!("/assets/manage.css");

/// Blue Eel's theme in the design system (`../blue_eel/design/theme.toml`).
const THEME: &str = "blueeel";

/// What the theme picker calls it.
const THEME_LABEL: &str = "Blue Eel";

/// Blue Eel's theme stylesheet, `design/theme.css`, a copy of
/// `../blue_eel/design/theme.css` (Dioxus's `asset!` only reads files in
/// this crate; a test keeps the two the same), linked as a file so the
/// Content Security Policy needs no inline styles.
const THEME_CSS: Asset = asset!("/design/theme.css");

/// The Auth0 tenant every jimhillr app signs in with.
pub const AUTH0_DOMAIN: &str = "https://dev-jdadpn4pckxevrv5.us.auth0.com/";

/// The app's own Auth0 application, `blue-eel-manage`, a single-page app,
/// so the ID is public, not a secret. The `infra` auth0 stack made it on
/// 2026-12-12 (Infra Apply run 48940037643); its callbacks are this app's
/// workers.dev address.
pub const CLIENT_ID: &str = "T1wyOQxKuY53MABu5ajGwR4OsYbtA4fi";

/// The Auth0 API the access token is for, exactly as the `infra` auth0
/// stack names it (`ManagementApi` in `infra/src/constructs.rs`). It is an
/// identifier, not an address anything calls; the server
/// (`../blue_eel_manage_worker`) checks it on every call.
pub const AUDIENCE: &str = "https://jimhillr-blue-eel-manage.pages.dev/api";

/// Scripts and wasm from self, calls to self and Auth0, styles and fonts
/// from self, nothing inline. `public/_headers` sends the same policy plus
/// `frame-ancestors`, and a test keeps the two in step.
const CONTENT_SECURITY_POLICY: &str = "default-src 'none'; script-src 'self' 'wasm-unsafe-eval'; connect-src 'self' https://dev-jdadpn4pckxevrv5.us.auth0.com; img-src 'self'; style-src 'self'; font-src 'self'; base-uri 'self'; form-action 'self'";

fn main() {
    dioxus::launch(App);
}

/// The full address of `path` on the app's own origin, where its Worker
/// answers (`connect-src 'self'`).
#[cfg(target_arch = "wasm32")]
#[must_use]
pub fn api_url(path: &str) -> String {
    let origin = auth_sdk::web::fetch_origin_from_browser().unwrap_or_default();
    format!("{origin}{path}")
}

/// Natively (tests, SSR) there is no origin: the path itself.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub fn api_url(path: &str) -> String {
    path.to_owned()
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

    rsx! {
        if cfg!(target_arch = "wasm32") {
            document::Meta { http_equiv: "Content-Security-Policy", content: CONTENT_SECURITY_POLICY }
        }
        design_system_dioxus::Stylesheets {
            default_theme: THEME,
            app_stylesheet: THEME_CSS.to_string(),
            custom: Some((THEME.to_string(), THEME_LABEL.to_string())),
        }
        document::Link { rel: "stylesheet", href: MANAGE_CSS }
        match access {
            Some(access) => rsx! { views::Shell { access, on_sign_in, on_sign_out } },
            None => rsx! { p { class: "manage-loading", "Loading…" } },
        }
    }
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
        // infra/src/constructs.rs, ManagementApi::new("blue-eel", ..).identifier
        assert_eq!(AUDIENCE, "https://jimhillr-blue-eel-manage.pages.dev/api");
    }

    #[test]
    fn the_theme_is_blue_eels_own() {
        assert_eq!(
            include_str!("../design/theme.css"),
            include_str!("../../blue_eel/design/theme.css"),
            "copy ../blue_eel/design/theme.css to design/theme.css"
        );
        assert!(include_str!("../design/theme.css").contains("[data-theme=\"blueeel\"]"));
    }
}
