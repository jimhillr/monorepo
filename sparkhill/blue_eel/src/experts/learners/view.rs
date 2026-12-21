//! The Learners page: loads the learners who share with the signed-in
//! expert, one learner's drawings when asked, and hides a learner from
//! the expert's list when they confirm. [`LearnersList`] only
//! renders what it is given, so the SSR tests check it natively.

use dioxus::prelude::*;

use super::client;
use super::drawing::drawing;
use super::held::HeldGrants;
use super::wire::{
    LEARNERS_PATH, Learner, LearnersAction, LearnersPage, SharedTracing, TracingsPage,
};
use crate::experts::feedback::date;

/// The page, for the expert with `token`.
#[component]
pub fn LearnersView(token: String) -> Element {
    let loader = token.clone();
    let page = use_resource(move || {
        let token = loader.clone();
        async move {
            client::call::<LearnersPage>(&crate::experts::api_url(LEARNERS_PATH), &token, None)
                .await
        }
    });
    let drawings = use_signal(|| None::<Result<TracingsPage, String>>);
    // The list as the Worker answered a hide, and why a hide failed.
    let after_hide = use_signal(|| None::<LearnersPage>);
    let hide_error = use_signal(|| None::<String>);
    let hider = token.clone();
    let on_hide = EventHandler::new(move |learner: String| {
        let token = hider.clone();
        let (mut after_hide, mut hide_error, mut drawings) = (after_hide, hide_error, drawings);
        spawn(async move {
            hide_error.set(None);
            let body = serde_json::to_string(&LearnersAction::Hide { learner }).ok();
            match client::call::<LearnersPage>(
                &crate::experts::api_url(LEARNERS_PATH),
                &token,
                body,
            )
            .await
            {
                Ok(page) => {
                    drawings.set(None);
                    after_hide.set(Some(page));
                }
                Err(error) => hide_error.set(Some(error)),
            }
        });
    });
    let held_token = token.clone();
    let grants_on = use_signal(|| false);
    let on_show = EventHandler::new(move |learner: String| {
        let token = token.clone();
        let mut drawings = drawings;
        spawn(async move {
            drawings.set(None);
            let body = serde_json::to_string(&LearnersAction::Tracings { learner }).ok();
            drawings.set(Some(
                client::call::<TracingsPage>(&crate::experts::api_url(LEARNERS_PATH), &token, body)
                    .await,
            ));
        });
    });
    let loaded = after_hide().map(Ok).or_else(|| page.read().clone());
    // The heading stays while the list loads or fails, so the view always
    // has its one h1, named as the left bar names it.
    rsx! {
        section { class: "learners", "aria-labelledby": "learners-title",
            h1 { id: "learners-title", "Learners shared with me" }
            HeldGrants { token: held_token, on: grants_on }
            match loaded {
                None => rsx! { p { class: "learners-quiet", role: "status", "Loading the learners…" } },
                Some(Err(error)) => rsx! { p { class: "learners-failed", role: "alert", "{error}" } },
                Some(Ok(page)) => rsx! {
                    LearnersList { page, drawings: drawings(), hide_error: hide_error(), on_show, on_hide, grants_on: grants_on() }
                },
            }
        }
    }
}

/// The learners in `page`, under [`LearnersView`]'s heading, and the
/// drawings of the one the expert opened.
/// `hide_error` says why the last hide failed.
#[component]
pub fn LearnersList(
    page: LearnersPage,
    drawings: Option<Result<TracingsPage, String>>,
    hide_error: Option<String>,
    on_show: EventHandler<String>,
    on_hide: EventHandler<String>,
    #[props(default)] grants_on: bool,
) -> Element {
    rsx! {
        p { class: "manage-lead",
            "Learners whose parent, guardian or teacher shared their practice with you. Each is a code, never a name. They chose to share from Blue Eel's settings, under Share with an expert, by typing the email you sign in with, and they can stop at any time."
        }
        if let Some(error) = hide_error {
            p { class: "learners-failed", role: "alert", "{error}" }
        }
        // With grants on, the follow link above says how a learner comes.
        if page.learners.is_empty() && !grants_on {
            p { class: "learners-quiet",
                "No learner shares with you yet. Ask the learner's grown-up to open Blue Eel's settings, choose Share with an expert and type the email you sign in with."
            }
        }
        for learner in page.learners {
            LearnerCard {
                key: "{learner.id}",
                open: drawings.clone().filter(|d| d.as_ref().map_or(true, |p| p.learner == learner.id)),
                learner,
                on_show,
                on_hide,
            }
        }
    }
}

#[component]
fn LearnerCard(
    learner: Learner,
    open: Option<Result<TracingsPage, String>>,
    on_show: EventHandler<String>,
    on_hide: EventHandler<String>,
) -> Element {
    let id = learner.id.clone();
    let hidden_id = learner.id.clone();
    let has_letters = !learner.letters.is_empty();
    let mut confirming = use_signal(|| false);
    rsx! {
        article { class: "manage-card learner-card",
            h2 { "Learner {learner.code}" }
            p { class: "manage-note", "Shared with you on {date::day(learner.granted_at)}." }
            if learner.letters.is_empty() {
                p { class: "learners-quiet", "Nothing practiced since they shared." }
            } else {
                table { class: "learner-letters",
                    thead {
                        tr {
                            th { scope: "col", "Letter or word" }
                            th { scope: "col", "Tries" }
                            th { scope: "col", "Passed" }
                            th { scope: "col", "Last practiced" }
                        }
                    }
                    tbody {
                        for row in learner.letters {
                            tr { key: "{row.expression}",
                                th { scope: "row", "{row.expression}" }
                                td { "{row.tries}" }
                                td { "{row.passes}" }
                                td { "{date::day(row.last_at)}" }
                            }
                        }
                    }
                }
            }
            if confirming() {
                div { class: "learner-hide", role: "group", "aria-label": "Hide learner {learner.code}",
                    p { class: "manage-note",
                        "Hide learner {learner.code}? They leave your list and stop sharing with you. If you are the only expert they share with, what they shared is deleted. Their grown-up can share with you again later."
                    }
                    button {
                        class: "manage-button",
                        onclick: move |_| {
                            confirming.set(false);
                            on_hide.call(hidden_id.clone());
                        },
                        "Yes, hide"
                    }
                    button { class: "manage-link-button", onclick: move |_| confirming.set(false), "Cancel" }
                }
            } else {
                div { class: "learner-hide",
                    if has_letters {
                        button {
                            class: "manage-button",
                            onclick: move |_| on_show.call(id.clone()),
                            "Show drawings"
                        }
                    }
                    button {
                        class: "manage-link-button",
                        onclick: move |_| confirming.set(true),
                        "Hide this learner"
                    }
                }
            }
            match open {
                None => rsx! {},
                Some(Err(error)) => rsx! { p { class: "learners-failed", role: "alert", "{error}" } },
                Some(Ok(page)) => rsx! {
                    ul { class: "learner-drawings",
                        for (i, tracing) in page.tracings.into_iter().enumerate() {
                            DrawingView { key: "{i}", tracing }
                        }
                    }
                },
            }
        }
    }
}

#[component]
fn DrawingView(tracing: SharedTracing) -> Element {
    let d = drawing(&tracing.recording);
    let verdict = if tracing.passed {
        "passed"
    } else {
        "not passed"
    };
    rsx! {
        li { class: "learner-drawing",
            svg {
                xmlns: "http://www.w3.org/2000/svg",
                view_box: "{d.view_box}",
                role: "img",
                "aria-label": "{tracing.expression}, {verdict}",
                for (i, y) in d.lines.iter().enumerate() {
                    line {
                        key: "l{i}",
                        x1: "{d.x_from}", x2: "{d.x_to}", y1: "{y}", y2: "{y}",
                        class: "learner-guide",
                    }
                }
                for (i, points) in d.strokes.iter().enumerate() {
                    polyline { key: "s{i}", points: "{points}", class: "learner-stroke" }
                }
            }
            p { class: "manage-note",
                "{tracing.expression} · {verdict} · {date::day(tracing.at)} · {tracing.lettering}"
            }
        }
    }
}
