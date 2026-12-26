use crate::Route;
use crate::SettingsSaved;
use crate::bevy_js;
use crate::canvas_js;
use crate::components::icon::Icon;
use crate::components::learner_session::call_running;
use crate::device::{call, then};
use crate::experts::practice_note::PracticeNoteButton;
use crate::labelled::{self, Label, LabelledTracing};
use crate::letters::Letters;
use crate::modes::{self, CheckMode};
use crate::patterns::demonstration_js;
use crate::place::{self, Place};
use crate::progress;
use crate::settings::{self, Settings};
use crate::share;
use crate::state::{AppState, PracticePhase, next_level, practice_from_query};
use crate::technique::Technique;
use crate::tracing_check::{self, Verdict};
use design_system_icons::IconName;
use dioxus::document::eval;
use dioxus::prelude::*;

/// Marks the tap on ✓ (`performance.mark`), then stops the recording and
/// returns it.
pub(crate) const CHECK_STARTED_JS: &str = r#"[["speed.checkTapped"],["canvas.stopRecording"]]"#;

/// Marks the answer once it is on screen: after the next frame is painted
/// (a timeout queued from inside `requestAnimationFrame` runs after that
/// paint), and measures `eel-check` from the tap. `e2e/speed.spec.ts`
/// reads the measure (SPRK-013, PERF-301).
const CHECK_ANSWERED_JS: &str = r#"[["speed.checkAnswered"]]"#;

const CANVAS_ID: &str = "eel-canvas";

/// Core practice component, shared between letter and word pages.
/// Replicates the EelPractice + EelCanvas components from blue.eel.education.
#[component]
pub fn Practice(state: Signal<AppState>, level: String) -> Element {
    let mut phase = use_signal(|| PracticePhase::Start);
    let mut feedback = use_signal(|| "Have fun!".to_string());
    let mut canvas_initialized = use_signal(|| false);
    // Where this session's progress is saved, or `None` while practicing
    // `?practice=` only, which is never saved.
    let mut progress_key = use_signal(|| None::<String>);
    // Where the learner's place in the course is saved (`place.rs`), or
    // `None` while practicing `?practice=` only.
    let mut place_key = use_signal(|| None::<String>);
    // Whether this round's finished tracings may go to the grants on the
    // session's learner (`learner_session::Phase::sends_practice`): the
    // course only, never `?practice=` or a typed sequence, which could
    // hold a name.
    let mut sends = use_signal(|| false);
    // The level is fixed for the page, so a signal lets each handler read it.
    let level_name = use_signal(|| level.clone());
    // How the demonstration shows each letter, chosen on Start.
    let mut technique = use_signal(Technique::default);
    // Which check judges the learner's tracings (`modes.rs`), read on Start.
    let mut check_mode = use_signal(CheckMode::default);
    // Which letters are demonstrated and judged by (the `letters` and
    // `aligned` modes), read on Start.
    let mut letter_set = use_signal(Letters::default);
    // Both checks' verdicts on the last tracing, in `compare` mode.
    let mut compared = use_signal(Vec::<(&'static str, Verdict)>::new);
    // The last tracing (expression, technique, recording), so the expert
    // can save it with a label from the compare panel.
    let mut last_tracing = use_signal(|| None::<(String, Technique, String)>);
    // Whether the learner hid the stroke dots to try this letter freeform
    // ("Hide dots"); the next letter brings them back.
    let mut dots_hidden = use_signal(|| false);

    // Initialize the canvas JS library once
    use_effect(move || {
        if !canvas_initialized() {
            eval(canvas_js::INSTALL);
            canvas_initialized.set(true);
        }
    });

    // Saving the settings panel starts the level again, with the new
    // learner, sequence and technique, as on the live app.
    let saved = use_context::<SettingsSaved>().0;
    let mut seen = use_signal(|| *saved.peek());
    use_effect(move || {
        let now = saved();
        if now != *seen.peek() {
            seen.set(now);
            eval(&call("canvas.clear", ()));
            state.set(AppState::new(&level_name.peek()));
            phase.set(PracticePhase::Start);
            feedback.set("Have fun!".to_string());
        }
    });

    let is_complete = state.read().is_complete() && *phase.read() != PracticePhase::Start;
    // A guest (nobody signed in, no learner session) gets one quiet line
    // for the grown-ups when a level ends (sparkhill decision 0008 item
    // 2): never during a letter, and never to a learner (item 11).
    let session = try_use_context::<crate::components::learner_session::SessionState>();
    let experts = try_use_context::<crate::experts::ExpertState>();
    // (Only inside the router, which the app always has and a test of
    // this component alone may not.)
    let routed = try_use_context::<dioxus::router::RouterContext>().is_some();
    let guest = routed
        && session.is_none_or(|s| (s.phase)() == crate::learner_session::Phase::Off)
        && experts.is_none_or(|e| {
            !matches!(
                (e.access)(),
                Some(crate::experts::access::Access::Expert { .. })
            )
        });

    // Start the level: with the query's or saved technique, carrying on
    // from saved progress (`again: None`), or afresh with `again`'s
    // technique once the level has been finished with the one before.
    let begin = move |again: Option<Technique>| async move {
        // `?practice=b,c` practices only those letters or words.
        let query = eval(&call("address.search", ()))
            .join::<String>()
            .await
            .unwrap_or_default();
        let chosen = Settings::parse(
            &eval(&settings::load_js())
                .join::<String>()
                .await
                .unwrap_or_default(),
        );
        // The query's technique, else the one chosen in Settings; a learner
        // on a later round of this level carries on with theirs (below).
        match again {
            Some(next) => technique.set(next),
            None => technique.set(Technique::choose(&query, chosen.technique.as_str())),
        }
        let mode = eval(&modes::load_js(&settings::learner(&chosen)))
            .join::<String>()
            .await
            .unwrap_or_default();
        check_mode.set(CheckMode::parse(&mode));
        let set = eval(&modes::load_choice_js(
            &modes::LETTER_SET,
            &settings::learner(&chosen),
        ))
        .join::<String>()
        .await
        .unwrap_or_default();
        let aligned = eval(&modes::load_choice_js(
            &modes::ALIGNED,
            &settings::learner(&chosen),
        ))
        .join::<String>()
        .await
        .unwrap_or_default();
        letter_set.set(Letters::parse(&set, &aligned));
        let live = eval(&modes::load_choice_js(
            &modes::LIVE_FEEDBACK,
            &settings::learner(&chosen),
        ))
        .join::<String>()
        .await
        .unwrap_or_default();
        // The canvas, or the Bevy screen for the experts to compare
        // (`bevy_js.rs`), in place before the calls below reach it.
        let screen = eval(&modes::load_choice_js(
            &modes::PRACTICE_SCREEN,
            &settings::learner(&chosen),
        ))
        .join::<String>()
        .await
        .unwrap_or_default();
        eval(&bevy_js::use_js(&screen));
        eval(&call(
            "canvas.setLive",
            (modes::live_on(&live), tracing_check::LEASH),
        ));
        compared.set(Vec::new());
        dots_hidden.set(false);
        last_tracing.set(None);
        let level = level_name.read().clone();
        if let Some(expressions) = practice_from_query(&query) {
            progress_key.set(None);
            place_key.set(None);
            sends.set(false);
            state.set(AppState::new(&level));
            state.write().practice_only(expressions);
            state.write().start_practice();
        } else {
            // The settings' sequence, or else the whole level; carry on from
            // the learner's saved progress in it, if any.
            let sequence = settings::sequence_for_level(&chosen.sequence, &level);
            let learner = settings::learner(&chosen);
            let key = progress::progress_key(&learner, &level, sequence.as_deref());
            let here = place::key(&learner);
            place_key.set(Some(here.clone()));
            // A guardian's own typing is never sent. At school the sequence
            // is the learner's program, which the Worker already has.
            let at_school = session.is_some_and(|s| {
                let phase = s.phase.peek();
                phase.session().is_some_and(|running| running.school)
            });
            sends.set(sequence.is_none() || at_school);
            if again.is_none() {
                let saved_place = eval(&progress::load_js(&here))
                    .join::<String>()
                    .await
                    .unwrap_or_default();
                if let Some(saved_place) = Place::parse(&saved_place) {
                    // This learner's own round of the level, if they are on one.
                    if let Some(round) = saved_place.technique_in(&level) {
                        technique.set(round);
                    }
                    // A level finished with this technique, before Go was
                    // pressed, still says the learner is ready for the next.
                    if saved_place.finished && saved_place.level == level {
                        progress_key.set(Some(key));
                        phase.set(PracticePhase::BatchComplete);
                        feedback.set("Amazing!".to_string());
                        return;
                    }
                }
            }
            eval(&Place::round(&level, technique()).save_js(&here));
            let saved = if again.is_some() {
                String::new()
            } else {
                eval(&progress::load_js(&key))
                    .join::<String>()
                    .await
                    .unwrap_or_default()
            };
            progress_key.set(Some(key.clone()));
            match progress::restore(&saved) {
                Some(saved) => state.set(saved),
                None => {
                    let mut fresh = AppState::new(&level);
                    if let Some(expressions) = sequence {
                        fresh.practice_only(expressions);
                    }
                    fresh.start_practice();
                    if let Some(js) = progress::save_js(&key, &fresh) {
                        eval(&js);
                    }
                    state.set(fresh);
                }
            }
        }
        let expr = state.read().expression.clone();
        if let Some(ref letter) = expr {
            // Animate the letter demonstration from the bundled patterns
            let letter = letter.clone();
            feedback.set("Have fun!".to_string());
            phase.set(PracticePhase::Watching);
            eval(&then(&[
                call("canvas.clear", ()),
                call("canvas.init", CANVAS_ID),
                demonstration_js(letter_set(), &letter, technique()),
            ]));
        }
    };

    let on_start = move |_| begin(None);

    let on_ready = move |_| {
        // User indicates they're ready to try - enable recording
        phase.set(PracticePhase::Drawing);
        let on_dots = technique().draws_on_dots(dots_hidden());
        feedback.set(begin_message(&state.peek(), on_dots).to_string());
        eval(&then(&[
            technique().drawing_canvas_js(dots_hidden()).to_owned(),
            call("canvas.startRecording", ()),
        ]));
    };

    // "Hide dots" or "Show dots": the learner starts this letter again on a
    // clean canvas, without the dots or with them.
    let on_toggle_dots = move |_| {
        let hidden = !dots_hidden();
        dots_hidden.set(hidden);
        // Until the first Done, the line says what to do on this canvas.
        if state.peek().history.is_empty() {
            let on_dots = technique().draws_on_dots(hidden);
            feedback.set(begin_message(&state.peek(), on_dots).to_string());
        }
        eval(&then(&[
            technique().drawing_canvas_js(hidden).to_owned(),
            call("canvas.startRecording", ()),
        ]));
    };

    let on_done = move |_| async move {
        let Some(expr) = state.read().expression.clone() else {
            return;
        };
        // Check the learner's strokes against the letter's pattern, timed
        // from the tap to the answer on screen (SPRK-013, PERF-301).
        let recording = eval(CHECK_STARTED_JS).join::<String>().await.ok();
        let recording = recording.unwrap_or_default();
        let judgment = tracing_check::judge(check_mode(), letter_set(), &expr, &recording);
        let success = judgment.passed;
        let hint = judgment.hint;
        // During a learner session, to the grants or the class that keep
        // this learner's practice; practice doesn't wait for the answer. A
        // class gets no drawing: at school it stays on the tablet.
        if sends()
            && let Some(state) = session
            && let Some((running, token)) = (state.phase)()
                .sends_practice()
                .map(|(s, t)| (s.clone(), t.to_owned()))
            && let Some(action) = if running.school {
                let level = level_name.peek();
                Some(crate::learner_session::tried_action(
                    &running.learner,
                    &level,
                    &expr,
                    success,
                ))
            } else {
                share::tracing_json(
                    &level_name.peek(),
                    &expr,
                    success,
                    technique().as_str(),
                    &letter_set().version(),
                    &recording,
                )
                .and_then(|tracing| {
                    crate::learner_session::practice_action(&running.learner, &tracing)
                })
            }
        {
            spawn(async move {
                call_running(state, experts, &token, &running, &action).await;
            });
        }
        if check_mode() == CheckMode::Compare {
            last_tracing.set(Some((expr.clone(), technique(), recording)));
        }
        compared.set(judgment.compared);

        let mut state_write = state.write();
        state_write.record_attempt(success);
        // A miss under the retry limit keeps the same letter; at the limit
        // its attempts reset and the next letter comes up.
        let try_again = !success
            && state_write
                .history
                .get(&expr)
                .is_some_and(|h| h.attempts > 0);
        let next_expr = state_write.expression.clone();
        let is_done = state_write.is_complete();
        if let Some(key) = progress_key.read().as_deref()
            && let Some(js) = progress::save_js(key, &state_write)
        {
            eval(&js);
        }
        drop(state_write);

        // Queued for after the answer below is drawn.
        eval(CHECK_ANSWERED_JS);

        if is_done {
            if let Some(key) = place_key.read().as_deref() {
                eval(&Place::finished(&level_name.peek(), technique()).save_js(key));
            }
            phase.set(PracticePhase::BatchComplete);
            feedback.set("Amazing!".to_string());
        } else if try_again {
            feedback.set(hint.to_string());
            eval(&then(&[
                technique().drawing_canvas_js(dots_hidden()).to_owned(),
                call("canvas.startRecording", ()),
            ]));
        } else if let Some(next) = next_expr {
            dots_hidden.set(false);
            feedback.set(next_letter_message(success, &expr, &next).to_string());
            phase.set(PracticePhase::Watching);
            eval(&then(&[
                call("canvas.clear", ()),
                demonstration_js(letter_set(), &next, technique()),
            ]));
        }
    };

    let on_go = move |_| async move {
        // A level finished with Tracing starts again with Pattern, then
        // Freeform; after Freeform "Go" opens the next level, back with
        // Tracing (SPRK-004). The round is the learner's own (`place.rs`),
        // so Settings keeps the teacher's choice.
        eval(&call("canvas.clear", ()));
        match technique().next() {
            Some(next) => begin(Some(next)).await,
            None => {
                // The next level is where Begin goes from now on; after the
                // last, the course starts again.
                if let Some(key) = place_key.read().as_deref() {
                    eval(&match next_level(&level_name.peek()) {
                        Some(next) => Place::round(next, Technique::Tracing).save_js(key),
                        None => place::clear_js(key),
                    });
                }
                navigator().push(next_route(&level_name.peek()));
            }
        }
    };

    rsx! {
        // Laid out by the `practice` classes in index.html: it fills the
        // screen below the header, with the canvas beside the card and
        // buttons on a phone in landscape.
        div {
            class: "practice",

            // Header card
            div {
                class: "practice-card",
                style: "background-color: #11768C; color: white; padding: 16px; text-align: center;",
                h1 {
                    style: "font-size: 1.3rem; font-weight: 600; margin: 0 0 4px;",
                    if *phase.read() == PracticePhase::Start {
                        span { "Welcome!" }
                    } else if is_complete || *phase.read() == PracticePhase::BatchComplete {
                        span { "You are ready for the next level!" }
                    } else if let Some(ref expr) = state.read().expression.clone() {
                        span { "Try " }
                        b { "{expr}" }
                    }
                }
                div {
                    style: "font-size: 1rem; opacity: 0.9;",
                    if *phase.read() == PracticePhase::Start {
                        span { "Click start when you are ready to begin." }
                    } else if is_complete || *phase.read() == PracticePhase::BatchComplete {
                        span { "Amazing! " }
                        if guest {
                            p {
                                class: "grown-ups-line",
                                style: "margin: 6px 0 0; font-size: 0.85rem;",
                                Link {
                                    to: Route::GrownUps {},
                                    style: "color: white; text-decoration: underline;",
                                    "For grown-ups: what a free account adds"
                                }
                            }
                        }
                    } else {
                        span {
                            class: if state.read().history.is_empty() { "practice-how" },
                            "{feedback}"
                        }
                    }
                }
            }

            // Action buttons, in a row of one fixed height: the ✓ button's
            // larger text would otherwise shrink the canvas as drawing starts,
            // and the canvas refits (dropping strokes) when its box changes.
            div {
                class: "practice-actions",
                style: "display: flex; justify-content: center; align-items: center; box-sizing: border-box; height: 64px; flex-shrink: 0; padding: 8px; background-color: #f5f5f5;",
                if *phase.read() == PracticePhase::Start {
                    button {
                        style: "background-color: #0E7A80; color: white; border: none; padding: 10px 40px; border-radius: 6px; font-size: 1.1rem; cursor: pointer; width: 100%;",
                        onclick: on_start,
                        "Start"
                    }
                } else if *phase.read() == PracticePhase::Watching {
                    button {
                        style: "background-color: #0E7A80; color: white; border: none; padding: 10px 40px; border-radius: 6px; font-size: 1.1rem; cursor: pointer; width: 100%;",
                        onclick: on_ready,
                        "I'm Ready to Try"
                    }
                } else if *phase.read() == PracticePhase::Drawing {
                    // After Tracing or Pattern the learner draws between
                    // the stroke dots; this small button lets them hide the
                    // dots and try the letter freeform, or bring them back.
                    if technique() != Technique::Freeform {
                        button {
                            style: "background-color: white; color: #0E7A80; border: 2px solid #0E7A80; padding: 8px 12px; border-radius: 6px; font-size: 0.9rem; cursor: pointer; margin-right: 8px; white-space: nowrap; flex-shrink: 0;",
                            aria_pressed: if dots_hidden() { "true" } else { "false" },
                            onclick: on_toggle_dots,
                            if dots_hidden() { "Show dots" } else { "Hide dots" }
                        }
                    }
                    // Stands out once the learner has drawn and lifted
                    // (`showDrawn` in canvas.js), so a child who can't
                    // read sees where to press.
                    button {
                        class: "practice-done",
                        onclick: on_done,
                        Icon { name: IconName::Check }
                        span { "Done" }
                    }
                } else if is_complete || *phase.read() == PracticePhase::BatchComplete {
                    button {
                        style: "background-color: #0E7A80; color: white; border: none; padding: 10px 40px; border-radius: 6px; font-size: 1.1rem; cursor: pointer; width: 100%;",
                        onclick: on_go,
                        "Go"
                    }
                }
                PracticeNoteButton {
                    on_screen: (!is_complete && !matches!(*phase.read(), PracticePhase::Start | PracticePhase::BatchComplete))
                        .then(|| state.read().expression.clone())
                        .flatten(),
                }
            }

            // Canvas. Its box comes from the layout, not its bitmap
            // (`min-height: 0` in index.html), and canvas_js.rs refits the
            // bitmap whenever the box changes.
            canvas {
                id: CANVAS_ID,
                class: "practice-canvas",
                aria_label: "Writing area",
                style: "touch-action: none; background-color: #F9F7F0;",
                onmounted: move |_| {
                    eval(&call("canvas.init", CANVAS_ID));
                }
            }

            // In `compare` mode, both checks' verdicts on the last tracing,
            // for the domain experts. Its space is kept from Start, so the
            // canvas doesn't change size (and drop strokes) when it fills.
            if check_mode() == CheckMode::Compare && *phase.read() != PracticePhase::Start {
                ComparePanel { compared: compared(), last: last_tracing(), lettering: letter_set().version() }
            }
        }
    }
}

/// Both checks' verdicts on the last tracing: passed or missed, each
/// reason, and the measures behind them, under the lettering version of
/// the letters shown; and the expert's "Save this tracing" with a label
/// (`labelled.rs`), which downloads it to the device with that version.
#[component]
pub(crate) fn ComparePanel(
    compared: Vec<(&'static str, Verdict)>,
    last: Option<(String, Technique, String)>,
    lettering: String,
) -> Element {
    let mut label = use_signal(|| Label::Right);
    let mut saved = use_signal(|| None::<String>);
    let can_save = last.is_some();
    let version = lettering.clone();
    let save = move |_| {
        let Some((expr, technique, recording)) = last.clone() else {
            return;
        };
        let file = LabelledTracing::new(&expr, technique.as_str(), label(), &recording)
            .map(|t| t.with_lettering(version.clone()));
        if let Some((name, json)) = file.as_ref().and_then(labelled::download) {
            // Saved on the device with the time in its name; nothing is sent.
            eval(&call(
                "file.saveText",
                (name, json, "application/json", true),
            ));
            saved.set(Some(format!("Saved {expr} as {}.", label().words())));
        }
    };
    rsx! {
        section {
            class: "practice-compare",
            aria_label: "Both checks",
            p { class: "lettering-version", style: "margin: 0 0 6px; color: #555;", "Lettering version {lettering}" }
            if compared.is_empty() {
                p { style: "margin: 0;", "Press " Icon { name: IconName::Check } " to see both checks' verdicts." }
            }
            for (name, verdict) in compared {
                p {
                    style: "margin: 0 0 6px;",
                    b { "{name}: " }
                    span { "{summary(&verdict)}" }
                    br {}
                    small { style: "color: #555;", "{measures(&verdict)}" }
                }
            }
            if can_save {
                div {
                    style: "display: flex; gap: 8px; align-items: center; flex-wrap: wrap;",
                    label {
                        "This tracing is "
                        select {
                            name: "label",
                            onchange: move |e| {
                                if let Some(l) = Label::parse(&e.value()) {
                                    label.set(l);
                                }
                            },
                            for l in Label::all() {
                                option { value: l.key(), selected: label() == l, "{l.words()}" }
                            }
                        }
                    }
                    button { r#type: "button", onclick: save, "Save this tracing" }
                    if let Some(note) = saved() {
                        span { role: "status", "{note}" }
                    }
                }
            }
        }
    }
}

/// "passed", or "missed: " and the reasons.
fn summary(verdict: &Verdict) -> String {
    if verdict.passed() {
        "passed".to_string()
    } else {
        let reasons: Vec<String> = verdict.reasons.iter().map(ToString::to_string).collect();
        format!("missed: {}", reasons.join("; "))
    }
}

/// The measures, as "name 1.23" pairs.
fn measures(verdict: &Verdict) -> String {
    let parts: Vec<String> = verdict
        .measures
        .iter()
        .map(|m| format!("{} {:.2}", m.name, m.value))
        .collect();
    parts.join(", ")
}

/// What the learner is told as they start to draw. Before the level's first
/// Done it says what to do, for the grown-up beside a child who can't read
/// yet; after that, only "Begin!".
fn begin_message(state: &AppState, on_dots: bool) -> &'static str {
    if !state.history.is_empty() {
        "Begin!"
    } else if on_dots {
        "Trace from the green dot, then press Done."
    } else {
        "Write it, then press Done."
    }
}

/// What the learner is told as the next letter is shown: "Great job!" after
/// a pass, and after the last miss either "Let's try another one." or, when
/// the same letter comes back (a Sequence or link of one letter), "Let's
/// watch it again." (SPRK-003).
fn next_letter_message(success: bool, missed: &str, next: &str) -> &'static str {
    if success {
        "Great job!"
    } else if missed == next {
        "Let's watch it again."
    } else {
        "Let's try another one."
    }
}

/// Where "Go" leads once `level` is done.
fn next_route(level: &str) -> Route {
    match next_level(level) {
        Some("word") => Route::Word {},
        Some("capital") => Route::Capital {},
        Some("letter") => Route::Letter {},
        _ => Route::Congratulations {},
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn go_leads_from_letters_to_words_to_capitals_to_congratulations() {
        assert_eq!(next_route("letter"), Route::Word {});
        assert_eq!(next_route("word"), Route::Capital {});
        assert_eq!(next_route("capital"), Route::Congratulations {});
    }

    #[test]
    fn the_compare_panel_says_why_and_by_how_much() {
        use crate::tracing_check::{Measure, Reason};
        let passed = Verdict {
            reasons: Vec::new(),
            measures: vec![Measure::new("scale", 1.0)],
        };
        assert_eq!(summary(&passed), "passed");
        assert_eq!(measures(&passed), "scale 1.00");
        let missed = Verdict {
            reasons: vec![Reason::Direction { stroke: 1 }, Reason::Size],
            measures: vec![Measure::new("scale", 0.5), Measure::new("drop", 3.25)],
        };
        assert_eq!(
            summary(&missed),
            "missed: stroke 1 is drawn backwards; too small or too large"
        );
        assert_eq!(measures(&missed), "scale 0.50, drop 3.25");
    }
}
