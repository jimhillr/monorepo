//! The Flags page, the Personas page and the persona switcher
//! ([decision 0007](../../../docs/decisions/0007-per-user-flags-and-personas.md)
//! items 1 and 5), the same way as People and access: a component that
//! loads and sends (`FlagsAdmin`, `PersonasAdmin`, `PersonaSwitcher`) and
//! a view with no I/O for each, tested with server-side rendering.
//!
//! The banner shown on every page while a persona is on is
//! `design_system_dioxus::PersonaBanner`, fed with
//! [`banner_text`](crate::wire::flags::banner_text) and [`stop_persona`].

use dioxus::prelude::*;

use super::{ACCESS_CSS, Notice, client};
use crate::wire::day;
use crate::wire::flags::{
    ActiveView, FLAGS_TITLE, FlagAction, FlagView, FlagsPage, PERSONAS_TITLE, PersonOption,
    PersonaAction, PersonaView, PersonasPage, StateView, clock, ends_text, parse_day,
};

const FLAGS_FORBIDDEN: &str = "Only the admin can see and change flags.";
const PERSONAS_FORBIDDEN: &str = "Only the admin and testers can use personas.";
const NEEDS_WHY: &str = "Say why, for the history.";

/// Turns the caller's own persona off: the banner's **Stop**. `url` is
/// [`PERSONAS_PATH`](crate::wire::flags::PERSONAS_PATH) on the app's own
/// origin.
///
/// # Errors
///
/// A sentence for the person when it couldn't.
pub async fn stop_persona(url: &str, token: &str) -> Result<PersonasPage, String> {
    client::call_json(url, token, Some(&PersonaAction::Stop), PERSONAS_FORBIDDEN).await
}

/// The Flags page, wired to the app's Worker: `url` is
/// [`FLAGS_PATH`](crate::wire::flags::FLAGS_PATH) on the app's own origin.
/// Mount it only for the admin; the Worker refuses everyone else anyway.
#[component]
pub fn FlagsAdmin(url: String, token: String) -> Element {
    let mut page = use_signal(|| None::<Result<FlagsPage, String>>);
    let mut busy = use_signal(|| false);
    let mut notice = use_signal(|| None::<Notice>);

    let (load_url, load_token) = (url.clone(), token.clone());
    use_future(move || {
        let (url, token) = (load_url.clone(), load_token.clone());
        async move {
            let loaded =
                client::call_json::<_, FlagAction>(&url, &token, None, FLAGS_FORBIDDEN).await;
            page.set(Some(loaded));
        }
    });

    let on_action = move |action: FlagAction| {
        let (url, token) = (url.clone(), token.clone());
        spawn(async move {
            busy.set(true);
            match client::call_json(&url, &token, Some(&action), FLAGS_FORBIDDEN).await {
                Ok(after) => {
                    page.set(Some(Ok(after)));
                    notice.set(Some(Notice::Done(
                        "Saved. It works the next time they load a page.".to_owned(),
                    )));
                }
                Err(error) => notice.set(Some(Notice::Failed(error))),
            }
            busy.set(false);
        });
    };

    rsx! {
        document::Link { rel: "stylesheet", href: ACCESS_CSS }
        match page() {
            None => rsx! {
                section { class: "access",
                    h1 { {FLAGS_TITLE} }
                    p { class: "access-loading", role: "status", "Loading the flags…" }
                }
            },
            Some(Err(error)) => rsx! {
                section { class: "access",
                    h1 { {FLAGS_TITLE} }
                    p { class: "access-notice access-failed", role: "alert", "{error}" }
                }
            },
            Some(Ok(page)) => rsx! { FlagsView { page, busy: busy(), notice: notice(), on_action } },
        }
    }
}

/// The Flags page for `page`, with no I/O.
#[component]
pub fn FlagsView(
    page: FlagsPage,
    busy: bool,
    notice: Option<Notice>,
    on_action: EventHandler<FlagAction>,
) -> Element {
    rsx! {
        section { class: "access access-flags", aria_busy: if busy { "true" } else { "false" },
            h1 { {FLAGS_TITLE} }
            p { class: "access-intro",
                "Switches that change how the app looks and behaves, never what anyone may do. Set one for everyone, or give one person their own choice, which wins over everyone's."
            }
            NoticeLine { notice }
            if page.flags.is_empty() {
                p { class: "access-empty", "This app has no flags yet." }
            }
            for flag in page.flags.iter().cloned() {
                FlagCard { key: "{flag.key}", flag, people: page.people.clone(), busy, on_action }
            }
            h2 { "History" }
            if page.history.is_empty() {
                p { class: "access-empty", "No changes yet." }
            } else {
                ol { class: "access-history",
                    for line in page.history.iter() {
                        li { key: "{line.id}",
                            time { "{day(line.at)}" }
                            " "
                            span { "{line.text}" }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn NoticeLine(notice: Option<Notice>) -> Element {
    match notice {
        Some(Notice::Done(text)) => {
            rsx! { p { class: "access-notice access-done", role: "status", "{text}" } }
        }
        Some(Notice::Failed(text)) => {
            rsx! { p { class: "access-notice access-failed", role: "alert", "{text}" } }
        }
        None => rsx! {},
    }
}

#[component]
fn FlagCard(
    flag: FlagView,
    people: Vec<PersonOption>,
    busy: bool,
    on_action: EventHandler<FlagAction>,
) -> Element {
    let mut why = use_signal(String::new);
    let mut state = use_signal(|| flag.state);
    let mut person = use_signal(|| people.first().map_or_default(|p| p.sub.clone()));
    let other = flag
        .choices
        .iter()
        .find(|c| **c != flag.default)
        .cloned()
        .unwrap_or_default();
    let mut choice = use_signal(|| other);
    let mut ends = use_signal(String::new);
    let mut missing = use_signal(|| false);

    let key = flag.key.clone();
    let mut need_why = move || {
        let w = why().trim().to_owned();
        missing.set(w.is_empty());
        (!w.is_empty()).then_some(w)
    };
    let (k1, k2, k3) = (key.clone(), key.clone(), key.clone());
    let save_state = move |_| {
        if let Some(why) = need_why() {
            on_action.call(FlagAction::SetState {
                flag: k1.clone(),
                state: state(),
                why,
            });
        }
    };
    let give = move |_| {
        if let Some(why) = need_why() {
            on_action.call(FlagAction::SetFor {
                sub: person(),
                flag: k2.clone(),
                choice: choice(),
                why,
                ends_at: parse_day(&ends()),
            });
        }
    };
    let why_label = format!("Why, for the {key} flag");
    rsx! {
        article { class: "access-flag",
            h2 { "{flag.description}" }
            p { class: "access-note", "Flag " code { "{flag.key}" } ". Choices: {flag.choices.join(\", \")}; everyone gets {flag.default} unless it is on." }
            if let Some(until) = &flag.people_only {
                p { class: "access-note", "It can't be on for everyone until {until}. Turn it on for chosen people below to preview it." }
            }
            label { class: "access-field",
                span { "{why_label}" }
                input {
                    r#type: "text",
                    value: "{why}",
                    required: true,
                    aria_invalid: if missing() { "true" } else { "false" },
                    disabled: busy,
                    oninput: move |e| why.set(e.value()),
                }
            }
            if missing() {
                p { class: "access-notice access-failed", role: "alert", {NEEDS_WHY} }
            }
            div { class: "access-row",
                span { class: "access-who", "For everyone" }
                select {
                    aria_label: "State of the {flag.key} flag for everyone",
                    disabled: busy,
                    onchange: move |e| {
                        if let Some(s) = StateView::parse(&e.value()) {
                            state.set(s);
                        }
                    },
                    for s in StateView::ALL.into_iter().filter(|s| *s != StateView::On || flag.people_only.is_none()) {
                        option { value: "{s.as_str()}", selected: s == state(), "{s.label()}" }
                    }
                }
                button { class: "access-approve", disabled: busy, onclick: save_state, "Save" }
            }
            h3 { "People with their own choice" }
            if flag.people.is_empty() {
                p { class: "access-empty", "Nobody has their own choice." }
            } else {
                ul { class: "access-list",
                    for setting in flag.people.iter().cloned() {
                        li { key: "{setting.sub}", class: "access-row",
                            span { class: "access-who", "{setting.who}" }
                            span { class: "access-level", "{setting.choice}, {ends_text(setting.ends_at)}" }
                            span { class: "access-note", "{setting.why}" }
                            button {
                                class: "access-remove",
                                disabled: busy,
                                onclick: {
                                    let (flag, sub) = (k3.clone(), setting.sub.clone());
                                    move |_| {
                                        if let Some(why) = need_why() {
                                            on_action.call(FlagAction::ClearFor { sub: sub.clone(), flag: flag.clone(), why });
                                        }
                                    }
                                },
                                "Clear"
                            }
                        }
                    }
                }
            }
            div { class: "access-row",
                select {
                    aria_label: "Person for the {flag.key} flag",
                    disabled: busy || people.is_empty(),
                    onchange: move |e| person.set(e.value()),
                    for p in people.iter() {
                        option { value: "{p.sub}", selected: p.sub == person(), "{p.who}" }
                    }
                }
                select {
                    aria_label: "Their choice for the {flag.key} flag",
                    disabled: busy,
                    onchange: move |e| choice.set(e.value()),
                    for c in flag.choices.iter() {
                        option { value: "{c}", selected: *c == choice(), "{c}" }
                    }
                }
                label { class: "access-field",
                    span { "Until (optional)" }
                    input { r#type: "date", value: "{ends}", disabled: busy, oninput: move |e| ends.set(e.value()) }
                }
                button { class: "access-approve", disabled: busy || people.is_empty(), onclick: give, "Give them this choice" }
            }
        }
    }
}

/// The Personas page, wired to the app's Worker: `url` is
/// [`PERSONAS_PATH`](crate::wire::flags::PERSONAS_PATH). Mount it for the
/// admin and testers.
#[component]
pub fn PersonasAdmin(
    url: String,
    token: String,
    /// Called with the page after each start or stop, so an app that keeps
    /// who is signed in in memory can read it again instead of reloading.
    #[props(default)]
    on_change: Option<EventHandler<PersonasPage>>,
) -> Element {
    let (page, busy, notice, on_action) = use_personas(url, token, on_change);
    rsx! {
        document::Link { rel: "stylesheet", href: ACCESS_CSS }
        match page() {
            None => rsx! {
                section { class: "access",
                    h1 { {PERSONAS_TITLE} }
                    p { class: "access-loading", role: "status", "Loading the personas…" }
                }
            },
            Some(Err(error)) => rsx! {
                section { class: "access",
                    h1 { {PERSONAS_TITLE} }
                    p { class: "access-notice access-failed", role: "alert", "{error}" }
                }
            },
            Some(Ok(page)) => rsx! { PersonasView { page, busy: busy(), notice: notice(), on_action } },
        }
    }
}

type PersonasState = (
    Signal<Option<Result<PersonasPage, String>>>,
    Signal<bool>,
    Signal<Option<Notice>>,
    Callback<PersonaAction>,
);

fn use_personas(
    url: String,
    token: String,
    on_change: Option<EventHandler<PersonasPage>>,
) -> PersonasState {
    let mut page = use_signal(|| None::<Result<PersonasPage, String>>);
    let mut busy = use_signal(|| false);
    let mut notice = use_signal(|| None::<Notice>);

    let (load_url, load_token) = (url.clone(), token.clone());
    use_future(move || {
        let (url, token) = (load_url.clone(), load_token.clone());
        async move {
            let loaded =
                client::call_json::<_, PersonaAction>(&url, &token, None, PERSONAS_FORBIDDEN).await;
            page.set(Some(loaded));
        }
    });

    let on_action = use_callback(move |action: PersonaAction| {
        let (url, token) = (url.clone(), token.clone());
        spawn(async move {
            busy.set(true);
            match client::call_json::<PersonasPage, _>(
                &url,
                &token,
                Some(&action),
                PERSONAS_FORBIDDEN,
            )
            .await
            {
                Ok(after) => {
                    let text = match &after.active {
                        Some(a) if on_change.is_some() => {
                            format!("You're seeing the app as {}.", a.name)
                        }
                        Some(a) => format!(
                            "You're seeing the app as {}. Reload any open page to see it.",
                            a.name
                        ),
                        None => "Stopped. You're seeing the app as yourself again.".to_owned(),
                    };
                    page.set(Some(Ok(after.clone())));
                    notice.set(Some(Notice::Done(text)));
                    if let Some(on_change) = on_change {
                        on_change.call(after);
                    }
                }
                Err(error) => notice.set(Some(Notice::Failed(error))),
            }
            busy.set(false);
        });
    });
    (page, busy, notice, on_action)
}

/// The Personas page for `page`, with no I/O.
#[component]
pub fn PersonasView(
    page: PersonasPage,
    busy: bool,
    notice: Option<Notice>,
    on_action: EventHandler<PersonaAction>,
) -> Element {
    let one_sample = one_sample(&page.personas).map(str::to_owned);
    rsx! {
        section { class: "access access-personas", aria_busy: if busy { "true" } else { "false" },
            h1 { {PERSONAS_TITLE} }
            p { class: "access-intro",
                "See the app as someone else would, on your own account only. A persona lasts 8 hours or until you stop it, never gives you more access than you have, and uses sample data for roles you don't hold, so nobody's real data is touched."
            }
            NoticeLine { notice }
            if let Some(active) = page.active.clone() {
                ActiveLine { active, busy, on_action }
            }
            if page.personas.is_empty() {
                p { class: "access-empty", "This app has no personas yet." }
            }
            if let Some(sample) = &one_sample {
                p { class: "access-note", "On sample data: {sample}" }
            }
            ul { class: "access-list",
                for persona in page.personas.iter().cloned() {
                    li { key: "{persona.key}", class: "access-row access-persona",
                        span { class: "access-who", "{persona.name}" }
                        span { class: "access-note", "{persona.description}" }
                        if let Some(level) = persona.level.clone() {
                            span { class: "access-level", "Sees what a {level} sees" }
                        }
                        if let Some(sample) = persona.sample.clone().filter(|_| one_sample.is_none()) {
                            span { class: "access-level", "On sample data: {sample}" }
                        }
                        if page.active.as_ref().is_some_and(|a| a.key == persona.key) {
                            span { class: "access-level", "On now" }
                        } else {
                            button {
                                class: "access-approve",
                                disabled: busy,
                                onclick: {
                                    let key = persona.key.clone();
                                    move |_| on_action.call(PersonaAction::Start { persona: key.clone() })
                                },
                                "See the app as {persona.name}"
                            }
                        }
                    }
                }
            }
        }
    }
}

/// The sample data every one of `personas` runs on, when it is the same for
/// all of them, so the page says it once and not under each.
fn one_sample(personas: &[PersonaView]) -> Option<&str> {
    let (first, rest) = personas.split_first()?;
    let same = !rest.is_empty() && rest.iter().all(|p| p.sample == first.sample);
    first.sample.as_deref().filter(|_| same)
}

#[component]
fn ActiveLine(active: ActiveView, busy: bool, on_action: EventHandler<PersonaAction>) -> Element {
    rsx! {
        p { class: "access-notice access-waiting", role: "status",
            "You're seeing the app as {active.name} until {clock(active.expires_at)} UTC. "
            button { disabled: busy, onclick: move |_| on_action.call(PersonaAction::Stop), "Stop" }
        }
    }
}

/// The switcher for the account menu of the app itself, wired to its
/// Worker. Mount it only for the admin and testers (the Worker refuses
/// everyone else, and then it shows nothing).
#[component]
pub fn PersonaSwitcher(
    url: String,
    token: String,
    /// As [`PersonasAdmin`]'s.
    #[props(default)]
    on_change: Option<EventHandler<PersonasPage>>,
) -> Element {
    let (page, busy, _notice, on_action) = use_personas(url, token, on_change);
    rsx! {
        if let Some(Ok(page)) = page() {
            PersonaSwitcherView { page, busy: busy(), on_action }
        }
    }
}

/// The switcher for `page`, with no I/O: while a persona is on, its name
/// and **Stop**; otherwise a picker and **View as**.
#[component]
pub fn PersonaSwitcherView(
    page: PersonasPage,
    busy: bool,
    on_action: EventHandler<PersonaAction>,
) -> Element {
    let first = page.personas.first().map_or_default(|p| p.key.clone());
    let mut chosen = use_signal(|| first);
    rsx! {
        document::Link { rel: "stylesheet", href: ACCESS_CSS }
        div { class: "access access-switcher",
            match page.active.clone() {
                Some(active) => rsx! {
                    span { "Viewing as {active.name}" }
                    button { disabled: busy, onclick: move |_| on_action.call(PersonaAction::Stop), "Stop" }
                },
                None if page.personas.is_empty() => rsx! {},
                None => rsx! {
                    select {
                        aria_label: "Persona to view the app as",
                        disabled: busy,
                        onchange: move |e| chosen.set(e.value()),
                        for p in page.personas.iter() {
                            option { value: "{p.key}", selected: p.key == chosen(), "{p.name}" }
                        }
                    }
                    button {
                        disabled: busy,
                        onclick: move |_| on_action.call(PersonaAction::Start { persona: chosen() }),
                        "View as"
                    }
                },
            }
        }
    }
}

#[cfg(test)]
pub(super) mod tests;
