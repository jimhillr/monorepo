// One build is the website or the native app, never both (sparkhill
// decision 0009 item 1).
#[cfg(all(feature = "web", feature = "native"))]
compile_error!("build the native app with --no-default-features --features native");

mod account;
mod actor;
mod bevy_js;
mod canvas_js;
mod carry_over;
mod components;
mod device;
mod experts;
#[cfg(test)]
mod flow_tests;
#[cfg(test)]
mod font;
mod forget;
mod grants;
mod grown_ups;
mod guardian_mode;
mod health;
mod help_desk;
#[cfg(any(target_arch = "wasm32", feature = "native", test))]
mod kept;
mod learner_session;
mod left_out;
mod look;
#[cfg(all(feature = "split", target_arch = "wasm32"))]
mod low_numbers;
mod modes;
#[cfg(feature = "native")]
mod native;
mod only_practice;
mod pages;
mod parts;
mod patterns;
mod place;
#[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
mod prerender;
mod programs;
mod progress;
mod query_history;
#[cfg(test)]
mod render_tests;
mod seasonal;
#[cfg(test)]
mod session_flow_tests;
mod settings;
mod setup;
#[cfg(test)]
mod setup_flow_tests;
mod share;
mod site_pages;
mod state;
mod strokes;
mod technique;
#[cfg(test)]
mod test_device;
#[cfg(test)]
mod test_worker;
// The native app uses only the key: it counts nothing.
#[cfg_attr(not(any(target_arch = "wasm32", test)), allow(dead_code))]
mod usage;
mod way_back;

// Blue Eel's letters and checks live in their own crate (../tracing), with
// no Dioxus in them; these names keep `crate::letters` and the rest working.
use sparkhill_tracing::{labelled, letters, tracing_check};

use actor::Actor;
use components::actor_chip::ActorChip;
use components::focus_trap;
use components::icon::Icon;
use components::learner_session::{LearnerHeader, SessionBar, SessionState};
use components::left_bar::LeftBar;
use components::setup_prompt::SetupPrompt;
use components::sign_in_finishing::SignInFinishing;
use components::sign_in_stopped::SignInStopped;
use design_system_icons::IconName;
use dioxus::document::eval;
use dioxus::prelude::*;
use experts::Experts;
use experts::routes::{
    AdminInbox, AgentAccess, ContactSheets, Feedback, FeedbackInbox, Flags, Lettering, PracticeLab,
    Questions, SetupLinks, SharedLearners, StartHere, SupportInbox, Tracings, Usage,
};
use grown_ups::{GrownUpsPart, Part};
use health::HealthBar;
use help_desk::{AskPage as AskForHelp, SendFeedback, SupportRequestPage as SupportRequest};
use pages::{
    capital::Capital, congratulations::Congratulations, create_account::CreateAccount, data::Data,
    grown_ups::GrownUps, help::Help, home::Home, join::Join, letter::Letter, money::Money,
    my_learners::MyLearners, my_students::MyStudents, not_found::NotFound, personas::Personas,
    practice_settings::PracticeSettings, privacy::Privacy, sharing::Sharing, sign_in::SignIn,
    start_session::StartSession, welcome::Welcome, word::Word, your_account::YourAccount,
};
use settings::Settings;
use std::rc::Rc;

fn main() {
    #[cfg(all(feature = "split", target_arch = "wasm32"))]
    low_numbers::take();
    // Release prerenders each page on the build machine (src/prerender.rs).
    // Never on Android, which starts this with no arguments at all, so
    // asking for them reads whatever is in their place.
    #[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
    {
        let args: Vec<String> = std::env::args().skip(1).collect();
        if let Some(("prerender", rest)) = args.split_first().map(|(a, r)| (a.as_str(), r)) {
            std::process::exit(prerender::run(rest));
        }
    }
    #[cfg(feature = "native")]
    native::launch(App);
    #[cfg(not(feature = "native"))]
    dioxus::launch(App);
}

pub use routes::Route;

/// The routes, in a module of their own so the lint allowance covers the
/// code `Routable` generates: the catch-all NotFound route matches every
/// address, so the parser it generates ends with a branch that can't be
/// reached, which an `allow` on the enum alone doesn't cover.
#[allow(unreachable_code)]
mod routes {
    use super::*;

    /// Application routes matching blue.eel.education's navigation structure
    #[derive(Clone, Routable, Debug, PartialEq)]
    pub enum Route {
        #[layout(Shell)]
        #[route("/")]
        Home {},
        #[route("/letter")]
        Letter {},
        #[route("/word")]
        Word {},
        #[route("/capital")]
        Capital {},
        #[route("/congratulations")]
        Congratulations {},
        /// Where an expert signs in, and the admin's Experts page
        /// (`experts.rs`).
        #[route("/experts")]
        Experts {},
        /// The admin's home, their Inbox (standards decision 0055 item 8,
        /// `experts/admin_inbox.rs`).
        #[route("/admin")]
        AdminInbox {},
        /// The admin's per-user flags (auth_sdk decision 0007,
        /// `experts/routes.rs`).
        #[route("/flags")]
        Flags {},
        /// How much Blue Eel is used, for the admin (sparkhill decision
        /// 0010, `experts/usage.rs`).
        #[route("/usage")]
        Usage {},
        /// The admin's Agent access page (feedback decision 0001 item 4,
        /// `experts/agents.rs`); the fragment is the code in an agent's
        /// approve link.
        #[route("/agent-access#:code")]
        AgentAccess { code: String },
        /// The admin's Support and Feedback inbox (user feedback phase 6,
        /// `experts/routes.rs`): what grown-ups asked and sent.
        #[route("/support-inbox")]
        SupportInbox {},
        #[route("/feedback-inbox")]
        FeedbackInbox {},
        /// An expert's views (sparkhill decision 0007 item 2,
        /// `experts/routes.rs`). Start here is a new expert's first.
        #[route("/start-here")]
        StartHere {},
        #[route("/questions")]
        Questions {},
        #[route("/shared-learners")]
        SharedLearners {},
        #[route("/tracings")]
        Tracings {},
        #[route("/feedback")]
        Feedback {},
        #[route("/lettering")]
        Lettering {},
        #[route("/contact-sheets")]
        ContactSheets {},
        #[route("/setup-links")]
        SetupLinks {},
        /// The experts' modes, to try and to make a setup link from
        /// (decision 0007 item 3).
        #[route("/practice-lab")]
        PracticeLab {},
        /// Who practices what, and how (sparkhill decision 0007 item 3).
        #[route("/settings")]
        PracticeSettings {},
        /// Where a grown-up signs in: one sign-in for every role (decision
        /// 0007 item 3, decision 0008 item 3).
        #[route("/sign-in")]
        SignIn {},
        /// The same page for someone who pressed Create a free account.
        #[route("/create-account")]
        CreateAccount {},
        /// A signed-in account's one question, what brings you here, and
        /// Add a role (decision 0008 item 4).
        #[route("/welcome")]
        Welcome {},
        /// The admin's and testers' personas (`auth_sdk` decision 0007
        /// item 5, `pages/personas.rs`).
        #[route("/personas")]
        Personas {},
        /// A guardian's views (decision 0007 items 2 and 4).
        #[route("/session")]
        StartSession {},
        #[route("/learners")]
        MyLearners {},
        /// Everything kept about each learner (decision 0006 item 7).
        #[route("/data")]
        Data {},
        /// Your account: Delete my account, for every role (risk decision
        /// 0004).
        #[route("/account")]
        YourAccount {},
        /// An educator's home, My students (sparkhill decision 0008 item 6):
        /// their programs and the families who share with them.
        #[route("/students")]
        MyStudents {},
        #[route("/sharing")]
        Sharing {},
        /// What an account adds, for the grown-ups (sparkhill decision
        /// 0008 items 2 and 9).
        #[route("/grown-ups")]
        GrownUps {},
        /// The one invitation page (sparkhill decision 0008 item 8): a
        /// link, a QR code or a typed code opens it.
        #[route("/join")]
        Join {},
        /// The user guide (`../docs/user`), compiled in, so it works
        /// offline; the fragment opens a section (`/help#blue-eel-getting-help`).
        #[route("/help#:section")]
        Help { section: String },
        /// What Blue Eel keeps (sparkhill decision 0006 item 6).
        #[route("/privacy")]
        Privacy {},
        /// Send feedback and Ask for help, from the practice menu, and the
        /// page a private support link opens (user feedback phase 6,
        /// `help_desk.rs`). The link's secret is in its fragment.
        #[route("/send-feedback")]
        SendFeedback {},
        #[route("/ask")]
        AskForHelp {},
        #[route("/support/:id")]
        SupportRequest { id: String },
        /// Where the money goes, which the runway bar's explainer opens
        /// (`health.rs`).
        #[route("/money")]
        Money {},
        /// Any other address, such as a mistyped link.
        #[route("/:..segments")]
        NotFound { segments: Vec<String> },
    }
}

impl Route {
    /// Whether the page is always on the design system: the experts'
    /// pages, the help desk, and Your account and Personas, whose screens
    /// are `auth_sdk`'s.
    #[must_use]
    pub fn on_design_system(&self) -> bool {
        self.is_experts()
            || self.is_help_desk()
            || matches!(self, Route::YourAccount {} | Route::Personas {})
    }

    /// Whether this is one of the help desk's pages (Send feedback, Ask for
    /// help and a private link), whose forms the feedback crates draw in the design
    /// system's tokens.
    #[must_use]
    pub fn is_help_desk(&self) -> bool {
        matches!(
            self,
            Route::SendFeedback {} | Route::AskForHelp {} | Route::SupportRequest { .. }
        )
    }

    /// Whether this is one of the experts' pages.
    #[must_use]
    pub fn is_experts(&self) -> bool {
        matches!(
            self,
            Route::Experts {}
                | Route::AdminInbox {}
                | Route::Flags {}
                | Route::Usage {}
                | Route::AgentAccess { .. }
                | Route::StartHere {}
                | Route::Questions {}
                | Route::SupportInbox {}
                | Route::FeedbackInbox {}
                | Route::SharedLearners {}
                | Route::Tracings {}
                | Route::Feedback {}
                | Route::Lettering {}
                | Route::ContactSheets {}
                | Route::SetupLinks {}
                | Route::PracticeLab {}
        )
    }
}

/// Root application component: the router, on the renderer's history
/// with a link's query kept in the address (`query_history.rs`).
#[component]
fn App() -> Element {
    #[cfg(feature = "native")]
    let sign_ins = native::sign_in::use_sign_ins(native::grown_up_check::use_check());
    use_hook(|| {
        // Every `eval` below runs Blue Eel's own JavaScript files, never
        // code from a string (src/device.rs, SPK-T15). At the root, so a task
        // that outlives its page (`spawn_forever`) finds it too.
        #[cfg(target_arch = "wasm32")]
        dioxus::core::provide_root_context(
            Rc::new(device::WebDevice) as Rc<dyn dioxus::document::Document>
        );
        #[cfg(feature = "native")]
        {
            let window = dioxus::document::document();
            dioxus::core::provide_root_context(native::links::Window(window.clone()));
            dioxus::core::provide_root_context(Rc::new(device::NativeDevice(
                window,
                sign_ins.clone(),
            ))
                as Rc<dyn dioxus::document::Document>);
        }
        #[cfg(not(feature = "native"))]
        keep_queries(dioxus::history::history());
    });
    #[cfg(not(feature = "native"))]
    return rsx! {
        Router::<Route> {}
    };
    #[cfg(feature = "native")]
    {
        native::use_files();
        #[cfg(target_os = "android")]
        {
            native::app_link::use_returns(&sign_ins);
            native::chosen_files::use_chosen_files();
        }
        #[cfg(target_os = "ios")]
        native::ipad_files::use_files();
        #[cfg(feature = "driven")]
        native::driven::use_questions();
        // What a browser does with the page after a sign-in or a sign-out.
        rsx! {
            for load in sign_ins.loads() {
                Load { key: "{load}" }
            }
        }
    }
}

/// One load of the native app, from the start page.
#[cfg(feature = "native")]
#[component]
fn Load() -> Element {
    use_hook(|| keep_queries(Rc::new(dioxus::history::MemoryHistory::default())));
    rsx! {
        Router::<Route> {}
    }
}

/// Has the pages below use `history`, with a link's query kept in it, and
/// know whether the address holds a sign-in's answer.
fn keep_queries(history: Rc<dyn dioxus::history::History>) {
    provide_context(query_history::CameBack::read(&history.current_route()));
    dioxus::history::provide_history_context(Rc::new(query_history::QueryKeeping(history)));
}

/// Counts the Practice settings saves, so an open practice page starts its
/// level again with the new settings.
#[derive(Clone, Copy)]
pub struct SettingsSaved(pub Signal<u32>);

/// The practice page last open, where saving Practice settings goes back to.
#[derive(Clone, Copy)]
pub struct LastPractice(pub Signal<Route>);

/// Whether the practice page about to open starts at once: its link was the
/// landing page's main button, so the learner has already asked for a letter
/// (sparkhill decision 0008 item 1). The page takes it back as it opens.
#[derive(Clone, Copy)]
pub struct StartsAtOnce(pub Signal<bool>);

/// The app's version, shown at the foot of the left bar as on the live
/// app, so a teacher reporting a problem can say which one they have.
pub(crate) const VERSION: &str = env!("CARGO_PKG_VERSION");

/// The shell's classes: with the letters font on, the one that names its
/// letter set and whether it is aligned (public/assets/app.css).
fn shell_class(letters: Option<modes::Letters>) -> String {
    match letters {
        Some(letters) => format!("shell letters-font {}", modes::letters_font_class(letters)),
        None => "shell".to_owned(),
    }
}

/// Header with the actor chip, the left bar and page content, around every
/// route (sparkhill decision 0007). It is a layout inside the router
/// because `Link` needs a parent router.
#[component]
fn Shell() -> Element {
    #[cfg(feature = "native")]
    {
        native::links::use_links();
        native::back::use_back();
    }
    let mut menu_open = use_signal(|| false);
    // The menu button, so closing the drawer gives focus back to it
    // (SPRK-010).
    let mut menu_button = use_signal(|| None::<Rc<MountedData>>);
    // The page's main content, where Skip to content moves focus (WCAG
    // 2.4.1): past the header and the left bar's rail.
    let mut main_content = use_signal(|| None::<Rc<MountedData>>);
    let saved = use_context_provider(|| SettingsSaved(Signal::new(0))).0;
    // A guardian's timed learner session (src/learner_session.rs): while
    // it runs, the settings and setup links are hidden. It also holds the
    // signed-in account (src/account.rs).
    let session = use_context_provider(SessionState::new);
    // Whether someone new is old enough for an account (components/age.rs).
    let age = use_context_provider(components::age::Age::default);
    use_future(move || age.load());
    // The role picked from the actor chip, kept on the device
    // (`actor::ROLE_KEY`, decision 0007 item 1).
    let mut chosen_role = session.role;
    use_future(move || async move {
        let kept = eval(&actor::load_role_js())
            .join::<String>()
            .await
            .unwrap_or_default();
        if !kept.is_empty() && chosen_role().is_none() {
            chosen_role.set(Some(kept));
        }
    });
    // An expert's sign-in (`experts.rs`), kept in memory for this load.
    use_context_provider(experts::ExpertState::new);
    // The practice page to go back to after saving Practice settings.
    let mut last_practice = use_context_provider(|| LastPractice(Signal::new(Route::Home {}))).0;
    // Opened by a full page load, the way back is the one this tab kept
    // (src/way_back.rs), unless a practice page has opened since.
    use_future(move || async move {
        let kept = eval(&way_back::load_js())
            .join::<String>()
            .await
            .unwrap_or_default();
        if let Some(kept) = way_back::read(&kept)
            && *last_practice.peek() == (Route::Home {})
        {
            last_practice.set(kept);
        }
    });
    use_context_provider(|| StartsAtOnce(Signal::new(false)));
    let route = use_route::<Route>();
    // The page Send feedback or Ask for help was opened from (help_desk.rs).
    let mut came_from = use_context_provider(|| {
        help_desk::CameFrom(Signal::new(
            help_desk::came_from(&route).unwrap_or_else(|| "/".into()),
        ))
    })
    .0;
    use_effect(use_reactive!(|route| {
        if let Some(path) = help_desk::came_from(&route) {
            came_from.set(path);
        }
    }));
    use_effect(use_reactive!(|route| {
        if way_back::is_practice(&route) {
            eval(&way_back::keep_js(&route));
            last_practice.set(route);
        }
    }));
    let locked = (session.phase)().locked();
    // Counts a visit, never a learner's session (src/usage.rs).
    #[cfg(target_arch = "wasm32")]
    usage::use_usage(session, &use_route::<Route>());
    // While a learner practices, Back never leaves them on a page of the
    // grown-up's (src/only_practice.rs).
    let astray = only_practice::use_only_practice(&(session.phase)(), use_route::<Route>());
    // In the native app a grown-up answers a question before a grown-ups'
    // page opens, a sign-in starts or a link leaves (sparkhill decision
    // 0009, src/native/grown_up_check.rs). Never on the website.
    #[cfg(feature = "native")]
    let (page_waits, grown_up_check) = {
        let in_the_way = astray || (session.closed)().is_some() || (session.stopped)().is_some();
        let page_waits = native::grown_up_check::use_page_waits(use_route::<Route>(), in_the_way);
        (
            page_waits,
            rsx! { native::grown_up_check::GrownUpCheck { page_waits } },
        )
    };
    #[cfg(not(feature = "native"))]
    let (page_waits, grown_up_check) = (false, rsx! {});
    // A link changes the page inside the app, which a browser says nothing
    // about: focus goes to the new page, so a screen reader reads it and Tab
    // goes on from there. Not on the first load, nor for a new fragment. A
    // page behind the grown-up check gets it once the check is answered:
    // until then it stays in the check's own field.
    let mut on_page = use_signal(|| page_of(&route));
    use_effect(use_reactive!(|(route, page_waits)| {
        let page = page_of(&route);
        if !page_waits && *on_page.peek() != page {
            on_page.set(page);
            refocus(main_content);
        }
    }));
    // The runway bar (src/health.rs) is behind its flag, and never shows to
    // a learner in a session: the explainer and its link are for grown-ups,
    // and a session has no way out of practice (decision 0007 item 5).
    let runway_bar = health::shows((session.account)().as_ref()) && !locked;
    let seasonal = seasonal::shows((session.account)().as_ref(), &use_route::<Route>(), locked);
    // The font, letters and aligned modes (src/modes.rs): the letters font
    // of the learner's letter set, aligned to the guide lines when they
    // chose that too, if they chose the font, read again after every save
    // of the settings panel.
    let letters_font = use_resource(move || async move {
        let _ = saved();
        let chosen = Settings::parse(
            &eval(&settings::load_js())
                .join::<String>()
                .await
                .unwrap_or_default(),
        );
        let learner = settings::learner(&chosen);
        let font = eval(&modes::load_choice_js(&modes::LETTERS_FONT, &learner))
            .join::<String>()
            .await
            .unwrap_or_default();
        let set = eval(&modes::load_choice_js(&modes::LETTER_SET, &learner))
            .join::<String>()
            .await
            .unwrap_or_default();
        let aligned = eval(&modes::load_choice_js(&modes::ALIGNED, &learner))
            .join::<String>()
            .await
            .unwrap_or_default();
        (modes::chosen(&modes::LETTERS_FONT, &font) == "letters")
            .then(|| modes::Letters::parse(&set, &aligned))
    });
    let letters_font = letters_font().flatten();
    // The look mode (src/look.rs): the design system, if the learner chose
    // it, applied again after every save of the settings panel. The
    // experts' pages (src/experts.rs), the help desk (src/help_desk.rs) and
    // Your account are always on the design system.
    let closed = (session.closed)().is_some();
    // Why a sign-in didn't finish takes the page's place (auth_sdk decision
    // 0009 item 1), on the design system too, until the person goes on. Every
    // sign-in comes back to `/`, so any other page is after that.
    let mut stopped = session.stopped;
    let at_home = matches!(use_route::<Route>(), Route::Home {});
    use_effect(use_reactive!(|at_home| if !at_home {
        stopped.set(None);
    }));
    // Coming back from a sign-in, nothing says Guest or Sign in until it is
    // known who came back, or that a learner's session is running.
    let finishing = (session.finishing)()
        && at_home
        && matches!((session.phase)(), learner_session::Phase::Off);
    let bare = locked || finishing;
    let on_experts = use_route::<Route>().on_design_system() || closed || stopped().is_some();
    let mut experts_look = use_signal(|| on_experts);
    use_effect(use_reactive!(|on_experts| experts_look.set(on_experts)));
    use_resource(move || async move {
        let _ = saved();
        let experts = experts_look();
        let chosen = Settings::parse(
            &eval(&settings::load_js())
                .join::<String>()
                .await
                .unwrap_or_default(),
        );
        let choice = eval(&modes::load_choice_js(
            &look::LOOK,
            &settings::learner(&chosen),
        ))
        .join::<String>()
        .await
        .unwrap_or_default();
        eval(&look::apply_js(experts || look::design_system_on(&choice)));
    });

    let mut close_menu = move || {
        menu_open.set(false);
        refocus(menu_button);
    };

    // Who is using Blue Eel (src/actor.rs, sparkhill decisions 0007 and
    // 0008): the header's chip names them, from the account's roles, and
    // the left bar lists their views.
    let open = Actor::open(&(session.phase)(), (session.account)().as_ref());
    let actor = Actor::pick(&open, chosen_role().as_deref());
    let news = (session.account)().and_then(|a| a.news).unwrap_or_default();

    rsx! {
        div {
            class: shell_class(letters_font),
            // The header is taller with the strip (app.css).
            "data-runway": if runway_bar { Some("on") } else { None },

            // The first stop for Tab: on a wide screen the rail's links come
            // before the page, so this jumps past them. Hidden until it has
            // focus (app.css). The address keeps no #content: focus moves
            // here, without the router seeing a new address.
            if !locked {
                a {
                    class: "skip-link",
                    href: "#content",
                    onclick: move |e| {
                        e.prevent_default();
                        refocus(main_content);
                    },
                    "Skip to content"
                }
            }

            header {
                class: "app-header",
                // A few snowflakes, petals or leaves, behind the rest.
                if seasonal {
                    GrownUpsPart { part: Part::Seasonal, quiet: true }
                }
                // How Blue Eel is doing, across the top of the screen.
                if runway_bar {
                    HealthBar {}
                }
                div {
                    class: "app-header-row",
                    // The menu button opens the left bar as a drawer on narrow
                    // screens; app.css hides it where the rail shows. A
                    // learner has no left bar (decision 0007 item 5).
                    if !bare { button {
                        r#type: "button",
                        aria_label: "Menu",
                        aria_expanded: "{menu_open}",
                        class: "header-button menu-button",
                        onmounted: move |e| menu_button.set(Some(e.data())),
                        onclick: move |_| menu_open.toggle(),
                        Icon { name: IconName::Menu }
                    } }
                    if locked {
                        span { class: "brand brand-learner", "Blue Eel" }
                    } else {
                        Link {
                            to: Route::Home {},
                            onclick: move |_| stopped.set(None),
                            class: "brand",
                            "Blue Eel"
                        }
                    }
                    div { class: "eel-space" }
                    LearnerHeader {}
                    if !finishing {
                        ActorChip {
                            actor: actor.clone(),
                            open: open.clone(),
                            on_pick: move |role: &'static str| {
                                chosen_role.set(Some(role.to_string()));
                                eval(&actor::save_role_js(role));
                            },
                        }
                    }
                }
            }

            if menu_open() && !bare {
                div {
                    class: "drawer-backdrop",
                    onclick: move |_| close_menu(),
                }
                // A modal dialog: it takes focus when it opens, keeps Tab
                // inside and closes on Escape.
                div {
                    role: "dialog",
                    aria_modal: "true",
                    aria_label: "Menu",
                    "data-trap": "menu",
                    class: "drawer menu-drawer",
                    tabindex: "-1",
                    onmounted: move |e| async move {
                        let _ = e.set_focus(true).await;
                    },
                    onkeydown: move |e| focus_trap::on_key(&e, "menu", close_menu),
                    LeftBar { actor: actor.clone(), news, on_go: move |()| menu_open.set(false) }
                }
            }

            // While the account has a persona on (auth_sdk decision 0007).
            components::persona_bar::PersonaBar {}

            SessionBar {}

            // A domain expert's setup link (src/setup.rs), if the address has one.
            if !locked {
                SetupPrompt {}
            }

            div {
                class: "shell-body",
                // The left bar as a rail, on screens 900 px and wider
                // (index.html); the drawer above on narrower ones.
                if !bare {
                    aside {
                        class: "rail",
                        LeftBar { actor, news, on_go: move |()| {} }
                    }
                }
                main {
                    class: "app-main",
                    id: "content",
                    tabindex: "-1",
                    onmounted: move |e| main_content.set(Some(e.data())),
                    if let Some(sign_in) = (session.closed)() {
                        GrownUpsPart { part: Part::ClosedAccount { sign_in } }
                    } else if let Some(stopped) = stopped() {
                        SignInStopped { stopped }
                    } else if finishing {
                        SignInFinishing {}
                    } else if !astray && !page_waits {
                        // A new page when a persona starts or stops, so
                        // none keeps what it read as the other account.
                        for on in [components::persona_bar::on_now(session)] {
                            Outlet::<Route> { key: "{on}" }
                        }
                    }
                }
            }

            {grown_up_check}
        }
    }
}

/// The page `route` opens, whatever its fragment.
fn page_of(route: &Route) -> String {
    let address = route.to_string();
    address.split('#').next().unwrap_or_default().to_owned()
}

/// Gives focus to an element: a header button once its drawer has
/// closed, or the main content from Skip to content and on a new page.
fn refocus(button: Signal<Option<Rc<MountedData>>>) {
    if let Some(button) = button() {
        spawn(async move {
            let _ = button.set_focus(true).await;
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_agents_approve_link_keeps_its_code() {
        let link = "/agent-access#K7QF-92MP";
        let Ok(route) = link.parse::<Route>() else {
            panic!("the link opens no page");
        };
        assert!(matches!(&route, Route::AgentAccess { code } if code == "K7QF-92MP"));
        assert_eq!(route.to_string(), link);
    }

    #[test]
    fn the_menu_opens_each_level() {
        let routes: Vec<Route> = actor::Actor::Guest.sections()[0]
            .views
            .iter()
            .map(|v| v.route())
            .take(3)
            .collect();
        assert_eq!(
            routes,
            vec![Route::Letter {}, Route::Word {}, Route::Capital {}]
        );
    }

    #[test]
    fn an_unknown_address_opens_the_wrong_page_screen() {
        for address in ["/nope", "/letters", "/letter/b", "/tracing"] {
            let route: Route = address.parse().expect("every address has a route");
            assert!(
                matches!(route, Route::NotFound { .. }),
                "{address} gave {route:?}"
            );
        }
        let known: Route = "/letter".parse().expect("/letter has a route");
        assert_eq!(
            "/settings".parse::<Route>().ok(),
            Some(Route::PracticeSettings {})
        );
        for (address, route) in [
            ("/sign-in", Route::SignIn {}),
            ("/create-account", Route::CreateAccount {}),
            ("/session", Route::StartSession {}),
            ("/learners", Route::MyLearners {}),
            ("/data", Route::Data {}),
            ("/account", Route::YourAccount {}),
            ("/students", Route::MyStudents {}),
            ("/sharing", Route::Sharing {}),
            ("/grown-ups", Route::GrownUps {}),
            ("/join", Route::Join {}),
            ("/shared-learners", Route::SharedLearners {}),
            ("/practice-lab", Route::PracticeLab {}),
            ("/money", Route::Money {}),
        ] {
            assert_eq!(address.parse::<Route>().ok(), Some(route));
        }
        assert_eq!(known, Route::Letter {});
    }
}
