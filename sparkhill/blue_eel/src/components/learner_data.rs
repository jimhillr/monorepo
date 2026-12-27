//! The guardian's **Data** page in guardian mode (sparkhill decision 0006
//! items 7 and 13, rights phase 2): for each learner, everything Blue Eel
//! keeps, with no request to anyone. The guardian sees it, exports it as
//! a zip, corrects the nickname and picture, pauses their sessions,
//! deletes the learner, and exports or deletes their whole account. The
//! API Worker does every one of these and checks the guardian owns the
//! learner each time (`../blue_eel_manage_worker/src/guardians/rights.rs`).
//! [`DataPanel`] only renders what it is given, so the SSR tests check it
//! natively; [`LearnerData`] loads it and sends what the guardian does.

use crate::components::learner_session::{Picture, SessionState};
use crate::components::schools::letter_words;
use crate::forget;
use crate::guardian_mode::wire::{
    DataEvent, DataPage, ExportFile, GUARDIAN_PATH, GuardianAction, GuardianPage,
};
use crate::guardian_mode::{self};
use crate::learner_session::{Answer, Page, Phase, call_path_js};
use clear_tablet::ClearTablet;
use dioxus::document::eval;
use dioxus::prelude::*;
use sparkhill_tracing::avatars::AVATARS;

/// What an export says when the browser won't save the file.
pub(crate) const SAVE_FAILED: &str =
    "The file couldn't be saved on this device. Try another browser.";

/// `GET` (no `action`) or `POST` one to the Worker with `token`, read as `T`.
pub(crate) async fn send<T: serde::de::DeserializeOwned>(
    token: &str,
    action: Option<&GuardianAction>,
) -> Result<T, String> {
    let body = action.and_then(|a| serde_json::to_string(a).ok());
    let answer = Answer::parse(
        &eval(&call_path_js(GUARDIAN_PATH, token, body.as_deref()))
            .join::<String>()
            .await
            .unwrap_or_default(),
    );
    guardian_mode::read_as(answer.status, &answer.body)
}

/// Removes what this tablet keeps for the learners with `ids`, just
/// deleted. A session of theirs that is running here ends with them, and
/// the guardian or teacher stays signed in.
pub(crate) async fn clear_deleted(ids: &[String], session: Option<SessionState>) {
    let phase = session.map_or(Phase::Off, |s| (s.phase)());
    if let Some(js) = forget::deleted_js(ids, &phase) {
        let _ = eval(&js).join::<String>().await;
    }
    if let (true, Some(mut state), Some(token)) = (
        forget::runs_for(ids, &phase),
        session,
        phase.guardian_token(),
    ) {
        state.phase.set(Phase::Choosing {
            token: token.to_owned(),
            page: Page::default(),
        });
    }
}

/// The call that saves `file` as a download: the zip the Worker built,
/// from base64, through a short-lived object URL. Nothing is kept on the
/// device beyond the file the guardian saves.
#[must_use]
pub fn download_js(file: &ExportFile) -> String {
    crate::device::call(
        "file.saveBase64",
        (&file.file_name, &file.zip_base64, "application/zip"),
    )
}

/// `YYYY-MM-DD` for `seconds` since the Unix epoch, in UTC (Howard
/// Hinnant's `civil_from_days`).
#[must_use]
pub fn date(seconds: u64) -> String {
    let days = i64::try_from(seconds / 86_400).unwrap_or(0) + 719_468;
    let era = days.div_euclid(146_097);
    let doe = days.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!("{year:04}-{month:02}-{day:02}")
}

/// One history row in plain words: who did what.
#[must_use]
pub fn event_words(e: &DataEvent) -> String {
    let who = if e.who == "you" {
        "You"
    } else {
        e.who.as_str()
    };
    let what = match e.event.as_str() {
        "learner_created" => "added this learner".to_owned(),
        "invite_made" => "made an invitation for a second guardian".to_owned(),
        "guardian_added" => "joined as a second guardian".to_owned(),
        "learner_session_started" => "started a learner session".to_owned(),
        "learner_session_ended" => "ended a learner session early".to_owned(),
        "learner_corrected" => "corrected the nickname or picture".to_owned(),
        "learner_paused" => "paused this learner".to_owned(),
        "learner_resumed" => "resumed this learner".to_owned(),
        "exported" => "exported this learner's data".to_owned(),
        "guardian_left" => "stopped being a guardian".to_owned(),
        "grant_requested" => "asked to share this learner".to_owned(),
        "grant_link_made" => "made a link to share this learner".to_owned(),
        "grant_approved" => "shared this learner".to_owned(),
        "grant_accepted" => "accepted a share of this learner".to_owned(),
        "grant_declined" => "declined a request to share this learner".to_owned(),
        "grant_renewed" => "renewed a share of this learner".to_owned(),
        "grant_revoked" => "ended a share of this learner".to_owned(),
        "grant_expired" => "ended a share of this learner on its end date".to_owned(),
        "grant_request_dropped" => {
            "ended a request to share this learner that wasn't finished in time".to_owned()
        }
        "grant_opened" => "opened this learner's shared practice".to_owned(),
        "program_set" => "set this learner's program".to_owned(),
        "program_cleared" => "took this learner's program off".to_owned(),
        "grant_form_confirmed" => {
            "uploaded the signed consent form, and the share began".to_owned()
        }
        "school_learner_added" => "added this learner to a class at school".to_owned(),
        "claim_code_made" => "made a code for a guardian to claim this learner".to_owned(),
        "learner_claimed" => "claimed this learner".to_owned(),
        "school_session_started" => "started a session for this learner at school".to_owned(),
        "school_session_ended" => "ended a session at school early".to_owned(),
        "school_progress_opened" => "opened how this learner is doing in their class".to_owned(),
        "school_link_ended" => "ended the school's link to this learner".to_owned(),
        other => other.replace('_', " "),
    };
    let who = match who {
        "another guardian" => "Another guardian",
        "an expert or educator" => "An expert or educator",
        "their teacher" => "Their teacher",
        other => other,
    };
    format!("{} {who} {what}.", date(e.at))
}

/// A learner's program in plain words: its name, what it practices, and
/// who set it when.
#[must_use]
pub fn program_words(program: &crate::guardian_mode::wire::DataProgram) -> String {
    let technique = if program.technique.is_empty() {
        String::new()
    } else {
        format!(", with {}", program.technique)
    };
    format!(
        "Program: {} ({}{technique}), set by {} on {}.",
        program.name,
        program.practice.join(", "),
        program.set_by,
        date(program.set_at)
    )
}

/// What one share kept, in a sentence: whom for, how many letters and
/// words, how many drawings.
#[must_use]
pub fn practice_words(
    kept: &crate::guardian_mode::wire::DataPractice,
    grants: &[crate::guardian_mode::wire::DataGrant],
) -> String {
    let whom = grants.iter().find(|g| g.id == kept.grant).map_or_else(
        || "a share that has ended".to_owned(),
        |g| format!("the share with {}", g.email),
    );
    let letters = match kept.letters.len() {
        1 => "1 letter or word".to_owned(),
        n => format!("{n} letters and words"),
    };
    let drawings = match kept.drawings.len() {
        1 => "1 drawing".to_owned(),
        n => format!("{n} drawings"),
    };
    format!(
        "Practice kept for {whom} since it started: {letters} practiced, {drawings}. It is in the export, and goes when the share does."
    )
}

/// What the learner's school keeps, in plain words.
#[must_use]
pub fn school_words(school: &crate::guardian_mode::wire::DataSchool) -> String {
    let link = format!(
        "In a class at school since {}, until their teacher takes them out, deletes the class or ends the school there.",
        date(school.since)
    );
    if school.letters.is_empty() {
        return format!("{link} No practice at school yet.");
    }
    let letters: Vec<String> = school.letters.iter().map(letter_words).collect();
    format!(
        "{link} Their teachers see how they did at school, never a drawing: {}. It is in the export, and goes when that happens.",
        letters.join("; ")
    )
}

/// A kept consent form in plain words: which share, when, what kind of
/// file, and its fingerprint to check a copy against.
#[must_use]
pub fn form_words(form: &crate::guardian_mode::wire::DataForm) -> String {
    let kind = match form.content_type.as_str() {
        "application/pdf" => "a PDF",
        "image/jpeg" => "a JPEG photo",
        "image/png" => "a PNG photo",
        _ => "a file",
    };
    let kb = form.bytes.div_ceil(1000);
    let short: String = form.sha256.chars().take(12).collect();
    format!(
        "Signed consent form, uploaded {} by the expert or educator: {kind} of {kb} KB. Blue Eel keeps it only to show your consent. Fingerprint {short}….",
        date(form.confirmed_at)
    )
}

/// A grant's scopes in plain words: `progress, drawings`.
#[must_use]
pub fn scope_words(scopes: &[String]) -> String {
    scopes.join(", ")
}

/// The Data page for the guardian with `token`: loads their learners,
/// then the picked learner's data, and sends each action.
#[component]
pub fn LearnerData(token: String) -> Element {
    let mut page = use_signal(|| None::<Result<GuardianPage, String>>);
    let mut picked = use_signal(|| None::<String>);
    let mut data = use_signal(|| None::<DataPage>);
    let mut error = use_signal(|| None::<String>);
    let mut busy = use_signal(|| false);
    let mut saved = use_signal(|| None::<String>);
    let session = try_use_context::<SessionState>();
    let loading = token.clone();
    use_future(move || {
        let token = loading.clone();
        async move {
            let first = send::<GuardianPage>(&token, None).await;
            let first_learner = first
                .as_ref()
                .ok()
                .and_then(|p| p.learners.first())
                .map(|l| l.id.clone());
            page.set(Some(first));
            if let Some(id) = first_learner {
                picked.set(Some(id.clone()));
                match send::<DataPage>(&token, Some(&GuardianAction::Data { learner: id })).await {
                    Ok(d) => data.set(Some(d)),
                    Err(words) => error.set(Some(words)),
                }
            }
        }
    });
    let picking = token.clone();
    let on_pick = EventHandler::new(move |id: String| {
        let token = picking.clone();
        spawn(async move {
            busy.set(true);
            error.set(None);
            saved.set(None);
            picked.set(Some(id.clone()));
            data.set(None);
            match send::<DataPage>(&token, Some(&GuardianAction::Data { learner: id })).await {
                Ok(d) => data.set(Some(d)),
                Err(words) => error.set(Some(words)),
            }
            busy.set(false);
        });
    });
    let on_action = EventHandler::new(move |action: GuardianAction| {
        let token = token.clone();
        spawn(async move {
            busy.set(true);
            error.set(None);
            saved.set(None);
            if matches!(action, GuardianAction::Export { .. }) {
                match send::<ExportFile>(&token, Some(&action)).await {
                    Ok(file) => {
                        let done = eval(&download_js(&file))
                            .join::<String>()
                            .await
                            .unwrap_or_default();
                        if done == "saved" {
                            saved.set(Some(file.file_name));
                        } else {
                            error.set(Some(SAVE_FAILED.to_owned()));
                        }
                    }
                    Err(words) => error.set(Some(words)),
                }
                busy.set(false);
                return;
            }
            match send::<GuardianPage>(&token, Some(&action)).await {
                Ok(next) => {
                    if let GuardianAction::DeleteLearner { learner } = action {
                        clear_deleted(&[learner], session).await;
                    }
                    let still = picked()
                        .filter(|id| next.learners.iter().any(|l| &l.id == id))
                        .or_else(|| next.learners.first().map(|l| l.id.clone()));
                    page.set(Some(Ok(next)));
                    picked.set(still.clone());
                    data.set(None);
                    if let Some(id) = still {
                        match send::<DataPage>(&token, Some(&GuardianAction::Data { learner: id }))
                            .await
                        {
                            Ok(d) => data.set(Some(d)),
                            Err(words) => error.set(Some(words)),
                        }
                    }
                }
                Err(words) => error.set(Some(words)),
            }
            busy.set(false);
        });
    });
    let loaded = page.read().clone();
    rsx! {
        match loaded {
            Some(Ok(page)) => rsx! {
                DataPanel {
                    page,
                    picked: picked(),
                    data: data(),
                    error: error(),
                    saved: saved(),
                    busy: busy(),
                    on_pick,
                    on_action,
                }
            },
            Some(Err(words)) => rsx! { p { role: "alert", class: "eel-failed", "{words}" } },
            None => rsx! { p { role: "status", class: "eel-note", "Loading your learners' data…" } },
        }
    }
}

/// Everything on the Data page: a tab for each learner in `page`, the
/// `picked` learner's `data` once loaded, and the account's own export
/// and delete. `error` is the last action's refusal and `saved` the file
/// an export just saved.
#[component]
pub fn DataPanel(
    page: GuardianPage,
    picked: Option<String>,
    data: Option<DataPage>,
    error: Option<String>,
    #[props(default)] saved: Option<String>,
    busy: bool,
    on_pick: EventHandler<String>,
    on_action: EventHandler<GuardianAction>,
) -> Element {
    rsx! {
        section {
            class: "learner-data eel-stack eel-gap-12",
            "aria-label": "Your learners' data",
            p { class: "eel-note",
                "Everything Blue Eel keeps about each learner you look after. You can see it, save a copy, correct it, pause it or delete it here, any time, without asking anyone."
            }
            if let Some(words) = error {
                p { role: "alert", class: "eel-failed", "{words}" }
            }
            if let Some(name) = saved {
                p { role: "status", class: "eel-note", "Saved {name}." }
            }
            if page.learners.is_empty() {
                p { class: "eel-card", "You don't look after any learners yet. Add them on My learners." }
            } else {
                nav { "aria-label": "Pick a learner",
                    class: "eel-row",
                    for learner in page.learners.clone() {
                        button {
                            key: "{learner.id}",
                            r#type: "button",
                            class: if picked.as_deref() == Some(learner.id.as_str()) { "eel-button" } else { "eel-button-quiet" },
                            "aria-pressed": if picked.as_deref() == Some(learner.id.as_str()) { "true" } else { "false" },
                            disabled: busy,
                            onclick: {
                                let id = learner.id.clone();
                                move |_| on_pick.call(id.clone())
                            },
                            Picture { name: learner.avatar.clone(), size: 24, decorative: true }
                            " {learner.nickname}"
                        }
                    }
                }
                if let Some(data) = data {
                    LearnerRecord { key: "{data.learner.id}", data, busy, on_action }
                } else if picked.is_some() {
                    p { role: "status", class: "eel-note", "Loading…" }
                }
            }
            AccountData { busy, on_action }
        }
    }
}

/// One learner's record and what the guardian can do with it.
#[component]
fn LearnerRecord(data: DataPage, busy: bool, on_action: EventHandler<GuardianAction>) -> Element {
    let learner = data.learner.clone();
    let id = learner.id.clone();
    let mut asking = use_signal(|| false);
    let others = if learner.guardians > 1 {
        "You and another guardian"
    } else {
        "You"
    };
    let paused_words = if learner.paused {
        "Paused: no learner session starts until you resume."
    } else {
        "Not paused."
    };
    rsx! {
        article { class: "learner-record eel-card",
            h2 { class: "eel-heading eel-with-picture",
                Picture { name: learner.avatar.clone(), size: 36 }
                "{learner.nickname}"
            }
            h3 { class: "eel-heading eel-heading-3", "What Blue Eel keeps" }
            ul { class: "eel-plain",
                li { "Nickname: {learner.nickname}. Picture: {learner.avatar}." }
                li { "Added by {data.created_by} on {date(data.created_at)}." }
                li { "Looked after by: {others}." }
                li { "Consent level {learner.consent_level} of 2: nothing is shared outside your family below level 2." }
                li { "{paused_words}" }
                for (i, invite) in data.invites.iter().enumerate() {
                    li { key: "i{i}", "An invitation for a second guardian, made by {invite.made_by}, waits until {date(invite.expires_at)}." }
                }
                if data.grants.is_empty() {
                    li { "Shared with: nobody. No expert or educator sees this learner." }
                }
                for (i, grant) in data.grants.iter().enumerate() {
                    li { key: "g{i}", "Shared with {grant.email} as an {grant.kind}: {scope_words(&grant.scopes)}, until {date(grant.expires_at)}." }
                }
                for (i, form) in data.consent_forms.iter().enumerate() {
                    li { key: "f{i}", "{form_words(form)}" }
                }
                if let Some(program) = &data.program {
                    li { class: "data-program", "{program_words(program)}" }
                }
                if data.practice.is_empty() {
                    li {
                        if data.school.is_some() {
                            "Practice at home and drawings: none kept by Blue Eel. They stay on the tablet, unless a share includes them."
                        } else {
                            "Practice and drawings: none kept by Blue Eel. They stay on the tablet, unless a share includes them."
                        }
                    }
                }
                if let Some(school) = &data.school {
                    li { class: "data-school", "{school_words(school)}" }
                }
                for (i, kept) in data.practice.iter().enumerate() {
                    li { key: "p{i}", "{practice_words(kept, &data.grants)}" }
                }
            }
            details {
                summary { "History ({data.history.len()})" }
                ol { class: "eel-plain",
                    for (i, e) in data.history.iter().enumerate() {
                        li { key: "h{i}", "{event_words(e)}" }
                    }
                }
                p { class: "eel-note", "The history keeps what happened and when, never a nickname, for three years as the record of your consent." }
            }
            Correct { key: "{id}-correct", learner: learner.clone(), busy, on_action }
            div { class: "eel-row",
                button {
                    r#type: "button",
                    class: "eel-button-quiet",
                    disabled: busy,
                    onclick: {
                        let id = id.clone();
                        move |_| on_action.call(GuardianAction::Export { learner: Some(id.clone()) })
                    },
                    "Save a copy of {learner.nickname}'s data"
                }
                if learner.paused {
                    button {
                        r#type: "button",
                        class: "eel-button-quiet",
                        disabled: busy,
                        onclick: {
                            let id = id.clone();
                            move |_| on_action.call(GuardianAction::Resume { learner: id.clone() })
                        },
                        "Resume {learner.nickname}"
                    }
                } else {
                    button {
                        r#type: "button",
                        class: "eel-button-quiet",
                        disabled: busy,
                        onclick: {
                            let id = id.clone();
                            move |_| on_action.call(GuardianAction::Pause { learner: id.clone() })
                        },
                        "Pause {learner.nickname}"
                    }
                }
            }
            ClearTablet { key: "{id}-clear", id: id.clone(), nickname: learner.nickname.clone(), busy }
            if asking() {
                div { role: "alert",
                    p { class: "eel-strong",
                        "Delete {learner.nickname} for good? Everything above goes at once, for every guardian, with their practice on this tablet, and can't be brought back."
                    }
                    p { class: "eel-plain",
                        "Another tablet keeps its copy. To remove it there, first open Data on that tablet and press Clear {learner.nickname} from this tablet."
                    }
                }
                div { class: "eel-row",
                    button {
                        r#type: "button",
                        class: "eel-button-danger",
                        disabled: busy,
                        onclick: {
                            let id = id.clone();
                            move |_| {
                                asking.set(false);
                                on_action.call(GuardianAction::DeleteLearner { learner: id.clone() });
                            }
                        },
                        "Yes, delete {learner.nickname}"
                    }
                    button { r#type: "button", class: "eel-button-quiet", onclick: move |_| asking.set(false), "Keep them" }
                }
            } else {
                button {
                    r#type: "button",
                    class: "eel-button-quiet",
                    disabled: busy,
                    onclick: move |_| asking.set(true),
                    "Delete {learner.nickname}…"
                }
            }
        }
    }
}

/// Correct a learner's nickname and picture.
#[component]
fn Correct(
    learner: crate::guardian_mode::wire::LearnerProfile,
    busy: bool,
    on_action: EventHandler<GuardianAction>,
) -> Element {
    let mut nickname = use_signal(|| learner.nickname.clone());
    let mut picked = use_signal(|| learner.avatar.clone());
    let id = learner.id.clone();
    rsx! {
        details {
            summary { "Correct the nickname or picture" }
            form {
                class: "eel-stack eel-below-8",
                onsubmit: move |e: FormEvent| {
                    e.prevent_default();
                    on_action.call(GuardianAction::Correct {
                        learner: id.clone(),
                        nickname: nickname().trim().to_owned(),
                        avatar: picked(),
                    });
                },
                label { class: "eel-field",
                    "Nickname"
                    input {
                        r#type: "text",
                        name: "nickname",
                        autocomplete: "off",
                        maxlength: 24,
                        class: "eel-input",
                        value: "{nickname}",
                        oninput: move |e| nickname.set(e.value()),
                    }
                }
                fieldset { class: "eel-group eel-row",
                    legend { class: "eel-legend", "Their picture" }
                    for a in AVATARS {
                        label { key: "{a.name}", class: "eel-picture-choice",
                            input {
                                r#type: "radio",
                                name: "avatar",
                                value: "{a.name}",
                                checked: picked() == a.name,
                                onchange: move |_| picked.set(a.name.to_owned()),
                            }
                            Picture { name: a.name, size: 28, decorative: true }
                            "{a.label}"
                        }
                    }
                }
                button { r#type: "submit", class: "eel-button", disabled: busy || nickname().trim().is_empty(), "Save the correction" }
            }
        }
    }
}

/// The account's own export, and the way to its delete.
#[component]
fn AccountData(busy: bool, on_action: EventHandler<GuardianAction>) -> Element {
    // Only inside the router: the app always has one, a test may not.
    let routed = try_use_context::<dioxus::router::RouterContext>().is_some();
    rsx! {
        section { class: "eel-card", "aria-label": "Your account",
            h2 { class: "eel-heading", "Your account" }
            p { class: "eel-plain", "Save one file with every learner's data and everything Blue Eel keeps about you. To delete your account, or only what Blue Eel keeps about you, open Your account." }
            button {
                r#type: "button",
                class: "eel-button-quiet",
                disabled: busy,
                onclick: move |_| on_action.call(GuardianAction::Export { learner: None }),
                "Save a copy of everything"
            }
            if routed {
                Link { to: crate::Route::YourAccount {}, class: "text-link", "Your account" }
            }
        }
    }
}

pub mod clear_tablet;
#[cfg(test)]
mod flow_tests;
#[cfg(test)]
mod tests;
