//! The app's frame: the header, sign-in and sign-out, the states someone
//! who can't use the app sees, and the pages an expert moves between. The
//! pages only render what they are given, so the SSR tests below check
//! them natively.

use auth_sdk_access_ui::ui::{NoAccess, PeopleAndAccess, WaitingNotice};
use auth_sdk_access_ui::wire;
use dioxus::prelude::*;
use sparkhill_tracing::letters::{LetterSet, Letters};

use crate::access::{Access, Token};
use crate::agreement::ExpertAgreement;
use crate::feedback::{NotesPage, use_notes};
use crate::guardians::{GuardianView, use_guardian};
use crate::learners::LearnersView;
use crate::letters::LettersPage;
use crate::setup::SetupPage;
use crate::sheets::SheetsPage;
use crate::tracings::TracingsView;

/// The pages an expert can open, and the admin's Experts page.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Page {
    Letters,
    /// Every note on every letter.
    Feedback,
    /// The experts' uploaded tracings, for the scorecard.
    Tracings,
    Sheets,
    Setup,
    /// The learners who shared their practice with this expert.
    Learners,
    /// Who may use the app: the admin only (`appoint`).
    Experts,
    /// A guardian's own learners and devices, once guardian sign-up is
    /// switched on (sparkhill decision 0006).
    Guardian,
}

impl Page {
    pub const ALL: [Page; 8] = [
        Page::Letters,
        Page::Feedback,
        Page::Tracings,
        Page::Sheets,
        Page::Setup,
        Page::Learners,
        Page::Experts,
        Page::Guardian,
    ];

    /// What the tab says. The Experts tab counts the people asking for
    /// access.
    #[must_use]
    pub fn name(self, waiting: usize) -> String {
        match self {
            Page::Letters => "Letters".into(),
            Page::Feedback => "Feedback".into(),
            Page::Tracings => "Tracings".into(),
            Page::Sheets => "Contact sheets".into(),
            Page::Setup => "Learner setup".into(),
            Page::Learners => "Learners".into(),
            Page::Experts if waiting == 0 => "Experts".into(),
            Page::Experts => format!("Experts ({waiting})"),
            Page::Guardian => "My learners".into(),
        }
    }

    /// Whether this person gets the tab at all: Experts for the admin only
    /// (the server refuses anyone else anyway), and My learners only once
    /// the server answers the Guardian page (`guardians`).
    #[must_use]
    pub fn shown(self, admin: bool, guardians: bool) -> bool {
        match self {
            Page::Experts => admin,
            Page::Guardian => guardians,
            _ => true,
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
            if let Access::Expert { name, admin, .. } = &access {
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
            Access::Expert { name, admin, waiting, token } => rsx! { Workspace { name, admin, waiting, token } },
            Access::SignedOut => rsx! { main { class: "manage-main", SignIn { on_sign_in } } },
            Access::NotAppointed { email, token } => rsx! { NotAppointed { email, token } },
            Access::NotConfigured => rsx! { main { class: "manage-main", NotConfigured {} } },
            Access::Unavailable(words) => rsx! {
                main { class: "manage-main", Notice { title: "Something went wrong", words } }
            },
        }
    }
}

/// What an expert or the admin sees: the pages and the one they are on.
/// `waiting` is how many people are asking the admin for access, and
/// `name` what their notes are signed with.
#[component]
pub fn Workspace(name: String, admin: bool, waiting: usize, token: Token) -> Element {
    let mut page = use_signal(|| Page::Letters);
    // Loaded once, for the Letters and Feedback pages.
    use_notes(token.0.clone(), name);
    // Shared by both pages, so the version an expert picked stays picked.
    let letters = use_signal(|| Letters::of(LetterSet::LATEST));
    // Hidden until the server answers it: off while GUARDIAN_SIGN_UP is.
    let guardian = use_guardian(token.0.clone());
    let guardians = crate::guardians::view::open(&guardian.read());
    rsx! {
        nav { class: "manage-nav", "aria-label": "Pages",
            for each in Page::ALL.into_iter().filter(|p| p.shown(admin, guardians)) {
                button {
                    class: "manage-tab",
                    "aria-current": if page() == each { "page" } else { "false" },
                    onclick: move |_| page.set(each),
                    "{each.name(waiting)}"
                }
            }
        }
        main { class: "manage-main",
            if admin && page() != Page::Experts {
                WaitingNotice { waiting }
            }
            match page() {
                Page::Letters => rsx! { LettersPage { letters } },
                Page::Feedback => rsx! { NotesPage {} },
                Page::Tracings => rsx! { TracingsView { token: token.0.clone() } },
                Page::Sheets => rsx! { SheetsPage { letters } },
                Page::Setup => rsx! { SetupPage {} },
                Page::Learners => rsx! { LearnersView { token: token.0.clone() } },
                Page::Experts if admin => rsx! {
                    PeopleAndAccess { url: crate::api_url(wire::PATH), token: token.0.clone() }
                },
                Page::Experts => rsx! { LettersPage { letters } },
                Page::Guardian => rsx! { GuardianView { token: token.0.clone(), page: guardian } },
            }
        }
    }
}

/// Someone signed in whom nobody appointed: the "no access" page, where
/// they can ask the admin for access. Once guardian sign-up is on, a
/// parent or legal guardian gets their own learners above it.
#[component]
fn NotAppointed(email: Option<String>, token: Token) -> Element {
    let guardian = use_guardian(token.0.clone());
    let guardians = crate::guardians::view::open(&guardian.read());
    rsx! {
        main { class: "manage-main",
            if guardians {
                GuardianView { token: token.0.clone(), page: guardian }
            }
            ExpertAgreement {}
            NoAccess {
                app: "Blue Eel",
                email,
                url: crate::api_url(wire::REQUEST_PATH),
                token: token.0,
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
    use crate::access::tests::token;

    #[component]
    fn Harness(access: Access) -> Element {
        rsx! { Shell { access, on_sign_in: |()| {}, on_sign_out: |()| {} } }
    }

    fn render(access: Access) -> String {
        let mut dom = VirtualDom::new_with_props(Harness, HarnessProps { access });
        dom.rebuild_in_place();
        dioxus_ssr::render(&dom).replace("&#39;", "'")
    }

    fn expert(admin: bool, waiting: usize) -> Access {
        Access::Expert {
            name: "Ana".into(),
            admin,
            waiting,
            token: token(),
        }
    }

    fn stranger() -> Access {
        Access::NotAppointed {
            email: Some("pat@example.com".into()),
            token: token(),
        }
    }

    #[test]
    fn an_expert_sees_the_latest_letters_and_the_change_log() {
        let html = render(expert(false, 0));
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
    fn only_the_admin_gets_the_experts_tab() {
        assert!(!render(expert(false, 0)).contains(">Experts"));
        let html = render(expert(true, 0));
        assert!(html.contains("Signed in as Ana (admin)"));
        assert!(html.contains(">Experts</button>"));
        assert!(!html.contains("asking for access"));
    }

    #[test]
    fn the_admin_is_told_when_people_are_asking() {
        let html = render(expert(true, 2));
        assert!(html.contains(">Experts (2)</button>"));
        assert!(html.contains("2 people are asking for access"));
        // An expert never sees a count, even if one slipped through.
        assert!(!render(expert(false, 2)).contains("asking for access"));
    }

    #[test]
    fn the_tabs_name_the_waiting_count_only_on_experts() {
        assert_eq!(Page::Experts.name(0), "Experts");
        assert_eq!(Page::Experts.name(1), "Experts (1)");
        assert_eq!(Page::Letters.name(4), "Letters");
        assert!(!Page::Experts.shown(false, false));
        assert!(Page::Experts.shown(true, false) && Page::Letters.shown(false, false));
        assert_eq!(Page::Guardian.name(3), "My learners");
        assert!(
            !Page::Guardian.shown(true, false),
            "hidden while sign-up is off"
        );
        assert!(Page::Guardian.shown(false, true));
    }

    #[test]
    fn nobody_else_sees_any_letters() {
        for access in [
            Access::SignedOut,
            stranger(),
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
        let stranger = render(stranger());
        assert!(stranger.contains("You don't have access to this app"));
        assert!(stranger.contains("Blue Eel's management app"));
        assert!(stranger.contains(">Request access</button>") || stranger.contains("Sending"));
        assert!(stranger.contains("pat@example.com"));
        assert!(
            !stranger.contains("auth0|"),
            "no account ID to copy any more"
        );
        let not_configured = render(Access::NotConfigured);
        assert!(not_configured.contains("Sign-in isn't set up yet"));
        assert!(!not_configured.contains("infra"));
    }

    #[test]
    fn anyone_signed_in_can_sign_out() {
        assert!(render(expert(false, 0)).contains(">Sign out</button>"));
        assert!(render(stranger()).contains(">Sign out</button>"));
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
        for access in [expert(true, 1), Access::SignedOut, stranger()] {
            let html = render(access);
            assert!(!html.contains("github"));
            assert!(!html.contains("gitlab"));
        }
    }
}
