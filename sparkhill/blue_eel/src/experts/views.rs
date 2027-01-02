//! The experts' frame: sign-in and sign-out for someone who isn't an
//! expert yet, the states someone who can't use the pages sees, and the
//! one page an expert opened from the left bar (sparkhill decision 0007
//! item 2). The pages only render what they are given, so the SSR tests
//! below check them natively.

use auth_sdk_access_ui::ui::{FlagsAdmin, PeopleAndAccess, WaitingNotice};
use auth_sdk_access_ui::wire;
use dioxus::prelude::*;
use feedback_manage::ui::{FeedbackInbox, SupportInbox};
use sparkhill_tracing::letters::{LetterSet, Letters};

#[cfg(test)]
use crate::actor::View;
use crate::components::page_head::{self, Head};
use crate::experts::access::{Access, Token};
use crate::experts::admin_changes::AdminChanges;
use crate::experts::admin_inbox::InboxPage;
use crate::experts::agents::AgentsPage;
use crate::experts::ask::{AgreementFirst, AskToJoin};
use crate::experts::feedback::{NotesPage, use_notes};
use crate::experts::lab::LabPage;
use crate::experts::learners::LearnersView;
use crate::experts::letters::LettersPage;
use crate::experts::questions::{QuestionsView, use_questions};
use crate::experts::setup::SetupPage;
use crate::experts::sheets::SheetsPage;
use crate::experts::start::StartPage;
use crate::experts::tracings::TracingsView;
use crate::experts::usage::UsagePage;
use crate::experts::whats_new::wire::View as NewsView;
use crate::experts::whats_new::{AdminNews, use_opened};

/// The experts' pages, one per left-bar view, and the admin's Experts
/// page.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Page {
    /// What waits for the admin in each inbox (standards decision 0055
    /// item 8): the admin's home.
    Admin,
    /// The three things a new expert does first (expert feedback phase 3).
    Start,
    /// What Blue Eel asks its experts (expert feedback phase 1).
    Questions,
    /// Who may use the pages: the admin only (`appoint`).
    Experts,
    /// Blue Eel's per-user flags (`auth_sdk` decision 0007): the admin
    /// only (`appoint`).
    Flags,
    /// How much Blue Eel is used (sparkhill decision 0010): the admin only
    /// (`appoint`).
    Usage,
    /// What agents ask to read of the experts' feedback (feedback decision
    /// 0001 item 4): the admin only (`appoint`).
    Agents,
    /// What grown-ups asked with Ask for help (user feedback phase 6):
    /// the admin only.
    Support,
    /// What people sent with Send feedback: the admin only.
    Inbox,
    /// The learners who shared their practice with this expert.
    Learners,
    /// The experts' uploaded tracings, for the scorecard.
    Tracings,
    /// Every note on every letter.
    Feedback,
    Letters,
    Sheets,
    Setup,
    /// The experts' modes, tried on this device (decision 0007 item 3).
    Lab,
}

impl Page {
    #[cfg(test)]
    pub const ALL: &[Page] = &[
        Page::Admin,
        Page::Experts,
        Page::Flags,
        Page::Usage,
        Page::Agents,
        Page::Start,
        Page::Questions,
        Page::Support,
        Page::Inbox,
        Page::Learners,
        Page::Tracings,
        Page::Feedback,
        Page::Letters,
        Page::Sheets,
        Page::Setup,
        Page::Lab,
    ];

    /// The left-bar view that opens this page.
    #[cfg(test)]
    #[must_use]
    pub fn view(self) -> View {
        match self {
            Page::Admin => View::AdminInbox,
            Page::Experts => View::Experts,
            Page::Flags => View::Flags,
            Page::Usage => View::Usage,
            Page::Agents => View::AgentAccess,
            Page::Start => View::StartHere,
            Page::Questions => View::Questions,
            Page::Support => View::SupportInbox,
            Page::Inbox => View::FeedbackInbox,
            Page::Learners => View::SharedLearners,
            Page::Tracings => View::Tracings,
            Page::Feedback => View::Feedback,
            Page::Letters => View::Lettering,
            Page::Sheets => View::ContactSheets,
            Page::Setup => View::SetupLinks,
            Page::Lab => View::PracticeLab,
        }
    }

    /// The page's title and description (WEB-101).
    #[must_use]
    pub fn head(self) -> Head {
        match self {
            Page::Admin => page_head::ADMIN_INBOX.head,
            Page::Experts => page_head::EXPERTS.head,
            Page::Flags => page_head::FLAGS.head,
            Page::Usage => page_head::USAGE.head,
            Page::Agents => page_head::AGENT_ACCESS.head,
            Page::Start => page_head::START_HERE.head,
            Page::Questions => page_head::QUESTIONS.head,
            Page::Support => page_head::SUPPORT_INBOX.head,
            Page::Inbox => page_head::FEEDBACK_INBOX.head,
            Page::Learners => page_head::SHARED_LEARNERS.head,
            Page::Tracings => page_head::TRACINGS.head,
            Page::Feedback => page_head::FEEDBACK.head,
            Page::Letters => page_head::LETTERING.head,
            Page::Sheets => page_head::CONTACT_SHEETS.head,
            Page::Setup => page_head::SETUP_LINKS.head,
            Page::Lab => page_head::PRACTICE_LAB.head,
        }
    }

    /// The page's own address, for a sign-in to come back to.
    #[must_use]
    pub fn route(self) -> crate::Route {
        use crate::Route;
        match self {
            Page::Admin => Route::AdminInbox {},
            Page::Experts => Route::Experts {},
            Page::Flags => Route::Flags {},
            Page::Usage => Route::Usage {},
            Page::Agents => Route::AgentAccess {
                code: String::new(),
            },
            Page::Start => Route::StartHere {},
            Page::Questions => Route::Questions {},
            Page::Support => Route::SupportInbox {},
            Page::Inbox => Route::FeedbackInbox {},
            Page::Learners => Route::SharedLearners {},
            Page::Tracings => Route::Tracings {},
            Page::Feedback => Route::Feedback {},
            Page::Letters => Route::Lettering {},
            Page::Sheets => Route::ContactSheets {},
            Page::Setup => Route::SetupLinks {},
            Page::Lab => Route::PracticeLab {},
        }
    }

    /// The page's name, as the left bar and its heading say it.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Page::Admin => "Inbox",
            Page::Experts => "Experts",
            Page::Flags => "Flags",
            Page::Usage => "Usage",
            Page::Agents => "Agent access",
            Page::Start => "Start here",
            Page::Questions => "Questions",
            Page::Support => "Support",
            Page::Inbox => "People's feedback",
            Page::Learners => "Learners shared with me",
            Page::Tracings => "Tracings",
            Page::Feedback => "Feedback",
            Page::Letters => "Letters",
            Page::Sheets => "Contact sheets",
            Page::Setup => "Setup links",
            Page::Lab => "Practice lab",
        }
    }

    /// What the page is for, said to someone who isn't signed in
    /// (sparkhill decision 0008 item 9).
    #[must_use]
    pub fn purpose(self) -> &'static str {
        match self {
            Page::Admin => "Where Blue Eel's admin sees what waits for them.",
            Page::Experts => {
                "Where Blue Eel's admin appoints its domain experts, and where anyone can ask to be one."
            }
            Page::Flags => {
                "Where Blue Eel's admin turns a feature on for everyone, for no one, or only for the experts listed."
            }
            Page::Usage => {
                "Where Blue Eel's admin sees how many people use it, as numbers only, and what broke."
            }
            Page::Agents => {
                "Where Blue Eel's admin lets an agent read the experts' notes and answers, without names, for one hour."
            }
            Page::Support => "Where Blue Eel's admin answers what grown-ups ask with Ask for help.",
            Page::Inbox => "Where Blue Eel's admin reads what people send with Send feedback.",
            Page::Learners => {
                "Practice that learners' guardians chose to share with you, one of Blue Eel's domain experts."
            }
            Page::Tracings => {
                "Where Blue Eel's domain experts upload tracings for the tracing check's scorecard."
            }
            Page::Start => {
                "Where one of Blue Eel's domain experts starts: the three things that help Blue Eel most."
            }
            Page::Questions => "What Blue Eel asks its domain experts, and their answers.",
            Page::Feedback => "Every note Blue Eel's domain experts left on every letter.",
            Page::Letters => {
                "Each letter at each lettering version, for Blue Eel's domain experts to review."
            }
            Page::Sheets => "Every letter on one sheet, to print, for Blue Eel's domain experts.",
            Page::Setup => {
                "Where Blue Eel's domain experts make a link that sets a learner's modes."
            }
            Page::Lab => "Where Blue Eel's domain experts try the experts' modes on this device.",
        }
    }

    /// Whether only the admin may open this page: Inbox, Experts, Flags,
    /// Agent access and the two inboxes Inbox opens.
    #[must_use]
    pub fn admin_only(self) -> bool {
        matches!(
            self,
            Page::Admin
                | Page::Experts
                | Page::Flags
                | Page::Usage
                | Page::Agents
                | Page::Support
                | Page::Inbox
        )
    }

    /// What an expert gets at this address: the admin's pages
    /// ([`Page::admin_only`]) show an expert the learners shared with them
    /// instead (the server refuses them those pages' data anyway).
    #[must_use]
    pub fn for_role(self, admin: bool) -> Page {
        if self.admin_only() && !admin {
            Page::Learners
        } else {
            self
        }
    }
}

/// The whole page for where the app stands with this person, at `page`.
#[component]
pub fn Shell(
    access: Access,
    page: Page,
    on_sign_in: EventHandler<()>,
    on_sign_out: EventHandler<()>,
) -> Element {
    let signed_in = access.signed_in();
    match access {
        // An expert's chip and left bar name them and sign them out
        // (decision 0007 items 1 and 2).
        // An expert meets the agreement before any of their pages
        // (decision 0008 item 7).
        Access::Expert {
            agreement: true,
            token,
            ..
        } => rsx! {
            div { class: "manage-main", AgreementFirst { token } }
        },
        Access::Expert {
            name,
            admin,
            waiting,
            token,
            ..
        } => rsx! { Workspace { name, admin, waiting, token, page: page.for_role(admin) } },
        Access::SignedOut => rsx! {
            div { class: "manage-main", SignIn { page, on_sign_in } }
        },
        // Signed in but not an expert: they may be on the wrong account,
        // so Sign out stays in reach.
        Access::NotAppointed { email, token } => rsx! {
            Header { signed_in, on_sign_out }
            NotAppointed { email, token }
        },
        Access::Unavailable(words) => rsx! {
            Header { signed_in, on_sign_out }
            div { class: "manage-main", Notice { title: "Something went wrong", words } }
        },
    }
}

/// The title over the sign-in and the states before an expert's pages.
#[component]
fn Header(signed_in: bool, on_sign_out: EventHandler<()>) -> Element {
    rsx! {
        header { class: "manage-header",
            p { class: "manage-title", "Experts" }
            p { class: "manage-subtitle", "For Blue Eel's domain experts" }
            if signed_in {
                button {
                    class: "manage-button manage-sign-out",
                    onclick: move |_| on_sign_out.call(()),
                    "Sign out"
                }
            }
        }
    }
}

/// What an expert or the admin sees on `page`. `waiting` is how many
/// people are asking the admin for access, and `name` what their notes are
/// signed with.
#[component]
pub fn Workspace(name: String, admin: bool, waiting: usize, token: Token, page: Page) -> Element {
    // Shared by the Letters and Contact sheets pages, so the version an
    // expert picked stays picked as they move between them.
    let own = use_signal(|| Letters::of(LetterSet::LATEST));
    let letters = try_use_context::<crate::experts::ExpertState>().map_or(own, |s| s.letters);
    rsx! {
        div { class: "manage-main",
            if admin && !page.admin_only() {
                WaitingNotice { waiting }
            }
            // People and access shows the changes itself.
            if admin && page != Page::Experts {
                AdminChanges {}
            }
            if admin {
                AdminNews {}
            }
            match page {
                Page::Start => rsx! { StartPage { token: token.0.clone(), admin } },
                Page::Questions => rsx! { WithQuestions { token: token.0.clone(), name, QuestionsView {} } },
                Page::Letters => rsx! { WithNotes { token: token.0.clone(), name, LettersPage { letters } } },
                Page::Feedback => rsx! { WithNotes { token: token.0.clone(), name, opens: true, NotesPage {} } },
                Page::Tracings => rsx! { TracingsView { token: token.0.clone() } },
                Page::Sheets => rsx! { SheetsPage { letters } },
                Page::Setup => rsx! { SetupPage {} },
                Page::Lab => rsx! { LabPage {} },
                Page::Learners => rsx! { LearnersView { token: token.0.clone() } },
                Page::Admin => rsx! { InboxPage { token: token.0.clone() } },
                Page::Experts => rsx! {
                    PeopleAndAccess {
                        url: crate::experts::api_url(wire::PATH),
                        email_url: crate::experts::api_url(wire::EMAIL_PATH),
                        token: token.0.clone(),
                    }
                },
                Page::Flags => rsx! {
                    FlagsAdmin { url: crate::experts::api_url(wire::flags::FLAGS_PATH), token: token.0.clone() }
                },
                Page::Usage => rsx! { UsagePage { token: token.0.clone() } },
                Page::Agents => rsx! { AgentsPage { token: token.0.clone() } },
                // Same origin: the Worker that serves Blue Eel answers them
                // (user feedback phase 6, ../../blue_eel_manage_worker/src/help_desk.rs).
                Page::Support => rsx! {
                    document::Link { rel: "stylesheet", href: feedback_manage::ui::MANAGE_CSS }
                    h1 { class: "manage-page-title", "Support inbox" }
                    SupportInbox { subjects: crate::help_desk::subjects(), token: token.0.clone() }
                },
                Page::Inbox => rsx! {
                    document::Link { rel: "stylesheet", href: feedback_manage::ui::MANAGE_CSS }
                    h1 { class: "manage-page-title", "People's feedback" }
                    FeedbackInbox { topics: crate::help_desk::topics(), token: token.0.clone() }
                },
            }
        }
    }
}

/// Loads the questions for the Questions page.
#[component]
fn WithQuestions(token: String, name: String, children: Element) -> Element {
    let questions = use_questions(token.clone(), name);
    use_opened(token, NewsView::Questions, move || {
        questions.loaded().is_some()
    });
    rsx! { {children} }
}

/// Loads the notes for the pages that show them (Letters and Feedback).
/// `opens` on Feedback, whose news it is.
#[component]
fn WithNotes(
    token: String,
    name: String,
    #[props(default)] opens: bool,
    children: Element,
) -> Element {
    let notes = use_notes(token.clone(), name);
    use_opened(token, NewsView::Feedback, move || {
        opens && notes.loaded().is_some()
    });
    rsx! { {children} }
}

/// Someone signed in whom nobody appointed: **Ask to join**, where they
/// ask with a short note and see where their request stands (decision
/// 0008 item 7). Guardians have their own pages in guardian mode
/// (`crate::guardian_mode`).
#[component]
fn NotAppointed(email: Option<String>, token: Token) -> Element {
    rsx! {
        div { class: "manage-main", AskToJoin { email, token } }
    }
}

/// The page, signed out: what it is for and one Sign in button, which
/// comes back here (sparkhill decision 0008 item 9). The same sign-in as
/// every grown-up's; the account says whether they are an expert. Nobody is
/// offered an account for a page it won't open: the admin's say nothing of
/// one, and the experts' say where to ask to join, which is Experts.
#[component]
fn SignIn(page: Page, on_sign_in: EventHandler<()>) -> Element {
    rsx! {
        section { class: "manage-card",
            h1 { "{page.name()}" }
            p { "{page.purpose()}" }
            button { class: "manage-button", onclick: move |_| on_sign_in.call(()), "Sign in" }
            if page == Page::Experts {
                p { class: "manage-subtitle",
                    "Experts are appointed. To ask to join, sign in, or "
                    a { href: "/create-account", "create an account, free" }
                    "."
                }
            } else if !page.admin_only() {
                p { class: "manage-subtitle",
                    "Experts are appointed. "
                    a { href: "/experts", "Ask to join" }
                }
            }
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
    use crate::experts::access::tests::token;

    #[component]
    fn Harness(access: Access, page: Page) -> Element {
        rsx! { Shell { access, page, on_sign_in: |()| {}, on_sign_out: |()| {} } }
    }

    fn render_at(access: Access, page: Page) -> String {
        let mut dom = VirtualDom::new_with_props(Harness, HarnessProps { access, page });
        dom.rebuild_in_place();
        dioxus_ssr::render(&dom).replace("&#39;", "'")
    }

    fn render(access: Access) -> String {
        render_at(access, Page::Letters)
    }

    fn expert(admin: bool, waiting: usize) -> Access {
        Access::Expert {
            name: "Ana".into(),
            admin,
            waiting,
            agreement: false,
            token: token(),
        }
    }

    fn new_expert() -> Access {
        Access::Expert {
            name: "Ana".into(),
            admin: false,
            waiting: 0,
            agreement: true,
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
    }

    #[test]
    fn the_pages_have_no_tabs_of_their_own() {
        // The left bar is the navigation now (decision 0007 item 2).
        for &page in Page::ALL {
            let html = render_at(expert(true, 0), page);
            assert!(!html.contains("manage-nav"), "{page:?}");
            // The Support inbox's Waiting, Answered, Closed and All
            // buttons filter its list; they are not navigation.
            if page != Page::Support {
                assert!(!html.contains("manage-tab"), "{page:?}");
            }
        }
    }

    #[test]
    fn each_page_opens_its_own_view() {
        let contains = |page: Page, words: &str| {
            let html = render_at(expert(true, 0), page);
            assert!(html.contains(words), "{page:?} should say {words}");
        };
        contains(Page::Admin, ">Inbox</h1>");
        contains(Page::Experts, "People and access");
        contains(Page::Flags, ">Flags</h1>");
        contains(Page::Usage, ">Usage</h1>");
        contains(Page::Agents, ">Agent access</h1>");
        contains(Page::Sheets, "<h1>Contact sheets</h1>");
        contains(Page::Setup, "<h1>Setup links</h1>");
        contains(Page::Lab, "Practice lab");
        contains(Page::Feedback, "<h1>Feedback</h1>");
        contains(Page::Start, "<h1>Start here</h1>");
        contains(Page::Questions, "<h1>Questions</h1>");
        contains(Page::Tracings, ">Tracings</h1>");
        // Named as the left bar names the view, while it loads too.
        contains(Page::Learners, ">Learners shared with me</h1>");
        let views: Vec<View> = Page::ALL.iter().map(|page| page.view()).collect();
        let mut unique = views.clone();
        unique.dedup();
        assert_eq!(unique, views, "one view per page");
    }

    #[test]
    fn every_state_has_one_h1_and_no_main_of_its_own() {
        // The app's shell (`main.rs`) holds the one main landmark, so a
        // page inside it never opens a second one (axe
        // landmark-no-duplicate-main, landmark-main-is-top-level).
        for access in [
            expert(true, 1),
            expert(false, 0),
            new_expert(),
            Access::SignedOut,
            stranger(),
            Access::Unavailable("down".into()),
        ] {
            for &page in Page::ALL {
                let html = render_at(access.clone(), page);
                assert!(!html.contains("<main"), "{access:?} {page:?}");
                assert_eq!(
                    html.matches("<h1").count(),
                    1,
                    "{access:?} {page:?}: {html}"
                );
            }
        }
    }

    #[test]
    fn only_the_admin_gets_the_experts_page() {
        assert_eq!(Page::Experts.for_role(false), Page::Learners);
        assert_eq!(Page::Experts.for_role(true), Page::Experts);
        assert_eq!(Page::Flags.for_role(false), Page::Learners);
        assert_eq!(Page::Flags.for_role(true), Page::Flags);
        assert_eq!(Page::Agents.for_role(false), Page::Learners);
        assert_eq!(Page::Agents.for_role(true), Page::Agents);
        assert_eq!(Page::Lab.for_role(false), Page::Lab);
        assert!(!render_at(expert(false, 0), Page::Experts).contains("People and access"));
        assert!(!render(expert(true, 0)).contains("asking for access"));
    }

    #[test]
    fn the_admin_is_told_when_people_are_asking() {
        let html = render(expert(true, 2));
        assert!(html.contains("2 people are asking for access"));
        // An expert never sees a count, even if one slipped through.
        assert!(!render(expert(false, 2)).contains("asking for access"));
    }

    #[test]
    fn nobody_else_sees_any_letters() {
        for access in [
            Access::SignedOut,
            stranger(),
            Access::Unavailable("down".into()),
        ] {
            for &page in Page::ALL {
                let html = render_at(access.clone(), page);
                assert!(!html.contains("Lettering version"), "{access:?} {page:?}");
                assert!(!html.contains("<svg"), "{access:?} {page:?}");
                assert!(!html.contains("For domain experts"), "{access:?} {page:?}");
            }
        }
    }

    #[test]
    fn each_state_says_what_it_is() {
        // Signed out, each page says what it is for, with one Sign in
        // that comes back to it (sparkhill decision 0008 item 9).
        for &page in Page::ALL {
            let html = render_at(Access::SignedOut, page);
            assert!(
                html.contains(&format!("<h1>{}</h1>", page.name())),
                "{html}"
            );
            assert!(html.contains(page.purpose()), "{page:?}");
            assert!(html.contains(">Sign in</button>"), "{page:?}");
            assert!(!html.contains("Sign in with jimhillr"), "{page:?}");
            assert_eq!(page.name(), page.view().name());
            assert_eq!(page.route(), page.view().route());
        }
        // No page offers an account it won't open.
        let signed_out = |page| render_at(Access::SignedOut, page);
        for &page in Page::ALL {
            let html = signed_out(page);
            let offers = html.contains("href=\"/create-account\"");
            assert_eq!(offers, page == Page::Experts, "{page:?}");
            let asks = html.contains("href=\"/experts\"");
            assert_eq!(asks, !page.admin_only(), "{page:?}");
            let appointed = html.contains("Experts are appointed.");
            assert_eq!(appointed, asks || offers, "{page:?}");
        }
        // Someone not appointed asks to join (decision 0008 item 7); the
        // request loads in the browser, so the page says so here.
        let stranger = render(stranger());
        assert!(stranger.contains(">Ask to join</h1>"), "{stranger}");
        assert!(stranger.contains("Blue Eel appoints its experts"));
        assert!(stranger.contains("Loading your request"));
        assert!(!stranger.contains("You don't have access"));
        assert!(
            !stranger.contains("auth0|"),
            "no account ID to copy any more"
        );
        // An expert not past the agreement sees only the agreement, on
        // every page.
        for &page in Page::ALL {
            let html = render_at(new_expert(), page);
            assert!(html.contains(">I agree</button>"), "{page:?}");
            assert!(html.contains("The expert agreement"), "{page:?}");
            assert!(!html.contains("Lettering version"), "{page:?}");
        }
    }

    #[test]
    fn someone_not_yet_an_expert_can_sign_out_here() {
        // An expert signs out from the chip and the left bar.
        assert!(render(stranger()).contains(">Sign out</button>"));
        for access in [Access::SignedOut, Access::Unavailable("down".into())] {
            assert!(!render(access.clone()).contains("Sign out"), "{access:?}");
        }
    }

    #[test]
    fn no_page_links_to_a_forge() {
        for access in [expert(true, 1), Access::SignedOut, stranger()] {
            for &page in Page::ALL {
                let html = render_at(access.clone(), page);
                assert!(!html.contains("github"));
                assert!(!html.contains("gitlab"));
            }
        }
    }
}
