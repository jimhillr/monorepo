//! The learner session's screens (`learner_session.rs`, sparkhill decision
//! 0006 item 4, laid out by decision 0007 item 5): what the header shows
//! while a learner practices (time left and the Grown-up button), and the
//! bar under it once a guardian has turned guardian features back on. A
//! guardian starts a session from the Start a session view
//! (`pages/start_session.rs`). Off unless [`learner_session::available`].

use crate::learner_session::{self as session, Answer, Boot, Next, Phase};
use design_system_icons::svg;
use dioxus::document::eval;
use dioxus::prelude::*;
use sparkhill_tracing::avatars::avatar;

const BUTTON_STYLE: &str = "background-color: #0E7A80; color: white; border: none; padding: 10px 14px; border-radius: 8px; font-size: 1rem; cursor: pointer;";
const QUIET_BUTTON_STYLE: &str = "background: white; color: #0E7A80; border: 2px solid #0E7A80; padding: 8px 12px; border-radius: 8px; font-size: 0.95rem; cursor: pointer;";

/// The session's state, shared by the shell, the bar and the settings
/// panel.
#[derive(Clone, Copy)]
pub struct SessionState {
    pub phase: Signal<Phase>,
    /// Whether Guardian sign-in is offered ([`session::available`]).
    pub available: Signal<bool>,
    /// The last thing that went wrong, for a guardian to read.
    pub problem: Signal<Option<String>>,
    /// The device's clock (seconds), kept by [`SessionBar`] while a
    /// session runs, for the time left in the header.
    pub clock: Signal<u64>,
}

impl SessionState {
    /// A fresh state, before [`SessionBar`] has read the device.
    #[must_use]
    pub fn new() -> SessionState {
        SessionState {
            phase: Signal::new(Phase::Off),
            available: Signal::new(false),
            problem: Signal::new(None),
            clock: Signal::new(0),
        }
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

/// Forgets the session and the token and signs out at Auth0. `early`
/// tells the Worker first, with the token, if there still is one.
pub(crate) async fn finish(mut state: SessionState, early: Option<(String, String)>) {
    if let Some((token, learner)) = early {
        let _ = call(&token, Some(&session::end_action(&learner))).await;
    }
    // The landing page says the session is over (decision 0008 item 10).
    // Noted before the phase changes: that restarts the clock that may
    // have called this, which drops it at its next wait.
    let _ = eval(&session::ended_js()).join::<String>().await;
    state.phase.set(Phase::Off);
    let _ = eval(&session::sign_out_js()).join::<String>().await;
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
    if let Some(error) = &boot.error {
        state
            .problem
            .set(Some(session::sign_in_problem(error).to_owned()));
    }
    match session::next(boot, now().await) {
        Next::Stay(phase) => state.phase.set(phase),
        Next::SignOut => finish(state, None).await,
        Next::ReadLearners { token } => {
            let answer = call(&token, None).await;
            match session::page(&answer.body).filter(|_| answer.status == 200) {
                Some(page) => {
                    state.phase.set(Phase::Choosing { token, page });
                    // A guardian signs in to start a session (decision
                    // 0007 item 4).
                    if let Some(nav) = nav {
                        nav.push(crate::Route::StartSession {});
                    }
                }
                None => state
                    .problem
                    .set(Some(session::problem(answer.status, &answer.body))),
            }
        }
        Next::Expert { token, who } => {
            let who = crate::experts::access::SignedIn::from_who(who, token);
            let access = crate::experts::ask_server(who).await;
            // An expert starts on the learners shared with them, the admin
            // on Experts (sparkhill decision 0007 item 2); anyone else
            // sees why they can't, on /experts.
            let first = match &access {
                crate::experts::access::Access::Expert { name, admin, .. } => {
                    let name = name.clone();
                    if *admin {
                        crate::actor::Actor::Admin { name }
                    } else {
                        crate::actor::Actor::Expert { name }
                    }
                    .first_route()
                }
                _ => crate::Route::Experts {},
            };
            if let Some(mut experts) = experts {
                experts.access.set(Some(access));
            }
            if let Some(nav) = nav {
                nav.push(first);
            }
        }
        Next::Unlock { session, token } => {
            let answer = call(&token, None).await;
            let theirs = session::page(&answer.body)
                .filter(|_| answer.status == 200)
                .is_some_and(|page| page.learners.iter().any(|l| l.id == session.learner));
            if theirs {
                state.phase.set(Phase::Unlocked { session, token });
            } else {
                state.problem.set(Some(format!(
                    "Only one of {}'s guardians can turn guardian features back on.",
                    session.nickname
                )));
                state.phase.set(Phase::Locked {
                    session,
                    token: None,
                });
            }
        }
    }
}

/// Starts a guardian's sign-in at Auth0, which asks for the password
/// again every time.
pub fn guardian_sign_in(mut problem: Signal<Option<String>>) {
    problem.set(None);
    spawn(async move {
        let _ = eval(&session::sign_in_js(session::Purpose::Guardian))
            .join::<String>()
            .await;
    });
}

/// The bar under the header once a guardian has turned guardian features
/// back on during a session, and what went wrong, if anything. Reads the
/// device when the app opens, and ends the session on time.
#[component]
pub fn SessionBar() -> Element {
    let state = use_context::<SessionState>();
    let mut phase = state.phase;
    let problem = state.problem;
    let mut clock = state.clock;

    let experts = try_use_context::<crate::experts::ExpertState>();
    // Only inside the router: the app always has one, a test may not.
    let nav = try_use_context::<dioxus::router::RouterContext>().map(|_| navigator());
    use_future(move || async move { start_up(state, experts, nav).await });

    // The clock, while a session runs: the minutes left, then the end.
    use_resource(move || async move {
        let Some(running) = phase().session().cloned() else {
            return;
        };
        let mut at = now().await;
        loop {
            clock.set(at);
            if at >= running.ends_at {
                finish(state, None).await;
                return;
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

    let lock = move |_| {
        if let Phase::Unlocked { session, token } = phase() {
            phase.set(Phase::Locked {
                session,
                token: Some(token),
            });
        }
    };
    let end_now = move |_| {
        if let Phase::Unlocked { session, token } = phase() {
            spawn(async move { finish(state, Some((token, session.learner))).await });
        }
    };

    rsx! {
        match phase() {
            Phase::Off | Phase::Choosing { .. } | Phase::Locked { .. } => rsx! {
                if let Some(words) = problem() {
                    p { class: "session-problem", role: "status", style: "margin: 8px 16px 0; color: #9B1C1C;", "{words}" }
                }
            },
            Phase::Unlocked { session, .. } => rsx! {
                div {
                    class: "session-bar session-unlocked",
                    role: "region",
                    "aria-label": "Learner session",
                    style: "display: flex; align-items: center; gap: 12px; flex-wrap: wrap; padding: 8px 16px; background: #FFF4D6; color: #072A40; border-bottom: 2px solid #B7791F;",
                    Picture { name: session.avatar.clone() }
                    span { style: "font-weight: 600;", "Guardian features are on" }
                    span { class: "session-time", role: "timer", "{session.nickname}: {session::time_left(session.ends_at, clock())}" }
                    div { style: "flex: 1;" }
                    button { r#type: "button", style: QUIET_BUTTON_STYLE, onclick: lock, "Lock and hand back" }
                    button { r#type: "button", style: BUTTON_STYLE, onclick: end_now, "End session now" }
                }
            },
        }
    }
}

/// What the header shows while a learner practices (decision 0007 item
/// 5): the time left and the Grown-up button, which signs a guardian in
/// again. The chip beside it names the learner.
#[component]
pub fn LearnerHeader() -> Element {
    let state = use_context::<SessionState>();
    let Phase::Locked { session, .. } = (state.phase)() else {
        return rsx! {};
    };
    let left = session::time_left(session.ends_at, (state.clock)());
    rsx! {
        div {
            class: "learner-header",
            role: "region",
            "aria-label": "Learner session",
            style: "display: flex; align-items: center; gap: 10px; color: white;",
            span { class: "session-time", role: "timer", style: "font-weight: 600; white-space: nowrap;", "{left}" }
            button {
                r#type: "button",
                class: "grown-up",
                style: "background: white; color: #0E7A80; border: none; padding: 6px 12px; border-radius: 8px; font-size: 0.95rem; font-weight: 600; cursor: pointer; white-space: nowrap;",
                onclick: move |_| guardian_sign_in(state.problem),
                "Grown-up"
            }
        }
    }
}

/// A learner's picture, drawn from its name: one of the animals in the
/// jimhillr icon set (`sparkhill_tracing::avatars`), `size` pixels square
/// (`.learner-picture` in `public/assets/app.css`). It is an image named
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
            class: "learner-picture",
            style: "width: {size}px; height: {size}px;",
            dangerous_inner_html: svg(picture.icon, label),
        }
    }
}
