//! Forgetting a learner on this device: **Forget this learner** on the
//! Practice settings page (`components/settings_form.rs`) removes the
//! learner's name and everything Blue Eel keeps under it in this browser's
//! `localStorage`, so a shared classroom or family tablet doesn't keep a
//! child's name and practice for good.
//!
//! What is kept per learner, and so removed:
//!
//! - `blueeel.progress.<level>.<learner>` and `...#<sequence>` (`progress.rs`)
//! - `blueeel.place.<learner>` (`place.rs`)
//! - `blueeel.mode.<mode>.<learner>` (`modes.rs`)
//! - `blueeel.share.<learner>` (`share.rs`)
//! - `blueeel.learner`, when it names this learner (`progress::LEARNER_KEY`)
//!
//! A learner sharing with an expert stops sharing first (`share::STOP`),
//! which deletes what was shared; once the sharing key is gone nothing
//! could stop it. A signed-in learner's data on Blue Eel's server is
//! separate (sparkhill rights phase 2).

use crate::progress::{LEARNER_KEY, js_string};

/// Whether `key` holds something of `learner`'s. [`forget_js`] runs the
/// same test in the browser.
#[cfg(test)]
#[must_use]
pub fn belongs(key: &str, learner: &str) -> bool {
    if key == format!("blueeel.place.{learner}") || key == format!("blueeel.share.{learner}") {
        return true;
    }
    for prefix in ["blueeel.progress.", "blueeel.mode."] {
        let Some(rest) = key.strip_prefix(prefix) else {
            continue;
        };
        let Some((_, who)) = rest.split_once('.') else {
            continue;
        };
        // A sequence's progress is kept as `<learner>#<sequence>`.
        if who == learner
            || (prefix == "blueeel.progress."
                && who
                    .strip_prefix(learner)
                    .is_some_and(|s| s.starts_with('#')))
        {
            return true;
        }
    }
    false
}

/// JavaScript that returns `"true"` when `learner` shares with an expert
/// from this device (`share.rs` keeps `{"key": ..., "on": true}`), so
/// sharing has to stop before the learner is forgotten.
#[must_use]
pub fn sharing_js(learner: &str) -> String {
    format!(
        "try {{ const s = JSON.parse(localStorage.getItem({}) || 'null'); return s && s.key && s.on ? 'true' : 'false'; }} catch (e) {{ return 'false'; }}",
        js_string(&crate::share::storage_key(learner))
    )
}

/// JavaScript that removes every key [`belongs`] to `learner`, and the
/// saved name when it is theirs, and returns how many keys it removed.
#[must_use]
pub fn forget_js(learner: &str) -> String {
    format!(
        r"let removed = 0;
try {{
  const learner = {learner};
  const mine = (key) => {{
    if (key === 'blueeel.place.' + learner || key === 'blueeel.share.' + learner) return true;
    for (const prefix of ['blueeel.progress.', 'blueeel.mode.']) {{
      if (!key.startsWith(prefix)) continue;
      const rest = key.slice(prefix.length);
      const dot = rest.indexOf('.');
      if (dot < 0) continue;
      const who = rest.slice(dot + 1);
      if (who === learner || (prefix === 'blueeel.progress.' && who.startsWith(learner + '#'))) return true;
    }}
    return false;
  }};
  const keys = [];
  for (let i = 0; i < localStorage.length; i++) {{
    const key = localStorage.key(i) || '';
    if (mine(key)) keys.push(key);
  }}
  const current = localStorage.getItem({current});
  if (current === learner) keys.push({current});
  for (const key of keys) {{ localStorage.removeItem(key); removed++; }}
}} catch (e) {{}}
return String(removed);",
        learner = js_string(learner),
        current = js_string(LEARNER_KEY),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_key_kept_for_a_learner_belongs_to_them() {
        for key in [
            "blueeel.progress.letter.Ada",
            "blueeel.progress.word.Ada#hi,fun",
            "blueeel.place.Ada",
            "blueeel.mode.tracing-check.Ada",
            "blueeel.mode.live-feedback.Ada",
            "blueeel.share.Ada",
        ] {
            assert!(belongs(key, "Ada"), "{key}");
        }
    }

    #[test]
    fn other_learners_and_device_settings_are_kept() {
        for key in [
            "blueeel.progress.letter.Adam",
            "blueeel.progress.letter.Bo",
            "blueeel.place.Ad",
            "blueeel.place.Adam",
            "blueeel.mode.tracing-check.Adam",
            "blueeel.share.Ada Lovelace",
            "blueeel.learner",
            "blueeel.technique",
            "blueeel.sequence",
            "blueeel.role",
            "blueeel.learner_session",
            "blueeel.progress.letter.@ada-id",
        ] {
            assert!(!belongs(key, "Ada"), "{key}");
        }
    }

    #[test]
    fn a_name_with_dots_or_quotes_is_matched_whole() {
        assert!(belongs("blueeel.progress.letter.A. O'Brien", "A. O'Brien"));
        assert!(belongs("blueeel.mode.font.A. O'Brien", "A. O'Brien"));
        assert!(!belongs("blueeel.progress.letter.A. O'Brien", "O'Brien"));
        let js = forget_js("O'Brien \"Bo\"");
        assert!(js.contains(r#"const learner = "O'Brien \"Bo\"";"#), "{js}");
    }

    #[test]
    fn the_saved_name_goes_only_when_it_is_theirs() {
        let js = forget_js("Ada");
        assert!(js.contains(r#"localStorage.getItem("blueeel.learner")"#));
        assert!(
            js.contains("if (current === learner) keys.push(\"blueeel.learner\")"),
            "{js}"
        );
    }

    #[test]
    fn sharing_is_read_from_the_learner_s_share_key() {
        assert!(sharing_js("Ada").contains(r#"localStorage.getItem("blueeel.share.Ada")"#));
    }
}
