//! Modes: switches a domain expert sets for one learner, with no git
//! (decision 0018 in `standards/docs/decisions/`). Blue Eel declares one,
//! `tracing-check`, from the tracing accuracy plan
//! (`docs/plans/2026-12-tracing-accuracy.md`, design section 4).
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

/// `localStorage` key that holds `learner`'s choice for the mode.
pub fn mode_key(learner: &str) -> String {
    format!("blueeel.mode.{}.{learner}", TRACING_CHECK.key)
}

/// JavaScript that returns `learner`'s saved choice, or "" when there is
/// none or storage is blocked.
pub fn load_js(learner: &str) -> String {
    format!(
        "try {{ return localStorage.getItem({}) || ''; }} catch (e) {{ return ''; }}",
        js_string(&mode_key(learner))
    )
}

/// JavaScript that saves `mode` for `learner`; the default is removed, so
/// a learner left on it keeps nothing.
pub fn save_js(learner: &str, mode: CheckMode) -> String {
    let key = js_string(&mode_key(learner));
    if mode == CheckMode::default() {
        format!("try {{ localStorage.removeItem({key}); }} catch (e) {{}}")
    } else {
        format!(
            "try {{ localStorage.setItem({key}, {}); }} catch (e) {{}}",
            js_string(mode.as_str())
        )
    }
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
