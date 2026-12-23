//! The curators' pages inside Cookbook, at `/curators` (standards decision
//! 0044: one app, every role's pages in it, gated by the Worker's
//! authorization). The person signs in with Cookbook's own Auth0
//! application, asking for the `cookbook-manage` API, and the curators'
//! server (`../manage_worker`) says whether they are a curator. This page
//! only shows what the server said; it is not what keeps anyone out.

use cookbook_manage::access::Access;
use cookbook_manage::views::LibraryView;
use cookbook_manage::{MANAGE_CSS, load_library};
use design_system_dioxus::SIGN_IN_LABEL;
use dioxus::prelude::*;

use crate::components::PageNotFound;

/// Whether `/curators` is a page. On in debug builds only, so the browser
/// tests use it while the live site answers "Page not found". What has to be
/// true before it is on everywhere is in
/// `cookbook/issues/one-app-3-turn-curator-pages-on.md`.
pub const ON: bool = cfg!(debug_assertions);

/// The curators' server, in the CSP's `connect-src`. It allows calls from
/// Cookbook's origin (`COOKBOOK_ORIGINS` in its `wrangler.toml`).
#[cfg(any(target_arch = "wasm32", test))]
pub const SERVER: &str = "https://cookbook-manage.jimhillr.com";

/// `/curators`, or the not-found page while it is off.
#[component]
pub fn Curators() -> Element {
    if ON {
        rsx! { CuratorsPage {} }
    } else {
        rsx! { PageNotFound { route: vec!["curators".to_string()] } }
    }
}

#[cfg(target_arch = "wasm32")]
#[component]
fn CuratorsPage() -> Element {
    use auth_sdk::provider::{AuthError, AuthProvider};
    use auth_sdk::web::WebAuthProvider;

    let auth = use_context::<Resource<Result<WebAuthProvider, AuthError>>>();
    // `None` until sign-in has loaded. The token stays in the provider, in
    // memory: a reload signs the curator in again (decision 0044 item 3).
    let access = use_resource(move || async move {
        let signed_in = match &*auth.read() {
            None => return None,
            Some(Err(error)) => return Some(Access::Unavailable(error.user_message().into())),
            Some(Ok(provider)) => provider.access_token().zip(provider.user()),
        };
        let Some((token, user)) = signed_in else {
            return Some(Access::SignedOut);
        };
        let name = user.name.unwrap_or_default();
        Some(cookbook_manage::ask_server(SERVER, token.secret(), &user.sub, &name).await)
    });
    let on_sign_in = move |()| {
        // The provider redirects; an error leaves the page as it is.
        if let Some(Ok(provider)) = &*auth.read() {
            let _ = provider.login_to_api(cookbook_manage::AUDIENCE);
        }
    };
    let access = access.read().clone().flatten();
    rsx! { CuratorsView { access, on_sign_in } }
}

/// Native builds (tests) have no sign-in: everyone is signed out.
#[cfg(not(target_arch = "wasm32"))]
#[component]
fn CuratorsPage() -> Element {
    rsx! { CuratorsView { access: Access::SignedOut, on_sign_in: |()| {} } }
}

/// The page for where this person stands; `None` while that is loading.
/// `ph-no-capture` keeps it out of session replay (COOK-T4).
#[component]
fn CuratorsView(access: Option<Access>, on_sign_in: EventHandler<()>) -> Element {
    rsx! {
        document::Link { rel: "stylesheet", href: MANAGE_CSS }
        document::Meta { name: "robots", content: "noindex" }
        div { class: "manage-main ph-no-capture",
            match access {
                None => rsx! {
                    p { class: "manage-loading", role: "status", "Loading…" }
                },
                Some(Access::Curator { .. }) => rsx! { LibraryView { library: load_library() } },
                Some(Access::NotCurator { sub }) => rsx! {
                    Card { title: "Only the curators can open this page",
                        p { "This account isn't one of the cookbook's curators. Every recipe and plan is free to use without signing in." }
                        p {
                            "If you are a curator setting up, send Jim this account ID: "
                            code { class: "manage-account-id", "{sub}" }
                        }
                    }
                },
                Some(Access::Unavailable(words)) => rsx! {
                    Card { title: "Something went wrong", p { "{words}" } }
                },
                Some(Access::SignedOut | Access::NotConfigured) => rsx! {
                    Card { title: "For the curators",
                        p { "This is where the cookbook's curators see how far each recipe has come on the way to the book. You don't need it to cook from the cookbook." }
                        button {
                            class: "manage-button",
                            onclick: move |_| on_sign_in.call(()),
                            "{SIGN_IN_LABEL}"
                        }
                    }
                },
            }
        }
    }
}

#[component]
fn Card(title: String, children: Element) -> Element {
    rsx! {
        section { class: "manage-card",
            h1 { "{title}" }
            {children}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn render(access: Option<Access>) -> String {
        #[component]
        fn Harness(access: Option<Access>) -> Element {
            rsx! { CuratorsView { access, on_sign_in: |()| {} } }
        }
        let mut dom = VirtualDom::new_with_props(Harness, HarnessProps { access });
        dom.rebuild_in_place();
        dioxus_ssr::render(&dom).replace("&#39;", "'")
    }

    #[test]
    fn only_a_curator_sees_the_curators_library() {
        let curator = render(Some(Access::Curator { name: "Jim".into() }));
        assert!(curator.contains("Toward the book"));
        for access in [
            None,
            Some(Access::SignedOut),
            Some(Access::NotConfigured),
            Some(Access::NotCurator {
                sub: "auth0|x".into(),
            }),
            Some(Access::Unavailable("down".into())),
        ] {
            let html = render(access.clone());
            assert!(!html.contains("Toward the book"), "{access:?}");
        }
    }

    #[test]
    fn each_state_says_what_it_is_and_stays_out_of_session_replay() {
        let stranger = render(Some(Access::NotCurator {
            sub: "auth0|x".into(),
        }));
        assert!(stranger.contains("Only the curators can open this page"));
        assert!(
            stranger.contains("auth0|x"),
            "a new curator can send Jim it"
        );
        assert!(render(Some(Access::Unavailable("down".into()))).contains("down"));
        let signed_out = render(Some(Access::SignedOut));
        assert!(signed_out.contains(SIGN_IN_LABEL));
        for html in [stranger, signed_out, render(None)] {
            assert!(html.contains("ph-no-capture"));
        }
    }

    #[test]
    fn the_server_is_the_one_cookbooks_origin_may_call() {
        let wrangler = include_str!("../../manage_worker/wrangler.toml");
        let origins = format!("COOKBOOK_ORIGINS = \"{}\"", crate::CANONICAL_ORIGIN);
        assert!(wrangler.lines().any(|line| line == origins), "{origins}");
    }
}
