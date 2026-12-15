//! The learner session's screens (`learner_session.rs`, sparkhill decision
//! 0006 item 4): the bar under the header while a session runs, the
//! picker a guardian sees once signed in, and the Guardian sign-in in the
//! settings panel. Off unless [`learner_session::available`].

use crate::components::focus_trap;
use crate::components::my_learners::MyLearners;
use crate::learner_session::{self as session, Answer, Boot, Learner, Next, Page, Phase, Session};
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
}

impl SessionState {
    /// A fresh state, before [`SessionBar`] has read the device.
    #[must_use]
    pub fn new() -> SessionState {
        SessionState {
            phase: Signal::new(Phase::Off),
            available: Signal::new(false),
            problem: Signal::new(None),
        }
    }
}

impl Default for SessionState {
    fn default() -> Self {
        Self::new()
    }
}

async fn now() -> u64 {
    eval(session::NOW_JS)
        .join::<String>()
        .await
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(0)
}

async fn call(token: &str, action: Option<&str>) -> Answer {
    Answer::parse(
        &eval(&session::call_js(token, action))
            .join::<String>()
            .await
            .unwrap_or_default(),
    )
}

/// Forgets the session and the token and signs out at Auth0. `early`
/// tells the Worker first, with the token, if there still is one.
async fn finish(mut state: SessionState, early: Option<(String, String)>) {
    if let Some((token, learner)) = early {
        let _ = call(&token, Some(&session::end_action(&learner))).await;
    }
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
                Some(page) => state.phase.set(Phase::Choosing { token, page }),
                None => state
                    .problem
                    .set(Some(session::problem(answer.status, &answer.body))),
            }
        }
        Next::Expert { token, who } => {
            let who = crate::experts::access::SignedIn::from_who(who, token);
            let access = crate::experts::ask_server(who).await;
            if let Some(mut experts) = experts {
                experts.access.set(Some(access));
            }
            if let Some(nav) = nav {
                nav.push(crate::Route::Experts {});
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

/// The bar under the header while a session runs, and the picker once a
/// guardian has signed in. Reads the device when the app opens, and ends
/// the session on time.
#[component]
pub fn SessionBar() -> Element {
    let state = use_context::<SessionState>();
    let mut phase = state.phase;
    let mut problem = state.problem;
    let mut clock = use_signal(|| 0_u64);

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
    let guardian = move |_| {
        problem.set(None);
        spawn(async move {
            let _ = eval(&session::sign_in_js(session::Purpose::Guardian))
                .join::<String>()
                .await;
        });
    };

    rsx! {
        match phase() {
            Phase::Off => rsx! {
                if let Some(words) = problem() {
                    p { class: "session-problem", role: "status", style: "margin: 8px 16px 0; color: #9B1C1C;", "{words}" }
                }
            },
            Phase::Choosing { token, page } => rsx! {
                Picker { token, page }
            },
            Phase::Locked { session, .. } => rsx! {
                div {
                    class: "session-bar",
                    role: "region",
                    "aria-label": "Learner session",
                    style: "display: flex; align-items: center; gap: 12px; flex-wrap: wrap; padding: 8px 16px; background: #E6F4F5; color: #072A40; border-bottom: 2px solid #0E7A80;",
                    Picture { name: session.avatar.clone() }
                    span { style: "font-weight: 600;", "{session.nickname} is practicing" }
                    span { class: "session-time", role: "timer", "{session::time_left(session.ends_at, clock())}" }
                    div { style: "flex: 1;" }
                    button { r#type: "button", style: QUIET_BUTTON_STYLE, onclick: guardian, "Guardian" }
                    if let Some(words) = problem() {
                        p { class: "session-problem", role: "status", style: "flex-basis: 100%; margin: 0; color: #9B1C1C;", "{words}" }
                    }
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

/// A learner's picture, drawn from its name.
#[component]
fn Picture(name: String) -> Element {
    let picture = avatar(&name);
    let emoji = picture.map_or("", |a| a.emoji);
    let label = picture.map_or("", |a| a.label);
    rsx! {
        span { class: "session-avatar", role: "img", "aria-label": "{label}", style: "font-size: 1.6rem; line-height: 1;", "{emoji}" }
    }
}

/// What a guardian sees right after signing in: how long, then the
/// learner taps their picture.
#[component]
fn Picker(token: String, page: Page) -> Element {
    let state = use_context::<SessionState>();
    let mut phase = state.phase;
    let mut problem = state.problem;
    // Practice open behind the picker starts again under the learner who
    // taps their picture (progress kept per learner, `settings::learner`).
    let saves = try_use_context::<crate::SettingsSaved>().map(|s| s.0);
    let default = page
        .lengths
        .iter()
        .copied()
        .find(|&m| m >= 30)
        .or_else(|| page.lengths.last().copied())
        .unwrap_or(30);
    let mut minutes = use_signal(|| default);
    let mut busy = use_signal(|| false);
    // Guardian mode's My learners (decision 0006 item 13), in place of
    // the picker until the guardian goes back.
    let mut managing = use_signal(|| false);

    let starting = token.clone();
    let start = move |learner: Learner| {
        let token = starting.clone();
        spawn(async move {
            busy.set(true);
            let answer = call(&token, Some(&session::start_action(&learner.id, minutes()))).await;
            busy.set(false);
            let Some(ends_at) =
                session::started_until(&answer.body).filter(|_| answer.status == 200)
            else {
                problem.set(Some(session::problem(answer.status, &answer.body)));
                return;
            };
            let running = Session {
                learner: learner.id,
                nickname: learner.nickname,
                avatar: learner.avatar,
                ends_at,
            };
            let _ = eval(&session::save_js(&running)).join::<String>().await;
            if let Some(mut saves) = saves {
                saves += 1;
            }
            problem.set(None);
            phase.set(Phase::Locked {
                session: running,
                token: Some(token),
            });
        });
    };
    let cancel = move || {
        spawn(async move { finish(state, None).await });
    };
    // Back from My learners: read the learners again, since the guardian
    // may have added one.
    let reading = token.clone();
    let back = move |_| {
        let token = reading.clone();
        spawn(async move {
            let answer = call(&token, None).await;
            match session::page(&answer.body).filter(|_| answer.status == 200) {
                Some(page) => phase.set(Phase::Choosing { token, page }),
                None => problem.set(Some(session::problem(answer.status, &answer.body))),
            }
            managing.set(false);
        });
    };

    rsx! {
        div {
            class: "drawer-backdrop",
            style: "position: fixed; inset: 0; background: rgba(7, 42, 64, 0.35); z-index: 10;",
        }
        div {
            role: "dialog",
            aria_modal: "true",
            aria_label: "Start a learner session",
            "data-trap": "session",
            class: "session-picker",
            tabindex: "-1",
            onmounted: move |e| async move {
                let _ = e.set_focus(true).await;
            },
            onkeydown: move |e| focus_trap::on_key(&e, "session", cancel),
            style: "position: fixed; top: 50%; left: 50%; transform: translate(-50%, -50%); width: 520px; max-width: 92vw; max-height: 90vh; overflow-y: auto; background: #F9F7F0; border-radius: 12px; box-shadow: 0 4px 24px rgba(0,0,0,0.25); z-index: 20; padding: 18px; box-sizing: border-box; display: flex; flex-direction: column; gap: 16px; color: #072A40;",
            h2 { style: "margin: 0; color: #0E7A80;", if managing() { "Guardian mode" } else { "Start a learner session" } }
            if managing() {
                MyLearners { token: token.clone() }
                button { r#type: "button", style: BUTTON_STYLE, onclick: back, "Back to start a session" }
            } else {
            fieldset {
                style: "border: none; margin: 0; padding: 0; display: flex; flex-wrap: wrap; gap: 8px;",
                legend { style: "font-weight: 600; margin-bottom: 8px;", "How long?" }
                for m in page.lengths.clone() {
                    label {
                        key: "{m}",
                        style: "display: flex; align-items: center; gap: 6px; padding: 8px 12px; border: 2px solid #178CA4; border-radius: 8px; background: white;",
                        input {
                            r#type: "radio",
                            name: "minutes",
                            value: "{m}",
                            checked: minutes() == m,
                            onchange: move |_| minutes.set(m),
                        }
                        "{m} minutes"
                    }
                }
            }
            if page.learners.is_empty() {
                p { style: "margin: 0;",
                    "You haven't added any learners yet. Add them under My learners."
                }
            } else {
                p { style: "margin: 0;",
                    "Hand the tablet to your learner and have them tap their picture. Until the time is up, only practice is open, and Blue Eel signs you out at the end."
                }
                div {
                    class: "session-learners",
                    style: "display: flex; flex-wrap: wrap; gap: 12px;",
                    for learner in page.learners.clone() {
                        button {
                            key: "{learner.id}",
                            r#type: "button",
                            class: "session-learner",
                            disabled: busy(),
                            style: "display: flex; flex-direction: column; align-items: center; gap: 4px; min-width: 96px; padding: 12px; border: 2px solid #178CA4; border-radius: 12px; background: white; font-size: 1rem; cursor: pointer;",
                            onclick: {
                                let learner = learner.clone();
                                let start = start.clone();
                                move |_| start(learner.clone())
                            },
                            Picture { name: learner.avatar.clone() }
                            span { "{learner.nickname}" }
                        }
                    }
                }
            }
            button { r#type: "button", style: QUIET_BUTTON_STYLE, onclick: move |_| managing.set(true), "My learners" }
            }
            if let Some(words) = problem() {
                p { class: "session-problem", role: "status", style: "margin: 0; color: #9B1C1C;", "{words}" }
            }
            p { style: "margin: 0; font-size: 0.9rem;",
                a { href: "/privacy", target: "_blank", rel: "noopener", "What Blue Eel keeps (privacy)" }
            }
            button { r#type: "button", style: QUIET_BUTTON_STYLE, onclick: move |_| cancel(), "Cancel and sign out" }
        }
    }
}

/// The Guardian sign-in, at the foot of the settings panel, when it is
/// offered and no session runs.
#[component]
pub fn GuardianSignIn() -> Element {
    let Some(state) = try_use_context::<SessionState>() else {
        return rsx! {};
    };
    if !(state.available)() || (state.phase)() != Phase::Off {
        return rsx! {};
    }
    rsx! {
        section {
            class: "guardian-sign-in",
            "aria-label": "Learner session",
            style: "border: 2px solid #0E7A80; border-radius: 8px; padding: 10px 12px 12px; margin-top: 18px; display: flex; flex-direction: column; gap: 10px; color: #072A40;",
            h3 { style: "margin: 0; color: #0E7A80; font-size: 1.1rem;", "Learner session" }
            p { style: "margin: 0; font-size: 0.9rem;",
                "For a guardian: sign in with your jimhillr account to let one of your learners practice for a set time. Settings stay locked until you sign in again, and Blue Eel signs you out when the time is up."
            }
            button {
                r#type: "button",
                style: BUTTON_STYLE,
                onclick: move |_| {
                    spawn(async move {
                        let _ = eval(&session::sign_in_js(session::Purpose::Guardian)).join::<String>().await;
                    });
                },
                "Guardian sign-in"
            }
            p { style: "margin: 0; font-size: 0.9rem;",
                a { href: "/privacy", target: "_blank", rel: "noopener", "What Blue Eel keeps (privacy)" }
            }
        }
    }
}
