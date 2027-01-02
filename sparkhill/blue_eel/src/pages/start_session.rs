//! Start a session (sparkhill decision 0007 item 4), a guardian's first
//! view: the guardian picks the learner (their picture), what to practice,
//! the sequence, the technique and the length, sees which expert setup is
//! applied, and taps Start. The learner then sees only practice (item 5)
//! until the time is up (decision 0006 item 4).
//!
//! A learner with a program (sparkhill decision 0002 item 7) starts from
//! it: the form fills in its letters, words and technique over the last
//! choices, and anything the guardian changes here wins for this session.
//! Their guardians may set one and so may each educator they are shared
//! with, so with more than one the guardian picks which.

use crate::Route;
use crate::components::learner_session::{Picture, SessionState, call};
use crate::components::page_head::{self, PageHead};
use crate::components::sequence_note::{SEQUENCE_NOTE, SequenceNote};
use crate::components::sign_in_here::SignInHere;
use crate::grants::called;
use crate::grown_ups::{GrownUpsPart, Part};
use crate::learner_session::{self as session, Learner, Phase, Session};
use crate::left_out::refusal;
use crate::modes::{self, ModeDeclaration};
use crate::programs::wire::{Program, ProgramLearner};
use crate::settings::{self, Settings};
use crate::technique::Technique;
use crate::{SettingsSaved, place, progress};
use dioxus::document::eval;
use dioxus::prelude::*;
use serde::{Deserialize, Serialize};
use sparkhill_tracing::modes::DECLARED;

/// What a session practices: one of the three levels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Level {
    Letters,
    Words,
    Capitals,
}

impl Level {
    pub const ALL: [Level; 3] = [Level::Letters, Level::Words, Level::Capitals];

    /// Its name on the form, and its value.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Level::Letters => "Letters",
            Level::Words => "Words",
            Level::Capitals => "Capitals",
        }
    }

    /// What the practice calls it (`settings::sequence_for_level`).
    #[must_use]
    pub fn key(self) -> &'static str {
        match self {
            Level::Letters => "letter",
            Level::Words => "word",
            Level::Capitals => "capital",
        }
    }

    /// The practice page the session opens on.
    #[must_use]
    pub fn route(self) -> Route {
        match self {
            Level::Letters => Route::Letter {},
            Level::Words => Route::Word {},
            Level::Capitals => Route::Capital {},
        }
    }

    /// The level [`Level::name`] names.
    #[must_use]
    pub fn parse(name: &str) -> Option<Level> {
        Level::ALL.into_iter().find(|l| l.name() == name)
    }
}

/// What one learner's last session on this device practiced (sparkhill
/// decision 0008 item 5), kept under [`choices_key`], so the learner's
/// **Start** on My learners opens the form filled in and a usual day is two
/// taps, and [`begin`] can tell a newly picked technique. It holds only the
/// form's choices, or the educator's program, and is never sent.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LastChoices {
    pub level: String,
    pub sequence: String,
    pub technique: String,
    pub minutes: u16,
}

/// `sessionStorage` key naming the learner whose **Start** was pressed on
/// My learners, read once by the form.
pub const PICKED_KEY: &str = "blueeel.start_for";

/// `localStorage` key for the learner with ID `id`'s [`LastChoices`],
/// named like their practice (`progress::session_learner`).
#[must_use]
pub fn choices_key(id: &str) -> String {
    format!("blueeel.session_choices.{}", progress::session_learner(id))
}

impl LastChoices {
    /// The call that keeps these choices for the learner with ID `id`.
    #[must_use]
    pub fn save_js(&self, id: &str) -> String {
        let json = serde_json::to_string(self).unwrap_or_default();
        crate::device::local_set(&choices_key(id), &json)
    }

    /// The choices [`load_choices_js`] returned, if any were kept.
    #[must_use]
    pub fn parse(saved: &str) -> Option<LastChoices> {
        serde_json::from_str(saved).ok()
    }
}

/// The call that returns the learner with ID `id`'s kept choices, or "".
#[must_use]
pub fn load_choices_js(id: &str) -> String {
    progress::load_js(&choices_key(id))
}

/// The call that names the learner with ID `id` for the form to pick.
#[must_use]
pub fn pick_js(id: &str) -> String {
    crate::device::tab_set(PICKED_KEY, id)
}

/// The call that returns the learner [`pick_js`] named, once, or "".
#[must_use]
pub fn take_pick_js() -> String {
    crate::device::tab_take(PICKED_KEY)
}

/// The line that says which expert setup a learner's session applies:
/// each of the experts' modes (`modes.rs`) set away from its default, by
/// a setup link (decision 0004) or on this device.
#[must_use]
pub fn expert_setup(saved: &[(&ModeDeclaration, String)]) -> String {
    let set: Vec<String> = saved
        .iter()
        .filter_map(|(mode, raw)| {
            let choice = modes::chosen(mode, raw);
            (choice != mode.default)
                .then(|| format!("{} {}", mode.name, modes::choice_label(mode, choice)))
        })
        .collect();
    if set.is_empty() {
        "No expert setup: Blue Eel's usual practice.".to_owned()
    } else {
        format!("Expert setup applied: {}.", set.join(", "))
    }
}

/// The level a program starts on: its first letter or word's.
#[must_use]
pub fn level_for(program: &Program) -> Level {
    match program.practice.first() {
        Some(w) if w.chars().count() == 1 && w.chars().all(|c| c.is_ascii_uppercase()) => {
            Level::Capitals
        }
        Some(w) if w.chars().count() == 1 => Level::Letters,
        Some(_) => Level::Words,
        None => Level::Letters,
    }
}

/// The program the learner with ID `id` practices, if `learners` says.
#[must_use]
pub fn program_of(id: &str, learners: &[ProgramLearner]) -> Option<Program> {
    learners
        .iter()
        .find(|l| l.id == id)
        .and_then(|l| l.program.clone())
}

/// A program set for a learner, and the educator's email if one set it.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Choice {
    from: Option<String>,
    program: Program,
}

/// Every program set for the learner with ID `id`, the guardians' own first.
fn choices_of(id: &str, learners: &[ProgramLearner]) -> Vec<Choice> {
    let Some(learner) = learners.iter().find(|l| l.id == id) else {
        return Vec::new();
    };
    let own = learner.program.clone().map(|program| Choice {
        from: None,
        program,
    });
    let theirs = learner.from_educators.iter().map(|e| Choice {
        from: Some(called(e.label.as_deref(), &e.email, "educator").to_owned()),
        program: e.program.clone(),
    });
    own.into_iter().chain(theirs).collect()
}

/// What the form says about a learner's program.
fn program_line(choice: &Choice) -> String {
    let from = choice
        .from
        .as_ref()
        .map(|who| format!(", from {who}"))
        .unwrap_or_default();
    format!(
        "Their program: {}{from}. It is filled in below; change anything for today's session.",
        choice.program.name
    )
}

/// Fills the form from `program`, over the last choices.
fn apply(
    choice: Option<&Choice>,
    mut level: Signal<Level>,
    mut sequence: Signal<String>,
    mut technique: Signal<Technique>,
    mut line: Signal<Option<String>>,
) {
    let Some(choice) = choice else {
        line.set(None);
        return;
    };
    let program = &choice.program;
    level.set(level_for(program));
    sequence.set(program.practice.join(", "));
    if let Some(t) = Technique::parse(&program.technique) {
        technique.set(t);
    }
    line.set(Some(program_line(choice)));
}

/// The length to start on: 30 minutes, or the nearest the Worker offers.
#[must_use]
pub fn default_length(lengths: &[u16]) -> u16 {
    lengths
        .iter()
        .copied()
        .find(|&m| m >= 30)
        .or_else(|| lengths.last().copied())
        .unwrap_or(30)
}

/// What a session practices, as the adult or the learner's program says.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Start {
    pub level: Level,
    pub sequence: String,
    pub technique: Technique,
    pub minutes: u16,
    /// An educator starts it, for a learner shared with them.
    pub educator: bool,
}

impl Start {
    /// An educator's session of `minutes`, on their `program` for the
    /// learner, or on the whole course of letters.
    #[must_use]
    pub fn by_educator(program: Option<&Program>, minutes: u16) -> Start {
        Start {
            level: program.map_or(Level::Letters, level_for),
            sequence: program.map(|p| p.practice.join(", ")).unwrap_or_default(),
            technique: program
                .and_then(|p| Technique::parse(&p.technique))
                .unwrap_or_default(),
            minutes,
            educator: true,
        }
    }

    /// What is kept of it for the learner's next session.
    fn choices(&self) -> LastChoices {
        LastChoices {
            level: self.level.name().to_owned(),
            sequence: self.sequence.clone(),
            technique: self.technique.as_str().to_owned(),
            minutes: self.minutes,
        }
    }
}

/// Asks the Worker for the session with `action`, keeps it and what it
/// practices on the device, and locks the app to `chosen`. Answers the
/// practice page to open.
///
/// # Errors
///
/// Why it didn't start, to show.
pub async fn begin(
    token: String,
    chosen: Learner,
    action: &str,
    start: Start,
    mut state: SessionState,
    saves: Option<Signal<u32>>,
) -> Result<Route, String> {
    let answer = call(&token, Some(action)).await;
    let ends_at = session::started_until(&answer.body)
        .filter(|_| answer.status == 200)
        .ok_or_else(|| session::problem(answer.status, &answer.body))?;
    let keeps = session::Keeps::parse(&answer.body).unwrap_or_default();
    let running = Session {
        learner: chosen.id.clone(),
        nickname: chosen.nickname,
        avatar: chosen.avatar,
        ends_at,
        shares: keeps.shares,
        drawings: keeps.drawings,
        educator: start.educator,
    };
    let _ = eval(&session::save_js(&running)).join::<String>().await;
    let before = Settings::parse(
        &eval(&settings::load_js())
            .join::<String>()
            .await
            .unwrap_or_default(),
    );
    let last = LastChoices::parse(
        &eval(&load_choices_js(&chosen.id))
            .join::<String>()
            .await
            .unwrap_or_default(),
    );
    // The learner's own last technique: the device's never follows a
    // session, so it says nothing about what this learner was on.
    let was = last
        .and_then(|l| Technique::parse(&l.technique))
        .unwrap_or(before.technique);
    eval(&start.choices().save_js(&chosen.id));
    // Kept with the session (`Settings::save_js`), so the device's own come
    // back when it ends; the learner's practice is kept under their ID
    // (`settings::learner`).
    let picked = Settings {
        student: before.student.clone(),
        sequence: start.sequence,
        technique: start.technique,
        session: Some(chosen.id),
    };
    eval(&picked.save_js());
    if picked.technique != was {
        eval(&place::reset_round_js(&place::key(&settings::learner(
            &picked,
        ))));
    }
    if let Some(mut saves) = saves {
        saves += 1;
    }
    state.phase.set(Phase::Locked {
        session: running,
        token: Some(token),
    });
    Ok(start.level.route())
}

/// The view: the form for a signed-in guardian, or what to do instead.
#[component]
pub fn StartSession() -> Element {
    let state = use_context::<SessionState>();
    let phase = (state.phase)();
    rsx! {
        PageHead { head: page_head::START_SESSION.head }
        section {
            class: "eel-page",
            "aria-labelledby": "start-session-title",
            h1 { id: "start-session-title", class: "eel-title", "Start a session" }
            match phase {
                Phase::Choosing { token, .. } => rsx! { GrownUpsPart { part: Part::SessionForm { token } } },
                Phase::Off => rsx! {
                    SignInHere {
                        purpose: "Where a guardian lets one of their learners practice for a set time. Until the time is up, only practice is open, and Blue Eel signs you out at the end. Sign in to start one.",
                        back: Route::StartSession {},
                    }
                },
                Phase::Locked { session, .. } | Phase::Unlocked { session, .. } => rsx! {
                    p { class: "eel-plain",
                        "{session.nickname} is practicing. End that session before you start another."
                    }
                },
            }
        }
    }
}

/// Fills the form with the choices kept for the learner with ID `id`, if
/// any, leaving a length the Worker no longer offers as it is.
async fn fill(
    id: &str,
    lengths: &[u16],
    mut level: Signal<Level>,
    mut sequence: Signal<String>,
    mut technique: Signal<Technique>,
    mut minutes: Signal<u16>,
) {
    let kept = eval(&load_choices_js(id))
        .join::<String>()
        .await
        .unwrap_or_default();
    let Some(last) = LastChoices::parse(&kept) else {
        return;
    };
    if let Some(l) = Level::parse(&last.level) {
        level.set(l);
    }
    sequence.set(last.sequence);
    if let Some(t) = Technique::parse(&last.technique) {
        technique.set(t);
    }
    if lengths.contains(&last.minutes) {
        minutes.set(last.minutes);
    }
}

/// The form, for the guardian with `token`.
#[component]
pub fn SessionForm(token: String) -> Element {
    let state = use_context::<SessionState>();
    let mut phase = state.phase;
    let mut problem = state.problem;
    let saves = try_use_context::<SettingsSaved>().map(|s| s.0);
    let page = match phase() {
        Phase::Choosing { page, .. } => page,
        _ => session::Page::default(),
    };
    let mut learner = use_signal(|| page.learners.first().map(|l| l.id.clone()));
    let mut level = use_signal(|| Level::Letters);
    let mut sequence = use_signal(String::new);
    let mut technique = use_signal(Technique::default);
    let mut minutes = use_signal(|| default_length(&page.lengths));
    let mut busy = use_signal(|| false);
    // Whether Start was pressed, so the sequence's note says why it didn't.
    let mut pressed = use_signal(|| false);
    // The learners' programs, when the Worker has programs open.
    let mut programs = use_signal(Vec::<ProgramLearner>::new);
    let program_note = use_signal(|| None::<String>);

    // Read the learners again, since the guardian may have added one in My
    // learners, and the device's settings, which the sequence and the
    // technique start from.
    let reading = token.clone();
    use_future(move || {
        let token = reading.clone();
        async move {
            let loaded = Settings::parse(
                &eval(&settings::load_js())
                    .join::<String>()
                    .await
                    .unwrap_or_default(),
            );
            sequence.set(loaded.sequence);
            technique.set(loaded.technique);
            // A learner's Start on My learners names them.
            let picked = eval(&take_pick_js())
                .join::<String>()
                .await
                .unwrap_or_default();
            let answer = call(&token, None).await;
            if let Some(fresh) = session::page(&answer.body).filter(|_| answer.status == 200) {
                if fresh.learners.iter().any(|l| l.id == picked) {
                    learner.set(Some(picked));
                } else if learner().is_none_or(|id| !fresh.learners.iter().any(|l| l.id == id)) {
                    learner.set(fresh.learners.first().map(|l| l.id.clone()));
                }
                if !fresh.lengths.contains(&minutes()) {
                    minutes.set(default_length(&fresh.lengths));
                }
                if let Ok(found) = crate::programs::send(&token, None).await {
                    programs.set(found.learners);
                }
                if let Some(id) = learner() {
                    fill(&id, &fresh.lengths, level, sequence, technique, minutes).await;
                    apply(
                        choices_of(&id, &programs.peek()).first(),
                        level,
                        sequence,
                        technique,
                        program_note,
                    );
                }
                phase.set(Phase::Choosing { token, page: fresh });
            }
        }
    });

    // Which expert setup the picked learner's session applies.
    let setup = use_resource(move || async move {
        let id = learner()?;
        let key = progress::session_learner(&id);
        let mut found = Vec::new();
        for mode in DECLARED {
            let raw = eval(&modes::load_choice_js(mode, &key))
                .join::<String>()
                .await
                .unwrap_or_default();
            found.push((mode, raw));
        }
        Some(expert_setup(&found))
    });

    let nav = navigator();

    let starting = token.clone();
    let learners = page.learners.clone();
    let start = move |e: FormEvent| {
        e.prevent_default();
        let token = starting.clone();
        let Some(chosen) = learner().and_then(|id| learners.iter().find(|l| l.id == id).cloned())
        else {
            return;
        };
        pressed.set(true);
        if refusal(&sequence(), Some(level())).is_some() {
            return;
        }
        spawn(async move {
            let action = session::start_action(&chosen.id, minutes());
            let start = Start {
                level: level(),
                sequence: sequence(),
                technique: technique(),
                minutes: minutes(),
                educator: false,
            };
            busy.set(true);
            let started = begin(token, chosen, &action, start, state, saves).await;
            busy.set(false);
            match started {
                Ok(route) => {
                    problem.set(None);
                    nav.push(route);
                }
                Err(words) => problem.set(Some(words)),
            }
        });
    };
    let several = learner().map_or_else(Vec::new, |id| choices_of(&id, &programs()));
    rsx! {
        form {
            class: "start-session eel-stack eel-gap-18",
            onsubmit: start,
            if page.learners.is_empty() {
                p { class: "eel-plain",
                    "You haven't added any learners yet. Add them under "
                    Link { to: Route::MyLearners {}, "My learners" }
                    "."
                }
            } else {
                fieldset { class: "eel-group eel-row",
                    legend { class: "eel-legend eel-legend-8", "Learner" }
                    for l in page.learners.clone() {
                        label {
                            key: "{l.id}",
                            class: "session-learner eel-choice-low eel-choice-learner",
                            input {
                                r#type: "radio",
                                name: "learner",
                                value: "{l.id}",
                                aria_label: "{l.nickname}",
                                checked: learner().as_deref() == Some(l.id.as_str()),
                                onchange: {
                                    let id = l.id.clone();
                                    let lengths = page.lengths.clone();
                                    move |_| {
                                        learner.set(Some(id.clone()));
                                        let (id, lengths) = (id.clone(), lengths.clone());
                                        spawn(async move {
                                            fill(&id, &lengths, level, sequence, technique, minutes).await;
                                            apply(choices_of(&id, &programs.peek()).first(), level, sequence, technique, program_note);
                                        });
                                    }
                                },
                            }
                            Picture { name: l.avatar.clone() }
                            span { "{l.nickname}" }
                        }
                    }
                }
                if several.len() > 1 {
                    label { class: "eel-field eel-field-6",
                        "Which program?"
                        select {
                            // A new learner starts on their first program.
                            key: "{learner().unwrap_or_default()}",
                            name: "session-program",
                            class: "eel-input eel-input-2 eel-input-wide",
                            onchange: {
                                let several = several.clone();
                                move |e: FormEvent| {
                                    let picked = e.value().parse().ok().and_then(|i: usize| several.get(i));
                                    apply(picked, level, sequence, technique, program_note);
                                }
                            },
                            for (i, choice) in several.iter().enumerate() {
                                option { value: "{i}",
                                    "{choice.program.name}"
                                    if let Some(who) = &choice.from { " (from {who})" }
                                }
                            }
                        }
                    }
                }
                if let Some(line) = program_note() {
                    p { class: "session-program eel-note", "{line}" }
                }
                fieldset { class: "eel-group eel-row",
                    legend { class: "eel-legend eel-legend-8", "What to practice" }
                    for l in Level::ALL {
                        label { key: "{l.name()}", class: "eel-choice-low",
                            input {
                                r#type: "radio",
                                name: "practice",
                                value: l.name(),
                                aria_label: l.name(),
                                checked: level() == l,
                                onchange: move |_| level.set(l),
                            }
                            "{l.name()}"
                        }
                    }
                }
                div {
                    label { class: "eel-field eel-field-6",
                        "Sequence"
                        input {
                            r#type: "text",
                            name: "sequence",
                            autocomplete: "off",
                            maxlength: 200,
                            placeholder: "b, d, hi",
                            value: "{sequence}",
                            aria_describedby: SEQUENCE_NOTE,
                            class: "eel-input eel-input-2 eel-input-wide",
                            oninput: move |e| sequence.set(e.value()),
                        }
                        span { class: "eel-field-hint", "Letters or words to practice. Leave it empty for the whole course." }
                    }
                    SequenceNote { sequence: sequence(), level: level(), pressed: pressed() }
                }
                label { class: "eel-field eel-field-6",
                    "Technique"
                    select {
                        name: "technique",
                        class: "eel-input eel-input-2 eel-input-wide",
                        onchange: move |e| technique.set(Technique::choose("", &e.value())),
                        for t in Technique::ALL {
                            option { value: t.as_str(), selected: technique() == t, "{t.as_str()}" }
                        }
                    }
                }
                fieldset { class: "eel-group eel-row",
                    legend { class: "eel-legend eel-legend-8", "How long?" }
                    for m in page.lengths.clone() {
                        label { key: "{m}", class: "eel-choice-low",
                            input {
                                r#type: "radio",
                                name: "minutes",
                                value: "{m}",
                                aria_label: "{m} minutes",
                                checked: minutes() == m,
                                onchange: move |_| minutes.set(m),
                            }
                            "{m} minutes"
                        }
                    }
                }
                if let Some(Some(line)) = setup() {
                    p { class: "expert-setup eel-note", "{line}" }
                }
                p { class: "eel-note",
                    "Hand the tablet to your learner after Start. Until the time is up, only practice is open, and Blue Eel signs you out at the end."
                }
                button { r#type: "submit", class: "eel-button eel-button-3", disabled: busy(), "Start" }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::modes::{LETTER_SET, LIVE_FEEDBACK, TRACING_CHECK};

    #[test]
    fn the_expert_setup_names_only_the_modes_set_away_from_their_default() {
        let none = expert_setup(&[
            (&LIVE_FEEDBACK, String::new()),
            (&TRACING_CHECK, "junk".into()),
        ]);
        assert_eq!(none, "No expert setup: Blue Eel's usual practice.");
        let live = expert_setup(&[(&LIVE_FEEDBACK, "on".into()), (&LETTER_SET, String::new())]);
        assert_eq!(
            live,
            format!("Expert setup applied: {} on.", LIVE_FEEDBACK.name)
        );
    }

    #[test]
    fn a_learners_program_fills_the_form_on_its_level() {
        let wire: crate::programs::wire::ProgramsPage = serde_json::from_value(
            serde_json::from_str::<serde_json::Value>(include_str!(
                "../../../blue_eel_manage_worker/tests/programs-wire.json"
            ))
            .unwrap()["page"]
                .clone(),
        )
        .unwrap();
        let program = program_of("l1", &wire.learners).unwrap();
        assert_eq!(program.name, "Week 1");
        assert_eq!(program_of("l2", &wire.learners), None);
        assert_eq!(level_for(&program), Level::Letters);
        let mut words = program.clone();
        words.practice = vec!["bed".into(), "b".into()];
        assert_eq!(level_for(&words), Level::Words);
        words.practice = vec!["B".into()];
        assert_eq!(level_for(&words), Level::Capitals);
        // The family's own first, then each educator's, by what a guardian calls them.
        let choices = choices_of("l1", &wire.learners);
        assert_eq!(choices.len(), 2);
        assert!(program_line(&choices[0]).starts_with("Their program: Week 1. "));
        assert!(program_line(&choices[1]).starts_with("Their program: Vowels, from Ms. Rivera. "));
        assert!(choices_of("l2", &wire.learners).is_empty());
    }

    #[test]
    fn a_learner_s_last_choices_are_kept_beside_their_practice() {
        let last = LastChoices {
            level: Level::Words.name().to_owned(),
            sequence: "hi, fun".to_owned(),
            technique: Technique::Pattern.as_str().to_owned(),
            minutes: 15,
        };
        assert_eq!(choices_key("l1"), "blueeel.session_choices.@l1");
        let js = last.save_js("l1");
        assert!(js.starts_with(r#"[["store.write","local",[["blueeel.session_choices.@l1","#));
        let json = serde_json::to_string(&last).unwrap_or_default();
        assert_eq!(LastChoices::parse(&json), Some(last));
        assert_eq!(LastChoices::parse(""), None);
        assert_eq!(Level::parse("Words"), Some(Level::Words));
        assert_eq!(Level::parse("Moon"), None);
        assert_eq!(
            load_choices_js("l1"),
            r#"[["store.get","local","blueeel.session_choices.@l1"]]"#
        );
    }

    #[test]
    fn start_names_the_learner_once_in_session_storage() {
        assert_eq!(
            pick_js("l'1"),
            r#"[["store.write","session",[["blueeel.start_for","l'1"]]]]"#
        );
        assert_eq!(
            take_pick_js(),
            r#"[["store.take","session","blueeel.start_for"]]"#
        );
    }

    #[test]
    fn a_session_starts_at_30_minutes_or_the_nearest_offered() {
        assert_eq!(default_length(&[15, 30, 45, 60]), 30);
        assert_eq!(default_length(&[10, 20]), 20);
        assert_eq!(default_length(&[]), 30);
        assert_eq!(
            Level::ALL.map(Level::route),
            [Route::Letter {}, Route::Word {}, Route::Capital {}]
        );
    }
}
