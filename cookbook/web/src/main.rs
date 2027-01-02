//! The cookbook web app: the routes, the stylesheets and the CSP.

mod auth;
mod components;
mod content;
mod curators;
#[cfg(not(target_arch = "wasm32"))]
mod files;
mod first_paint;
mod index;
mod phone;
mod replay;
mod schedule;
#[cfg(not(target_arch = "wasm32"))]
mod site;

use design_system_dioxus::ConsentProvider;
use dioxus::prelude::*;

use components::PageHead;
use replay::{PRIVACY_HREF, PRIVACY_MANIFEST, Replay};

#[cfg(target_arch = "wasm32")]
use auth::Auth;
#[cfg(target_arch = "wasm32")]
use auth_sdk::web::fetch_query_from_browser;

// The page's own styles. `dx bundle` also links them from `index.html`'s head
// (static head), as `design_system_dioxus`'s `static-head` feature does for
// its sheets, so the first paint is already styled and the page doesn't jump
// when the app starts. The app then links them again in cascade order.
const HEADER_CSS: Asset = asset!(
    "/assets/styling/header.css",
    AssetOptions::css().with_static_head(true)
);
const SIDEBAR_CSS: Asset = asset!(
    "/assets/styling/sidebar.css",
    AssetOptions::css().with_static_head(true)
);
const HOME_CSS: Asset = asset!(
    "/assets/styling/home.css",
    AssetOptions::css().with_static_head(true)
);
const RECIPE_CSS: Asset = asset!(
    "/assets/styling/recipe.css",
    AssetOptions::css().with_static_head(true)
);
const PLAN_CSS: Asset = asset!(
    "/assets/styling/plan.css",
    AssetOptions::css().with_static_head(true)
);
const BOOK_CSS: Asset = asset!(
    "/assets/styling/book.css",
    AssetOptions::css().with_static_head(true)
);
const PRIVACY_CSS: Asset = asset!(
    "/assets/styling/privacy.css",
    AssetOptions::css().with_static_head(true)
);

/// The design system theme the cookbook uses until the reader picks another.
const DEFAULT_THEME: &str = "earthy";

/// Content Security Policy for the application
/// - default-src 'none': Block all sources by default
/// - script-src 'self' 'wasm-unsafe-eval' POSTHOG_ASSETS: Allow scripts from same
///   origin, WASM, and PostHog's script host for session replay (src/replay.rs,
///   production only, for visitors who agree, never beside a sign-in token)
/// - connect-src 'self' AUTH0_DOMAIN CURATORS_SERVER POSTHOG_HOSTS: Allow API
///   calls to same origin, Auth0, the curators' server (`curators::SERVER`), and PostHog's ingest and config hosts
/// - frame-src AUTH0_DOMAIN: The hidden frame that asks the sign-in page whether
///   someone is already signed in (`auth_sdk::web::silent`), and no other frame
/// - img-src 'self': Allow images from same origin
/// - style-src 'self': Allow stylesheets from same origin only. No inline styles: the
///   design system links its CSS as files and the app sets no `style` attributes
/// - font-src 'self': Allow fonts from same origin (required for self-hosted web fonts)
/// - base-uri 'self': Restrict base tag to same origin
/// - form-action 'self': Restrict form submissions to same origin
///
/// Note: The Auth0 origin is hardcoded in the CSP string because it must be a
/// const. `test_csp_connect_src_matches_auth0_domain` checks it against
/// `Auth0Urls::origin` for `auth::AUTH0_DOMAIN`.
const CONTENT_SECURITY_POLICY: &str = "default-src 'none'; script-src 'self' 'wasm-unsafe-eval' https://us-assets.i.posthog.com; connect-src 'self' https://account.jimhillr.com https://cookbook-manage.jimhillr.com https://us.i.posthog.com https://us-assets.i.posthog.com; frame-src https://account.jimhillr.com; img-src 'self'; style-src 'self'; font-src 'self'; base-uri 'self'; form-action 'self'";

#[cfg(target_arch = "wasm32")]
fn main() {
    dioxus::launch(App);
}

/// Built for this machine, the same code writes the site's files
/// (`site.rs`).
#[cfg(not(target_arch = "wasm32"))]
fn main() -> std::process::ExitCode {
    site::main()
}

#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
#[component]
fn App() -> Element {
    // Read once, so session replay and the sign-in below go by the same answer.
    #[cfg(target_arch = "wasm32")]
    let remembered = use_hook(auth_sdk::web::silent::remembered);

    // Read now, before the router below rewrites `/?code=...` to `/`.
    #[cfg(target_arch = "wasm32")]
    use_context_provider(|| {
        Auth::start(&fetch_query_from_browser().unwrap_or_default(), remembered)
    });

    // Also read now, for the same reason.
    #[cfg(target_arch = "wasm32")]
    let page_load_allows_replay = use_hook(|| {
        let path = web_sys::window().and_then(|window| window.location().pathname().ok());
        let query = fetch_query_from_browser();
        path.zip(query)
            .is_some_and(|(path, query)| replay::page_load_allows_replay(&path, &query, remembered))
    });
    #[cfg(not(target_arch = "wasm32"))]
    let page_load_allows_replay = false;

    // The sidebar starts open, or closed on a phone. Decided before the first
    // render, so a phone never paints the open menu and then jumps.
    let sidebar_visible = use_signal(|| !phone::is_phone_width());
    use_context_provider(|| sidebar_visible);

    rsx! {
        // Cloudflare Pages also sends this CSP, plus frame-ancestors, as a real
        // header from public/_headers; tests keep the two in step.
        // CSP Analysis: Modern Dioxus (v0.7.x) compiles to WebAssembly and doesn't require
        // unsafe-eval or unsafe-inline for scripts. WASM modules and proper event binding
        // are used instead of eval() or inline script handlers. The 'wasm-unsafe-eval'
        // directive is needed for WebAssembly instantiation in some browsers.
        // Styles are same-origin files only, with no 'unsafe-inline'.
        // Auth0 domain whitelisted for OAuth authentication flows (authorize, token endpoints)
        if cfg!(target_arch = "wasm32") {
            document::Meta {
                http_equiv: "Content-Security-Policy",
                content: CONTENT_SECURITY_POLICY,
            }
        }
        // The design system's tokens, base sheet and theme script, before
        // the app's own sheets so they can use the tokens.
        design_system_dioxus::Stylesheets { default_theme: DEFAULT_THEME }
        document::Link { rel: "stylesheet", href: HEADER_CSS }
        document::Link { rel: "stylesheet", href: SIDEBAR_CSS }
        document::Link { rel: "stylesheet", href: HOME_CSS }
        document::Link { rel: "stylesheet", href: RECIPE_CSS }
        document::Link { rel: "stylesheet", href: PLAN_CSS }
        document::Link { rel: "stylesheet", href: BOOK_CSS }
        document::Link { rel: "stylesheet", href: PRIVACY_CSS }
        // Asks before session replay, from docs/privacy.toml (design_system
        // decision 0001, point 5). The site works the same either way.
        ConsentProvider { manifest: PRIVACY_MANIFEST, policy_href: PRIVACY_HREF,
            Replay { page_load_allows: page_load_allows_replay }
            Router::<Route> {}
        }
    }
}

// dioxus 0.7.10's Routable derive generates code that rustc 1.100 flags as
// unreachable. The allow has to cover the generated impls, so the enum sits
// in its own module.
mod route {
    #![allow(unreachable_code)]
    use crate::Canonical;
    use crate::components::{Book, BookStart, Header, Home, PageNotFound, Plan, Privacy, Recipe};
    use crate::curators::Curators;
    use dioxus::prelude::*;

    #[derive(Clone, Routable, Debug, PartialEq)]
    pub enum Route {
        // Every page names its address on the canonical host.
        #[layout(Canonical)]
        // The book viewer fills the window, outside the header layout.
        #[route("/book")]
        BookStart {},

        #[route("/book/:page")]
        Book { page: usize },

        #[layout(Header)]
        #[route("/")]
        Home {},

        #[route("/recipe/:day")]
        Recipe { day: u32 },

        #[route("/plan/:week")]
        Plan { week: u32 },

        // The Privacy link in every footer (replay::PRIVACY_HREF).
        #[route("/privacy")]
        Privacy {},

        // The curators' pages (decision 0044); not found while they are off.
        #[route("/curators")]
        Curators {},

        #[route("/:..route")]
        PageNotFound { route: Vec<String> },
    }
}
use route::Route;

/// The site's canonical origin, `DEPLOY_URL` in `cloudflare/mise.toml`.
/// `jimhillr-cookbook.pages.dev` serves the same pages, so each one names
/// its address here (SUB-006, WEB rules in standards/docs/web.md).
pub const CANONICAL_ORIGIN: &str = "https://cookbook.jimhillr.com";

/// The canonical URL of a page: the canonical origin and its path. `None`
/// for the not-found page, which has no address of its own, and the
/// curators' pages, which search engines are told to leave out.
fn canonical_url(route: &Route) -> Option<String> {
    match route {
        Route::PageNotFound { .. } | Route::Curators {} => None,
        // The viewer opens at page 1 either way.
        Route::Book { page: 1 } => canonical_url(&Route::BookStart {}),
        _ => Some(format!("{CANONICAL_ORIGIN}{route}")),
    }
}

/// The layout around every page: its title, description and address, and
/// taking away the copy that stood in for it.
#[component]
fn Canonical() -> Element {
    use_effect(first_paint::done);
    rsx! {
        PageHead {}
        Outlet::<Route> {}
    }
}

/// The route to send the user back to after a sign-in redirect, from the
/// same-origin path they clicked Login on. `None` for the home page, where
/// the redirect already lands.
#[cfg_attr(not(any(target_arch = "wasm32", test)), allow(dead_code))]
fn return_route(path: &str) -> Option<Route> {
    // No route takes a query or hash, so match on the path alone.
    let path = path.split(['?', '#']).next().unwrap_or("/");
    path.parse::<Route>()
        .ok()
        .filter(|route| *route != Route::Home {})
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_redirect_url_is_site_root() {
        // Auth0's Allowed Callback URLs (infra's WebApp::callback_urls) are
        // the origins with a trailing slash; the app must send exactly that.
        assert_eq!(
            auth_sdk::redirect::redirect_url_for_origin("https://cookbook.jimhillr.com"),
            "https://cookbook.jimhillr.com/"
        );
        assert_eq!(
            auth_sdk::redirect::redirect_url_for_origin("http://localhost:8080"),
            "http://localhost:8080/"
        );
    }

    #[test]
    fn test_canonical_url_is_the_page_on_the_deploy_url() {
        assert_eq!(
            super::canonical_url(&super::Route::Recipe { day: 200 }).as_deref(),
            Some("https://cookbook.jimhillr.com/recipe/200")
        );
        assert_eq!(
            super::canonical_url(&super::Route::Home {}).as_deref(),
            Some("https://cookbook.jimhillr.com/")
        );
        assert_eq!(super::canonical_url(&super::Route::Curators {}), None);
        let mise = include_str!("../../cloudflare/mise.toml");
        let deploy = format!("DEPLOY_URL = \"{}\"", super::CANONICAL_ORIGIN);
        assert!(mise.lines().any(|l| l.trim() == deploy), "{deploy}");
    }

    #[test]
    fn test_return_route_goes_back_to_the_page() {
        assert_eq!(
            super::return_route("/recipe/100"),
            Some(super::Route::Recipe { day: 100 })
        );
        assert_eq!(
            super::return_route("/plan/12?x=1#top"),
            Some(super::Route::Plan { week: 12 })
        );
    }

    #[test]
    fn test_return_route_stays_put_on_home() {
        // The redirect already lands on `/`, so there is nowhere to go.
        assert_eq!(super::return_route("/"), None);
        assert_eq!(super::return_route("/?code=abc"), None);
    }

    use super::*;

    /// The Pages `_headers` file, served as real HTTP headers by Cloudflare.
    const PAGES_HEADERS: &str = include_str!("../public/_headers");

    /// The value of `name` in the `/*` rule of `_headers`.
    fn pages_header(name: &str) -> Option<&'static str> {
        rule_header("/*", name)
    }

    /// The value of `name` in the rule for `path` of `_headers`.
    fn rule_header(path: &str, name: &str) -> Option<&'static str> {
        let prefix = format!("{name}:");
        PAGES_HEADERS
            .lines()
            .skip_while(|line| line.trim() != path)
            .skip(1)
            .take_while(|line| line.starts_with(char::is_whitespace))
            .find_map(|line| line.trim().strip_prefix(prefix.as_str()))
            .map(str::trim)
    }

    #[test]
    fn pages_headers_csp_is_the_meta_csp_plus_frame_ancestors() {
        assert_eq!(
            pages_header("Content-Security-Policy"),
            Some(format!("{CONTENT_SECURITY_POLICY}; frame-ancestors 'none'").as_str())
        );
    }

    #[test]
    fn csp_allows_no_inline_styles() {
        let style_src = CONTENT_SECURITY_POLICY
            .split(';')
            .map(str::trim)
            .find(|directive| directive.starts_with("style-src"));
        assert_eq!(style_src, Some("style-src 'self'"));
    }

    #[test]
    fn pages_headers_send_the_security_headers() {
        assert_eq!(pages_header("Referrer-Policy"), Some("no-referrer"));
        assert_eq!(pages_header("X-Content-Type-Options"), Some("nosniff"));
        assert_eq!(pages_header("X-Frame-Options"), Some("DENY"));
        assert_eq!(
            pages_header("Strict-Transport-Security"),
            Some("max-age=31536000; includeSubDomains")
        );
        assert_eq!(
            pages_header("Permissions-Policy"),
            Some("camera=(), microphone=(), geolocation=(), payment=(), usb=()")
        );
        assert_eq!(
            pages_header("Cross-Origin-Opener-Policy"),
            Some("same-origin")
        );
    }

    /// WEB-305: only a file whose name changes with its content may be kept.
    #[test]
    fn pages_headers_keep_hashed_files_a_year_and_check_the_rest() {
        assert_eq!(
            rule_header("/assets/*", "Cache-Control"),
            Some("public, max-age=31536000, immutable")
        );
        // The fonts folder's names never change, so it gives up the year.
        let fonts = "/assets/design-system-fonts/*";
        assert!(PAGES_HEADERS.contains(&format!("{fonts}\n  ! Cache-Control\n")));
        assert_eq!(
            rule_header(fonts, "Cache-Control"),
            Some("public, max-age=86400")
        );
        for path in [
            "/",
            "/recipe/*",
            "/plan/*",
            "/book*",
            "/privacy",
            "/theme.js",
            "/posthog.js",
        ] {
            assert_eq!(
                rule_header(path, "Cache-Control"),
                Some("public, max-age=0, must-revalidate"),
                "{path}"
            );
        }
        // Two rules with the header would join their values.
        assert_eq!(pages_header("Cache-Control"), None);
    }

    /// The PostHog loader, served from 'self' (decision 0001).
    const POSTHOG_JS: &str = include_str!("../public/posthog.js");

    #[test]
    fn csp_allows_only_the_posthog_hosts_the_loader_uses() {
        for host in [
            "https://us.i.posthog.com",
            "https://us-assets.i.posthog.com",
        ] {
            assert!(POSTHOG_JS.contains(host), "posthog.js uses {host}");
            assert!(
                CONTENT_SECURITY_POLICY.contains(host),
                "the CSP allows {host}"
            );
        }
        assert!(!CONTENT_SECURITY_POLICY.contains("*.posthog.com"));
    }

    /// Cloudflare injects its Web Analytics beacon into every page when the
    /// zone's setting is on, and the page can't skip it on a sign-in
    /// callback, so the CSP refuses it everywhere (COOK-T6).
    #[test]
    fn csp_refuses_the_cloudflare_web_analytics_beacon() {
        assert!(!CONTENT_SECURITY_POLICY.contains("cloudflareinsights.com"));
    }

    #[test]
    fn posthog_loads_only_on_production_for_real_visitors_with_inputs_masked() {
        assert!(POSTHOG_JS.contains(r#"PRODUCTION_HOST = "cookbook.jimhillr.com""#));
        assert!(POSTHOG_JS.contains("window.location.hostname !== PRODUCTION_HOST"));
        assert!(POSTHOG_JS.contains("jimhillr-evals"));
        assert!(POSTHOG_JS.contains("doNotTrack"));
        assert!(POSTHOG_JS.contains("maskAllInputs: true"));
        assert!(POSTHOG_JS.contains("recordBody: false"));
        assert!(POSTHOG_JS.contains(r#"var PROJECT = "phc_"#));
        assert!(!POSTHOG_JS.contains("\"phx_"), "never a personal API key");
    }

    /// Only [`Replay`] adds the loader, once the visitor agrees; nothing in
    /// the page's own HTML does (design_system decision 0001, point 5).
    #[test]
    fn index_html_loads_no_posthog() {
        assert!(!include_str!("../index.html").contains("posthog"));
    }

    /// `tests/session-replay.spec.ts` runs these in a browser.
    #[test]
    fn posthog_loads_only_after_the_loaders_own_guards() {
        let loads = POSTHOG_JS
            .find("document.createElement(\"script\")")
            .expect("the loader adds PostHog's script");
        for guard in [
            "if (!agreed()) return;",
            r#"query.has("code") || query.has("state") || query.has("error")) return;"#,
            r"/^\/curators(\/|$)/.test(window.location.pathname)) return;",
        ] {
            let at = POSTHOG_JS.find(guard).unwrap_or_else(|| panic!("{guard}"));
            assert!(at < loads, "checked before the script loads: {guard}");
        }
    }

    #[test]
    fn the_privacy_link_opens_the_privacy_page() {
        assert_eq!(PRIVACY_HREF.parse::<Route>().ok(), Some(Route::Privacy {}));
    }

    #[test]
    fn pages_header_ignores_headers_outside_the_catch_all_rule() {
        assert_eq!(pages_header("Not-A-Header"), None);
    }

    #[test]
    fn test_route_home_path() {
        // Test that Home route is at root path
        assert_eq!(Route::Home {}.to_string(), "/");
    }

    #[test]
    fn test_route_recipe_path() {
        // Test that Recipe route generates correct path
        assert_eq!(Route::Recipe { day: 1 }.to_string(), "/recipe/1");
        assert_eq!(Route::Recipe { day: 100 }.to_string(), "/recipe/100");
        assert_eq!(Route::Recipe { day: 365 }.to_string(), "/recipe/365");
    }

    #[test]
    fn test_route_plan_path() {
        // Test that Plan route generates correct path
        assert_eq!(Route::Plan { week: 1 }.to_string(), "/plan/1");
        assert_eq!(Route::Plan { week: 26 }.to_string(), "/plan/26");
        assert_eq!(Route::Plan { week: 52 }.to_string(), "/plan/52");
        assert_eq!(Route::Plan { week: 53 }.to_string(), "/plan/53");
    }

    #[test]
    fn test_auth0_issuer_has_trailing_slash() {
        // Auth0's OIDC discovery returns its issuer with a trailing slash and
        // auth_sdk compares it exactly; its Auth0 helper adds it.
        let urls = auth_sdk::auth0::Auth0Urls::from_domain(auth::AUTH0_DOMAIN).ok();
        assert_eq!(
            urls.as_ref().map(|u| u.issuer.as_str()),
            Some("https://account.jimhillr.com/")
        );
        assert_eq!(
            urls.as_ref().map(|u| u.token.as_str()),
            Some("https://account.jimhillr.com/oauth/token")
        );
    }

    #[test]
    fn csp_connect_src_allows_the_curators_server() {
        let connect_src = CONTENT_SECURITY_POLICY
            .split(';')
            .map(str::trim)
            .find_map(|directive| directive.strip_prefix("connect-src "))
            .unwrap_or_default();
        assert!(
            connect_src
                .split_whitespace()
                .any(|source| source == curators::SERVER),
            "{connect_src}"
        );
    }

    #[test]
    fn test_csp_connect_src_matches_auth0_domain() {
        let origin = auth_sdk::auth0::Auth0Urls::from_domain(auth::AUTH0_DOMAIN)
            .map(|urls| urls.origin().to_string())
            .unwrap_or_default();
        let connect_src = CONTENT_SECURITY_POLICY
            .split(';')
            .map(str::trim)
            .find_map(|directive| directive.strip_prefix("connect-src "))
            .unwrap_or_default();
        assert!(
            connect_src
                .split_whitespace()
                .any(|source| source == origin),
            "CSP connect-src must allow {origin}: {connect_src}"
        );
    }
}
