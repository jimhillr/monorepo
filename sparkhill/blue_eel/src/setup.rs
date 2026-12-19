//! Learner setup links (sparkhill decision 0004): a domain expert's link
//! from the experts' pages, `#setup=v1;tracing-check=curves;...`, opened
//! on a learner's device. The choices are in the address's fragment, which
//! the browser never sends anywhere, and are read by
//! `sparkhill_tracing::setup_link`, which keeps only the modes Blue Eel
//! declares. The setup prompt (`components/setup_prompt.rs`) asks which
//! learner they are for and saves them where the settings panel saves
//! modes (`modes.rs`). Nothing leaves the device (SPRK-006).

use crate::modes;
use crate::progress::{DEFAULT_LEARNER, LEARNER_KEY, SESSION_LEARNER, learner_name};

pub use sparkhill_tracing::setup_link::Setup;

/// JavaScript that returns the address's fragment, `#` and all.
pub const READ_FRAGMENT_JS: &str = "return window.location.hash || '';";

/// JavaScript that waits for the fragment to change, as it does when a
/// setup link is opened in a tab Blue Eel is already open in, and returns
/// the new one.
pub const NEXT_FRAGMENT_JS: &str = "await new Promise((done) => window.addEventListener('hashchange', done, { once: true })); return window.location.hash || '';";

/// JavaScript that takes the fragment off the address once the link has
/// been answered, so a reload or a shared screenshot doesn't carry it.
pub const CLEAR_FRAGMENT_JS: &str = "try { history.replaceState(history.state, '', window.location.pathname + window.location.search); } catch (e) {}";

/// JavaScript that returns, as JSON, the names of the learners this device
/// keeps anything for: the current one, and each name in a progress,
/// place or mode key (`progress.rs`, `place.rs`, `modes.rs`).
pub fn known_learners_js() -> String {
    let current = crate::progress::js_string(LEARNER_KEY);
    format!(
        r"try {{
  const names = [localStorage.getItem({current}) || ''];
  for (let i = 0; i < localStorage.length; i++) {{
    const key = localStorage.key(i) || '';
    let m = key.match(/^blueeel\.(?:progress|mode)\.[^.]+\.([^#]+)/) || key.match(/^blueeel\.place\.(.+)$/);
    if (m) names.push(m[1]);
  }}
  return JSON.stringify(names);
}} catch (e) {{ return '[]'; }}"
    )
}

/// The learners in `known_learners_js`'s answer, each once, the current
/// learner first and the rest by name, with the default learner when
/// there is nobody else.
pub fn known_learners(answer: &str) -> Vec<String> {
    let found: Vec<String> = serde_json::from_str(answer).unwrap_or_default();
    let mut names: Vec<String> = Vec::new();
    for (i, name) in found.iter().enumerate() {
        // The first is the current learner, blank for the default one.
        if i > 0 && name.trim().is_empty() {
            continue;
        }
        // A session learner is kept by ID, not by a name to pick.
        if name.trim_start().starts_with(SESSION_LEARNER) {
            continue;
        }
        let name = learner_name(name);
        if !names.contains(&name) {
            names.push(name);
        }
    }
    if let Some((_, rest)) = names.split_first_mut() {
        rest.sort_by_key(|name| name.to_lowercase());
    } else {
        names.push(DEFAULT_LEARNER.to_string());
    }
    names
}

/// The scripts that save `setup`'s choices for `learner`, one per mode.
pub fn save_js(setup: &Setup, learner: &str) -> Vec<String> {
    let learner = learner_name(learner);
    setup
        .choices
        .iter()
        .map(|(mode, choice)| modes::save_choice_js(mode, &learner, choice))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::modes::{LETTER_SET, TRACING_CHECK};

    #[test]
    fn the_current_learner_comes_first_and_nobody_twice() {
        assert_eq!(
            known_learners(r#"["Bo", "zed", "Ada", "Bo", "", "Ada"]"#),
            vec!["Bo", "Ada", "zed"]
        );
        // No name saved: the default learner, as the settings panel has it.
        assert_eq!(
            known_learners(r#"["", "Ada"]"#),
            vec![DEFAULT_LEARNER, "Ada"]
        );
        assert_eq!(known_learners("not json"), vec![DEFAULT_LEARNER]);
        assert_eq!(known_learners("[]"), vec![DEFAULT_LEARNER]);
    }

    #[test]
    fn a_session_learner_kept_by_id_is_not_offered_by_name() {
        assert_eq!(known_learners(r#"["Ada", "@l1", "Bo"]"#), vec!["Ada", "Bo"]);
    }

    #[test]
    fn a_setup_is_saved_where_the_settings_panel_saves_modes() {
        let setup = Setup::parse("#setup=v1;tracing-check=curves;letters=ideal;admin=on")
            .expect("a setup link");
        assert_eq!(
            save_js(&setup, " Ada "),
            vec![
                modes::save_choice_js(&TRACING_CHECK, "Ada", "curves"),
                modes::save_choice_js(&LETTER_SET, "Ada", "v2"),
            ]
        );
    }

    #[test]
    fn the_learner_scan_reads_only_blue_eel_keys() {
        let js = known_learners_js();
        assert!(js.contains(r#"localStorage.getItem("blueeel.learner")"#));
        assert!(js.contains("blueeel\\.(?:progress|mode)"));
        assert!(!js.contains("fetch"));
    }
}
