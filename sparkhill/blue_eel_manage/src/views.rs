//! The app's frame: the header, sign-in and sign-out, the states someone
//! who can't use the app sees, and the pages an expert moves between. The
//! pages only render what they are given, so the SSR tests below check
//! them natively.

use dioxus::prelude::*;
use sparkhill_tracing::letters::{LetterSet, Letters};

use crate::access::Access;
use crate::letters::LettersPage;
use crate::setup::SetupPage;
use crate::sheets::SheetsPage;

/// The pages an expert can open.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Page {
    Letters,
    Sheets,
    Setup,
}

impl Page {
    pub const ALL: [Page; 3] = [Page::Letters, Page::Sheets, Page::Setup];

    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Page::Letters => "Letters",
            Page::Sheets => "Contact sheets",
            Page::Setup => "Learner setup",
        }
    }
}

/// The whole page for where the app stands with this person.
#[component]
pub fn Shell(
    access: Access,
    on_sign_in: EventHandler<()>,
    on_sign_out: EventHandler<()>,
) -> Element {
    // Anyone signed in can sign out: an expert on a shared computer, or
    // someone on the wrong account who wants to switch.
    let signed_in = access.signed_in();
    rsx! {
        header { class: "manage-header",
            p { class: "manage-title", "Blue Eel" }
            p { class: "manage-subtitle", "Management app" }
            if let Access::Expert { name, admin } = &access {
                p { class: "manage-user",
                    "Signed in as {name}"
                    if *admin { " (admin)" }
                }
            }
            if signed_in {
                button {
                    class: "manage-button manage-sign-out",
                    onclick: move |_| on_sign_out.call(()),
                    "Sign out"
                }
            }
        }
        match access {
            Access::Expert { admin, .. } => rsx! { Workspace { admin } },
            Access::SignedOut => rsx! { main { class: "manage-main", SignIn { on_sign_in } } },
            Access::NotAppointed { sub } => rsx! { main { class: "manage-main", NotAppointed { sub } } },
            Access::NotConfigured => rsx! { main { class: "manage-main", NotConfigured {} } },
            Access::Unavailable(words) => rsx! {
                main { class: "manage-main", Notice { title: "Something went wrong", words } }
            },
        }
    }
}

/// What an expert or the admin sees: the pages and the one they are on.
#[component]
pub fn Workspace(admin: bool) -> Element {
    let mut page = use_signal(|| Page::Letters);
    // Shared by both pages, so the version an expert picked stays picked.
    let letters = use_signal(|| Letters::of(LetterSet::LATEST));
    rsx! {
        nav { class: "manage-nav", "aria-label": "Pages",
            for each in Page::ALL {
                button {
                    class: "manage-tab",
                    "aria-current": if page() == each { "page" } else { "false" },
                    onclick: move |_| page.set(each),
                    "{each.name()}"
                }
            }
        }
        main { class: "manage-main",
            if admin {
                p { class: "manage-note",
                    "You are Blue Eel's admin. Appointing domain experts from this app comes next; until then Jim adds them."
                }
            }
            match page() {
                Page::Letters => rsx! { LettersPage { letters } },
                Page::Sheets => rsx! { SheetsPage { letters } },
                Page::Setup => rsx! { SetupPage {} },
            }
        }
    }
}

#[component]
fn SignIn(on_sign_in: EventHandler<()>) -> Element {
    rsx! {
        section { class: "manage-card",
            h1 { "Sign in" }
            p { "This is where Blue Eel's domain experts review the letters, version by version." }
            button { class: "manage-button", onclick: move |_| on_sign_in.call(()), "Sign in with jimhillr" }
        }
    }
}

#[component]
fn NotAppointed(sub: String) -> Element {
    rsx! {
        section { class: "manage-card",
            h1 { "You can't use this app yet" }
            p { "The management app is for Blue Eel's domain experts, and this account hasn't been given access." }
            p {
                "If Jim asked you to review the letters, send him this account ID so he can add you: "
                code { class: "manage-account-id", "{sub}" }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[component]
    fn Harness(access: Access) -> Element {
        rsx! { Shell { access, on_sign_in: |()| {}, on_sign_out: |()| {} } }
    }

    fn render(access: Access) -> String {
        let mut dom = VirtualDom::new_with_props(Harness, HarnessProps { access });
        dom.rebuild_in_place();
        dioxus_ssr::render(&dom).replace("&#39;", "'")
    }

    fn expert(admin: bool) -> Access {
        Access::Expert {
            name: "Ana".into(),
            admin,
        }
    }

    #[test]
    fn an_expert_sees_the_latest_letters_and_the_change_log() {
        let html = render(expert(false));
        assert!(html.contains("Signed in as Ana"));
        assert!(!html.contains("(admin)"));
        assert!(html.contains(&format!(
            "Lettering version {}",
            LetterSet::LATEST.version()
        )));
        assert!(html.contains("aria-label=\"small a\""));
        assert!(html.contains("aria-label=\"capital Z\""));
        assert!(html.contains("Lettering versions"));
        for set in LetterSet::ALL {
            assert!(html.contains(&set.label()), "{set:?} in the picker");
        }
        assert!(html.contains(">Contact sheets</button>"));
    }

    #[test]
    fn the_admin_is_marked_and_told_what_comes_next() {
        let html = render(expert(true));
        assert!(html.contains("Signed in as Ana (admin)"));
        assert!(html.contains("Appointing domain experts"));
    }

    #[test]
    fn nobody_else_sees_any_letters() {
        for access in [
            Access::SignedOut,
            Access::NotAppointed {
                sub: "auth0|x".into(),
            },
            Access::NotConfigured,
            Access::Unavailable("down".into()),
        ] {
            let html = render(access.clone());
            assert!(!html.contains("Lettering version"), "{access:?}");
            assert!(!html.contains("<svg"), "{access:?}");
        }
    }

    #[test]
    fn each_state_says_what_it_is() {
        assert!(render(Access::SignedOut).contains("Sign in with jimhillr"));
        let stranger = render(Access::NotAppointed {
            sub: "auth0|x".into(),
        });
        assert!(stranger.contains("You can't use this app yet"));
        assert!(stranger.contains("auth0|x"), "they can send Jim their ID");
        let not_configured = render(Access::NotConfigured);
        assert!(not_configured.contains("Sign-in isn't set up yet"));
        assert!(!not_configured.contains("infra"));
    }

    #[test]
    fn anyone_signed_in_can_sign_out() {
        assert!(render(expert(false)).contains(">Sign out</button>"));
        assert!(
            render(Access::NotAppointed {
                sub: "auth0|x".into()
            })
            .contains(">Sign out</button>")
        );
        for access in [
            Access::SignedOut,
            Access::NotConfigured,
            Access::Unavailable("down".into()),
        ] {
            assert!(!render(access.clone()).contains("Sign out"), "{access:?}");
        }
    }

    #[test]
    fn no_page_links_to_a_forge() {
        for access in [expert(true), Access::SignedOut] {
            let html = render(access);
            assert!(!html.contains("github"));
            assert!(!html.contains("gitlab"));
        }
    }
}
