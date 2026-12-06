//! Modes: switches a domain expert sets for one learner, with no git
//! (decision 0018 in `standards/docs/decisions/`). Blue Eel declares two
//! from the tracing accuracy plan
//! (`docs/plans/2026-12-tracing-accuracy.md`, design section 4):
//! `tracing-check` and `live-feedback`.
//!
//! Decision 0018's flags service and Blue Eel's management app don't exist
//! yet, so for now a mode is set on the device: a link with `?modes` shows
//! a Check picker in the settings panel, and the choice is kept in this
//! browser's `localStorage` under the learner's name (`MODE_KEY`). Nothing
//! is sent anywhere (SPRK-006). Everything reads a mode through
//! [`load_js`] and [`CheckMode::parse`], so moving modes to the management
//! app later changes only those.

use crate::progress::js_string;

/// A mode as decision 0018 declares one: a key, a plain name and
/// description, its choices and the default.
pub struct ModeDeclaration {
    pub key: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    /// Each choice's key and what the learner gets with it.
    pub choices: &'static [(&'static str, &'static str)],
    pub default: &'static str,
}

/// The tracing check mode.
pub const TRACING_CHECK: ModeDeclaration = ModeDeclaration {
    key: "tracing-check",
    name: "Check",
    description: "Which check decides whether a tracing passes.",
    choices: &[
        ("points", "Today's check, which compares where the ink is"),
        (
            "curves",
            "The new check, which also judges stroke order and direction",
        ),
        (
            "compare",
            "Today's check decides; both checks' verdicts show under the canvas",
        ),
    ],
    default: "points",
};

/// The live feedback mode (phase 9): whether the canvas shows a learner,
/// while they draw, that the ink has left the letter.
pub const LIVE_FEEDBACK: ModeDeclaration = ModeDeclaration {
    key: "live-feedback",
    name: "While drawing",
    description: "Whether the canvas shows the learner, as they draw, that they have left the letter.",
    choices: &[
        ("off", "Nothing while drawing, as today"),
        ("on", "Ink that leaves the letter turns orange and thin"),
    ],
    default: "off",
};

/// Whether `choice` (as saved for [`LIVE_FEEDBACK`]) turns live feedback on.
pub fn live_on(choice: &str) -> bool {
    choice.trim().eq_ignore_ascii_case("on")
}

/// `choice`'s description in `mode`, or "" for a choice it doesn't have.
pub fn choice_description(mode: &ModeDeclaration, choice: &str) -> &'static str {
    mode.choices
        .iter()
        .find(|(key, _)| *key == choice)
        .map_or("", |(_, what)| what)
}

/// The `tracing-check` mode's choice for a learner.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CheckMode {
    Points,
    Curves,
    Compare,
}

impl CheckMode {
    pub const ALL: [CheckMode; 3] = [CheckMode::Points, CheckMode::Curves, CheckMode::Compare];

    /// The choice's key, as declared in [`TRACING_CHECK`].
    pub fn as_str(self) -> &'static str {
        match self {
            CheckMode::Points => "points",
            CheckMode::Curves => "curves",
            CheckMode::Compare => "compare",
        }
    }

    /// What the choice does, from [`TRACING_CHECK`].
    pub fn description(self) -> &'static str {
        TRACING_CHECK
            .choices
            .iter()
            .find(|(key, _)| *key == self.as_str())
            .map_or("", |(_, what)| what)
    }

    /// The choice named `name`, if it is one.
    fn named(name: &str) -> Option<CheckMode> {
        let name = name.trim();
        CheckMode::ALL
            .into_iter()
            .find(|m| m.as_str().eq_ignore_ascii_case(name))
    }

    /// The choice named `name`, or the default for anything else.
    pub fn parse(name: &str) -> CheckMode {
        CheckMode::named(name).unwrap_or_default()
    }
}

impl Default for CheckMode {
    /// The declaration's default.
    fn default() -> Self {
        CheckMode::named(TRACING_CHECK.default).unwrap_or(CheckMode::Points)
    }
}

/// `localStorage` key that holds `learner`'s choice for `mode`.
pub fn key_for(mode: &ModeDeclaration, learner: &str) -> String {
    format!("blueeel.mode.{}.{learner}", mode.key)
}

/// JavaScript that returns `learner`'s saved choice for `mode`, or "" when
/// there is none or storage is blocked.
pub fn load_choice_js(mode: &ModeDeclaration, learner: &str) -> String {
    format!(
        "try {{ return localStorage.getItem({}) || ''; }} catch (e) {{ return ''; }}",
        js_string(&key_for(mode, learner))
    )
}

/// JavaScript that returns `learner`'s saved check mode choice.
pub fn load_js(learner: &str) -> String {
    load_choice_js(&TRACING_CHECK, learner)
}

/// JavaScript that saves `choice` in `mode` for `learner`; the default is
/// removed, so a learner left on it keeps nothing.
pub fn save_choice_js(mode: &ModeDeclaration, learner: &str, choice: &str) -> String {
    let key = js_string(&key_for(mode, learner));
    if choice == mode.default {
        format!("try {{ localStorage.removeItem({key}); }} catch (e) {{}}")
    } else {
        format!(
            "try {{ localStorage.setItem({key}, {}); }} catch (e) {{}}",
            js_string(choice)
        )
    }
}

/// JavaScript that saves the check mode `mode` for `learner`.
pub fn save_js(learner: &str, mode: CheckMode) -> String {
    save_choice_js(&TRACING_CHECK, learner, mode.as_str())
}

/// Whether the address asks for the modes picker: `?modes` on its own or
/// among other parameters.
pub fn picker_asked(query: &str) -> bool {
    query
        .trim_start_matches('?')
        .split('&')
        .any(|pair| pair == "modes" || pair.starts_with("modes="))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_declaration_matches_the_choices() {
        let keys: Vec<&str> = TRACING_CHECK.choices.iter().map(|(k, _)| *k).collect();
        let modes: Vec<&str> = CheckMode::ALL.iter().map(|m| m.as_str()).collect();
        assert_eq!(keys, modes);
        assert_eq!(TRACING_CHECK.default, CheckMode::default().as_str());
        for m in CheckMode::ALL {
            assert!(!m.description().is_empty(), "{m:?}");
        }
    }

    #[test]
    fn names_round_trip_and_anything_else_is_the_default() {
        for m in CheckMode::ALL {
            assert_eq!(CheckMode::parse(m.as_str()), m);
        }
        assert_eq!(CheckMode::parse(" Curves "), CheckMode::Curves);
        assert_eq!(CheckMode::parse(""), CheckMode::Points);
        assert_eq!(CheckMode::parse("<script>"), CheckMode::Points);
    }

    #[test]
    fn live_feedback_is_off_unless_chosen_and_kept_apart() {
        assert_eq!(LIVE_FEEDBACK.default, "off");
        assert!(live_on("on") && live_on(" On "));
        assert!(!live_on("") && !live_on("off") && !live_on("<script>"));
        let js = save_choice_js(&LIVE_FEEDBACK, "Ada", "on");
        assert!(js.contains(r#"localStorage.setItem("blueeel.mode.live-feedback.Ada", "on")"#));
        assert!(save_choice_js(&LIVE_FEEDBACK, "Ada", "off").contains("removeItem"));
        assert_ne!(
            key_for(&LIVE_FEEDBACK, "Ada"),
            key_for(&TRACING_CHECK, "Ada")
        );
        for (key, _) in LIVE_FEEDBACK.choices {
            assert_ne!(choice_description(&LIVE_FEEDBACK, key), "");
        }
    }

    #[test]
    fn the_link_asks_for_the_picker() {
        assert!(picker_asked("?modes"));
        assert!(picker_asked("?practice=b&modes"));
        assert!(picker_asked("?modes=1"));
        assert!(!picker_asked(""));
        assert!(!picker_asked("?mode"));
        assert!(!picker_asked("?practice=modes"));
    }

    #[test]
    fn a_choice_stays_on_the_device_under_the_learner() {
        let js = save_js("Ada", CheckMode::Compare);
        assert!(
            js.contains(r#"localStorage.setItem("blueeel.mode.tracing-check.Ada", "compare")"#)
        );
        assert!(save_js("Ada", CheckMode::Points).contains("removeItem"));
        assert!(load_js("a\"b").contains(r#""blueeel.mode.tracing-check.a\"b""#));
        for js in [load_js("Ada"), save_js("Ada", CheckMode::Curves)] {
            assert!(!js.contains("fetch") && !js.contains("XMLHttpRequest"));
        }
    }
}
