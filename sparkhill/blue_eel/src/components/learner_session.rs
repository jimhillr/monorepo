//! The learner session's screens (`learner_session.rs`, sparkhill decision
//! 0006 item 4, laid out by decision 0007 item 5): what the header shows
//! while a learner practices (time left and the Grown-up button), and the
//! bar under it once a guardian has turned guardian features back on. A
//! guardian starts a session from the Start a session view
//! (`pages/start_session.rs`). Off unless [`learner_session::available`].
//!
//! It also runs the app's one sign-in (sparkhill decision 0008 item 3):
//! on the load that finishes one, it asks the API Worker who the account
//! is (`crate::account`) and opens the page the sign-in began on, or that
//! account's home. After a reload it says the adult was signed out (item
//! 10).

use crate::Route;
use crate::account::{self, Account, Role};
use crate::actor::save_role_js;
use crate::experts::{start, whats_new};
use crate::learner_session::{self as session, Answer, Boot, Keeps, Next, Phase, Session, Stopped};
use crate::query_history::CameBack;
use crate::way_back;
use auth_sdk_access_ui::ui::SignIn;
use design_system_icons::svg;
use dioxus::document::eval;
use dioxus::prelude::*;
use sparkhill_tracing::avatars::avatar;

/// The session's state, shared by the shell, the bar and the settings
/// panel.
#[derive(Clone, Copy)]
pub struct SessionState {
    pub phase: Signal<Phase>,
    /// Whether Guardian sign-in is offered ([`session::available`]).
    pub available: Signal<bool>,
    /// The last thing that went wrong, for a guardian to read.
    pub problem: Signal<Option<String>>,
    /// The sign-in that didn't finish on this load, whose card takes the
    /// page's place (`components/sign_in_stopped.rs`).
    pub stopped: Signal<Option<Stopped>>,
    /// The device's clock (seconds), kept by [`SessionBar`] while a
    /// session runs, for the time left in the header.
    pub clock: Signal<u64>,
    /// The signed-in account, on this page load only.
    pub account: Signal<Option<Account>>,
    /// The role picked from the chip or the welcome page, kept on the
    /// device as a word (`actor::ROLE_KEY`).
    pub role: Signal<Option<String>>,
    /// The page reloaded while an adult was signed in (decision 0008 item
    /// 10), until they sign in again or carry on.
    pub reloaded: Signal<bool>,
    /// The sign-in of an account its owner deleted: while it is set the
    /// app shows only Keep my account (`components/your_account.rs`).
    pub closed: Signal<Option<SignIn>>,
    /// Blue Eel has read what this device keeps, so `phase` says whether a
    /// learner's session is running (`usage.rs`).
    pub started: Signal<bool>,
    /// This load came back from a sign-in that is still being finished:
    /// the page says so in place of the signed-out home page.
    pub finishing: Signal<bool>,
}

impl SessionState {
    /// A fresh state, before [`SessionBar`] has read the device.
    #[must_use]
    pub fn new() -> SessionState {
        SessionState {
            phase: Signal::new(Phase::Off),
            available: Signal::new(false),
            problem: Signal::new(None),
            stopped: Signal::new(None),
            clock: Signal::new(0),
            account: Signal::new(None),
            role: Signal::new(None),
            reloaded: Signal::new(false),
            closed: Signal::new(None),
            started: Signal::new(false),
            finishing: Signal::new(
                try_consume_context::<CameBack>().is_some_and(|CameBack(came_back)| came_back),
            ),
        }
    }

    /// Opens Blue Eel as `role`, as if picked from the chip, and keeps it
    /// on the device. The account was read when they signed in, so a role
    /// they have only just taken on is offered for this page load too.
    pub fn open_as(mut self, role: Role) {
        self.account.with_mut(|account| {
            if let Some(account) = account.as_mut()
                && !account.offers(role)
            {
                account.starting.push(role);
            }
        });
        self.role.set(Some(role.name().to_owned()));
        let _ = eval(&save_role_js(role.name()));
    }
}

impl Default for SessionState {
    fn default() -> Self {
        Self::new()
    }
}

pub(crate) async fn now() -> u64 {
    eval(session::NOW_JS)
        .join::<String>()
        .await
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(0)
}

pub(crate) async fn call(token: &str, action: Option<&str>) -> Answer {
    Answer::parse(
        &eval(&session::call_js(token, action))
            .join::<String>()
            .await
            .unwrap_or_default(),
    )
}

/// Forgets who the signed-in adult is, so their name and views never show
/// on a learner's screen.
fn forget_adult(mut state: SessionState, experts: Option<crate::experts::ExpertState>) {
    state.account.set(None);
    if let Some(mut experts) = experts {
        experts.access.set(None);
    }
}

/// Forgets the session and the token and signs out at Auth0. `early`
/// tells the Worker first, with the token, if there still is one.
///
/// The adult who started the session on this page load is forgotten with
/// it, so their name, views and token never come back on the learner's
/// screen while Auth0 answers.
pub(crate) async fn finish(
    mut state: SessionState,
    experts: Option<crate::experts::ExpertState>,
    early: Option<(String, Session)>,
) {
    if let Some((token, running)) = early {
        let _ = call(&token, Some(&session::end_action(&running))).await;
    }
    // The landing page says the session is over (decision 0008 item 10).
    // Noted before the phase changes: that restarts the clock that may
    // have called this, which drops it at its next wait.
    let _ = eval(&session::ended_js()).join::<String>().await;
    forget_adult(state, experts);
    state.phase.set(Phase::Off);
    let _ = eval(&session::sign_out_js()).join::<String>().await;
}

/// Calls the Worker for the learner's running session (a finished tracing,
/// or the question whether it may go on), and ends the session here when
/// the Worker says the learner can't practice any more ([`session::over`]).
/// The answer to the question also says what the live shares keep now, so
/// a share stopped or changed elsewhere changes what is sent from here.
/// While a guardian has their features back on nothing ends under them:
/// the next question after they hand the tablet back does it.
pub(crate) async fn call_running(
    mut state: SessionState,
    experts: Option<crate::experts::ExpertState>,
    token: &str,
    running: &Session,
    action: &str,
) {
    let answer = call(token, Some(action)).await;
    // Another session may have started while the Worker answered.
    let Phase::Locked { session, token } = state.phase.peek().clone() else {
        return;
    };
    if !session.is(running) {
        return;
    }
    if session::over(&answer) {
        finish(state, experts, None).await;
        return;
    }
    let keeps = Keeps::parse(&answer.body).filter(|_| answer.status == 200);
    if let Some(now) = keeps.map(|k| session.keeping(k))
        && now != session
    {
        let _ = eval(&session::save_js(&now));
        state.phase.set(Phase::Locked {
            session: now,
            token,
        });
    }
}

/// Whether the adult with `token` is one of the guardians of `running`'s
/// learner. The Worker's page leaves out paused learners, so for one it
/// doesn't list, it is asked about the session too: a paused learner's
/// guardian can still end it here.
async fn guards(token: &str, running: &Session) -> bool {
    let answer = call(token, None).await;
    let Some(page) = session::page(&answer.body).filter(|_| answer.status == 200) else {
        return false;
    };
    page.learners.iter().any(|l| l.id == running.learner)
        || session::paused(&call(token, Some(&session::check_action(running))).await)
}

/// What boot found, acted on.
async fn start_up(
    mut state: SessionState,
    experts: Option<crate::experts::ExpertState>,
    nav: Option<dioxus::router::Navigator>,
) {
    let boot = Boot::parse(
        &eval(&session::boot_js())
            .join::<String>()
            .await
            .unwrap_or_default(),
    );
    state.available.set(session::available(boot.dev));
    state.stopped.set(boot.stopped());
    match session::next(boot, now().await) {
        Next::Stay(phase) => state.phase.set(phase),
        Next::SignOut => finish(state, experts, None).await,
        Next::Reloaded => {
            state.reloaded.set(true);
            state.phase.set(Phase::Off);
        }
        Next::Account {
            token,
            id_token,
            back,
        } => read_account(state, experts, nav, (token, id_token), back).await,
        Next::Unlock {
            session,
            token,
            id_token,
            back,
        } => {
            let theirs = if session.school {
                crate::schools::teaches(&token, &session.learner).await
            } else {
                guards(&token, &session).await
            };
            if theirs {
                // They are back as the learner's guardian or teacher,
                // whatever else the account holds. For this page load only:
                // it isn't a role they picked from the chip.
                let role = if session.school {
                    Role::Educator
                } else {
                    Role::Guardian
                };
                state.role.set(Some(role.name().to_owned()));
                state.phase.set(Phase::Unlocked {
                    session,
                    token: token.clone(),
                });
                read_account(state, experts, nav, (token, id_token), back).await;
            } else {
                state.problem.set(Some(if session.school {
                    format!(
                        "Only {}'s teacher can turn a teacher's features back on.",
                        session.nickname
                    )
                } else {
                    format!(
                        "Only one of {}'s guardians can turn guardian features back on.",
                        session.nickname
                    )
                }));
                state.phase.set(Phase::Locked {
                    session,
                    token: None,
                });
            }
        }
    }
}

/// Asks the Worker who the account is, with `tokens`, and opens what it
/// holds: the page the sign-in began on (`back`), or the account's home
/// (decision 0008 item 9). Also run again after a persona starts or stops
/// (`auth_sdk` decision 0007 item 5), since the account lives in memory on
/// this page load only. The learner persona opens its timed session. A
/// deleted account opens nothing but Keep my account.
///
/// A session whose guardian or teacher is back ([`Phase::Unlocked`]) goes
/// on. If they lock or end it before the Worker answers, the answer is
/// dropped, so nothing of theirs comes back on the learner's screen.
///
/// `tokens` are the sign-in's access token, then its ID token.
pub(crate) async fn read_account(
    mut state: SessionState,
    experts: Option<crate::experts::ExpertState>,
    nav: Option<dioxus::router::Navigator>,
    tokens: (String, Option<String>),
    back: Option<String>,
) {
    let (token, id_token) = tokens;
    let unlocked = |phase: &Phase| matches!(phase, Phase::Unlocked { .. });
    let running = unlocked(&state.phase.peek());
    let answer = Answer::parse(
        &eval(&session::call_path_js(account::PATH, &token, None))
            .join::<String>()
            .await
            .unwrap_or_default(),
    );
    if running && !unlocked(&state.phase.peek()) {
        return;
    }
    if answer.status == account::CLOSED && (state.closed)().is_none() {
        let sign_in = account::deletion_sign_in(token, id_token);
        state.closed.set(Some(sign_in));
        return;
    }
    state.closed.set(None);
    match Account::from_answer(answer.status, &answer.body, token.clone()) {
        Ok(mut signed_in) => {
            signed_in.id_token = id_token.map(crate::experts::access::Token);
            if signed_in.holds(account::Role::Expert) {
                signed_in.start_here = start::shown(
                    &eval(&start::load_js())
                        .join::<String>()
                        .await
                        .unwrap_or_default(),
                );
            }
            let home = signed_in.home((state.role)().as_deref());
            let learner = signed_in
                .persona
                .as_ref()
                .is_some_and(|p| p.key == account::LEARNER_PERSONA);
            if let Some(mut experts) = experts {
                experts
                    .access
                    .set(Some(crate::experts::access::Access::from_account(
                        &signed_in,
                    )));
            }
            state.account.set(Some(signed_in));
            spawn(whats_new::load(state.account));
            if learner && learner_persona(state, &token).await {
                if let Some(nav) = nav {
                    nav.push(Route::Letter {});
                }
                return;
            }
            if !running {
                state.phase.set(Phase::Choosing {
                    token,
                    page: session::Page::default(),
                });
            }
            // Back to the page the sign-in began on, or this
            // account's home (decision 0008 item 9).
            let to = back
                .filter(|b| b != "/")
                .and_then(|b| b.parse::<Route>().ok())
                .unwrap_or(home);
            if let Some(nav) = nav {
                nav.push(to);
            }
        }
        Err(words) => {
            if let Some(mut experts) = experts {
                experts
                    .access
                    .set(Some(crate::experts::access::Access::Unavailable(
                        words.clone(),
                    )));
            }
            state.problem.set(Some(words));
        }
    }
}

/// Opens the learner persona's session, which the Worker started with the
/// persona on a sample learner: guardian features off, as any session.
/// `false` when there is none to open, or a Grown-up just unlocked it.
async fn learner_persona(mut state: SessionState, token: &str) -> bool {
    let answer = call(token, None).await;
    let Some(running) = session::page(&answer.body)
        .filter(|_| answer.status == 200)
        .and_then(|page| page.running_session())
    else {
        return false;
    };
    if matches!(&*state.phase.peek(), Phase::Unlocked { session, .. } if session.is(&running)) {
        return false;
    }
    let _ = eval(&session::save_js(&running)).join::<String>().await;
    state.phase.set(Phase::Locked {
        session: running,
        token: Some(token.to_owned()),
    });
    true
}

/// Starts the one sign-in at Auth0 (decision 0008 item 3), which asks
/// for the password again every time and offers to create an account,
/// coming back to `back` afterwards.
pub fn sign_in(problem: Signal<Option<String>>, back: &str) {
    leave(problem, session::sign_in_js(back));
}

/// [`sign_in`] for someone who asked to create an account, which Auth0's
/// page then opens on. `year` is when they were born, which passed
/// (`components/age.rs`): this tab holds it until they are back.
pub fn create_account(problem: Signal<Option<String>>, year: u16, back: &str) {
    let hold = crate::device::tab_set(super::age::YEAR_KEY, &year.to_string());
    let go = session::create_account_js(back);
    leave(problem, crate::device::then(&[hold, go]));
}

/// Leaves for Auth0 with `js`.
fn leave(mut problem: Signal<Option<String>>, js: String) {
    problem.set(None);
    spawn(async move {
        let _ = eval(&js).join::<String>().await;
    });
}

/// The bar under the header once a guardian has turned guardian features
/// back on during a session, and what went wrong, if anything. Reads the
/// device when the app opens, and ends the session on time.
#[component]
pub fn SessionBar() -> Element {
    let state = use_context::<SessionState>();
    let mut phase = state.phase;
    let mut problem = state.problem;
    let mut clock = state.clock;

    let experts = try_use_context::<crate::experts::ExpertState>();
    // Only inside the router: the app always has one, a test may not.
    let router = try_use_context::<dioxus::router::RouterContext>();
    let nav = router.as_ref().map(|_| navigator());
    let (mut started, mut finishing) = (state.started, state.finishing);
    use_future(move || async move {
        start_up(state, experts, nav).await;
        finishing.set(false);
        started.set(true);
    });
    let mut reloaded = state.reloaded;

    // The clock, while a session runs: the minutes left, then the end, and
    // in between the Worker is asked whether the session may go on. That
    // call runs beside the clock, so a slow one never holds up the end.
    use_resource(move || async move {
        let Some(running) = phase().session().cloned() else {
            return;
        };
        let mut at = now().await;
        let mut asked = at;
        loop {
            clock.set(at);
            if at >= running.ends_at {
                finish(state, experts, None).await;
                return;
            }
            if at >= asked + session::CHECK_SECONDS {
                asked = at;
                if let Phase::Locked {
                    session,
                    token: Some(token),
                } = phase.peek().clone()
                {
                    spawn(async move {
                        let ask = session::check_action(&session);
                        call_running(state, experts, &token, &session, &ask).await;
                    });
                }
            }
            let Ok(later) = eval(&session::wait_js(session::tick(running.ends_at, at)))
                .join::<String>()
                .await
            else {
                return;
            };
            at = later.parse().unwrap_or(at + 1);
        }
    });

    // The learner gets the tablet back on a practice page, with nothing of
    // the adult's left in memory but the token the session sends with.
    let lock = move |_| {
        if let Phase::Unlocked { session, token } = phase() {
            phase.set(Phase::Locked {
                session,
                token: Some(token),
            });
            forget_adult(state, experts);
            problem.set(None);
            let here = router
                .as_ref()
                .and_then(|r| r.full_route_string().parse::<Route>().ok());
            if let Some(nav) = nav
                && !here.is_some_and(|h| way_back::is_practice(&h))
            {
                nav.replace(Route::Home {});
            }
        }
    };
    let end_now = move |_| {
        if let Phase::Unlocked { session, token } = phase() {
            spawn(async move { finish(state, experts, Some((token, session))).await });
        }
    };

    rsx! {
        match phase() {
            Phase::Off | Phase::Choosing { .. } | Phase::Picking { .. } | Phase::Locked { .. } => rsx! {
                if reloaded() && matches!(phase(), Phase::Off) {
                    div {
                        class: "signed-out-notice",
                        role: "status",
                        span { "You were signed out when the page reloaded." }
                        button {
                            r#type: "button",
                            class: "eel-button eel-button-inline",
                            onclick: move |_| {
                                let here = router.as_ref().map_or_else(|| "/".to_owned(), dioxus::router::RouterContext::full_route_string);
                                sign_in(problem, &here);
                            },
                            "Sign in"
                        }
                        button {
                            r#type: "button",
                            class: "eel-button-quiet eel-button-inline",
                            onclick: move |_| reloaded.set(false),
                            "Carry on as a guest"
                        }
                    }
                }
                if let Some(words) = problem() {
                    p { class: "session-problem", role: "status", "{words}" }
                }
            },
            Phase::Unlocked { session, .. } => rsx! {
                div {
                    class: "session-bar session-unlocked",
                    role: "region",
                    "aria-label": "Learner session",
                    Picture { name: session.avatar.clone() }
                    span { class: "eel-strong", if session.school { "Teacher features are on" } else { "Guardian features are on" } }
                    span { class: "session-time", role: "timer", "{session.nickname}: {session::time_left(session.ends_at, clock())}" }
                    div { class: "eel-space" }
                    button { r#type: "button", class: "eel-button-quiet eel-button-inline", onclick: lock, "Lock and hand back" }
                    button { r#type: "button", class: "eel-button eel-button-inline", onclick: end_now, "End session now" }
                }
                if let Some(words) = problem() {
                    p { class: "session-problem", role: "status", "{words}" }
                }
            },
        }
    }
}

/// What the header shows while a learner practices (decision 0007 item
/// 5): the time left and the Grown-up button, which signs a guardian or
/// the teacher in again. The chip beside it names the learner. While a
/// class's pictures show, only the button does.
#[component]
pub fn LearnerHeader() -> Element {
    let state = use_context::<SessionState>();
    // Where a teacher signs in again before anyone has started: their class.
    let (left, back) = match (state.phase)() {
        Phase::Locked { session, .. } => (
            Some(session::time_left(session.ends_at, (state.clock)())),
            "/",
        ),
        Phase::Picking { .. } => (None, "/class"),
        Phase::Off | Phase::Choosing { .. } | Phase::Unlocked { .. } => return rsx! {},
    };
    rsx! {
        div {
            class: "learner-header",
            role: "region",
            "aria-label": "Learner session",
            if let Some(left) = left {
                span { class: "session-time", role: "timer", "{left}" }
            }
            button {
                r#type: "button",
                class: "grown-up",
                onclick: move |_| sign_in(state.problem, back),
                "Grown-up"
            }
        }
    }
}

/// A learner's picture, drawn from its name: one of the animals in the
/// jimhillr icon set (`sparkhill_tracing::avatars`), `size` pixels square
/// (`.learner-picture` in `public/assets/app.css`, with a class for each
/// size used, which `tests/styles.rs` checks). It is an image named
/// for the animal, unless `decorative`, where words beside it already say
/// whose it is. An unknown name draws nothing.
#[component]
pub fn Picture(
    #[props(into)] name: String,
    #[props(default = 32)] size: u16,
    #[props(default)] decorative: bool,
) -> Element {
    let Some(picture) = avatar(&name) else {
        return rsx! {};
    };
    let label = (!decorative).then_some(picture.label);
    rsx! {
        span {
            class: "learner-picture learner-picture-{size}",
            dangerous_inner_html: svg(picture.icon, label),
        }
    }
}
