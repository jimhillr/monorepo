//! Where each learner is in the course, kept in the browser's
//! `localStorage` beside their progress (`progress.rs`), so **Carry on** on
//! the home page opens the level they reached, and a level they finished but
//! didn't press **Go** on still says they are ready for the next one.
//!
//! The place also holds the technique round the learner is on (Tracing,
//! then Pattern, then Freeform), so learners sharing a tablet each keep
//! their own; the technique in Settings is only where a level starts.

use crate::Route;
use crate::progress::js_string;
use crate::technique::Technique;
use serde::{Deserialize, Serialize};

/// A learner's level, the technique round they are on in it (`None`: the
/// one chosen in Settings), and whether they have finished it with that
/// technique (but not yet pressed **Go**).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Place {
    pub level: String,
    #[serde(default)]
    pub round: Option<String>,
    pub finished: bool,
}

impl Place {
    /// Starting `level`, with the technique chosen in Settings (what a
    /// place saved before rounds were kept reads as).
    #[cfg(test)]
    pub fn at(level: &str) -> Self {
        Place {
            level: level.to_string(),
            round: None,
            finished: false,
        }
    }

    /// Practicing `level` with `technique`.
    pub fn round(level: &str, technique: Technique) -> Self {
        Place {
            level: level.to_string(),
            round: Some(technique.as_str().to_string()),
            finished: false,
        }
    }

    /// `level` finished with `technique`.
    pub fn finished(level: &str, technique: Technique) -> Self {
        Place {
            level: level.to_string(),
            round: Some(technique.as_str().to_string()),
            finished: true,
        }
    }

    /// The technique this place practices `level` with, if it is at
    /// `level` and on a round of its own.
    pub fn technique_in(&self, level: &str) -> Option<Technique> {
        if self.level == level {
            self.round.as_deref().and_then(Technique::parse)
        } else {
            None
        }
    }

    /// The saved place `load_js` returned, if it names a level.
    pub fn parse(saved: &str) -> Option<Self> {
        serde_json::from_str::<Place>(saved)
            .ok()
            .filter(|place| level_route(&place.level).is_some())
    }

    /// JavaScript that saves this place under `key`.
    pub fn save_js(&self, key: &str) -> String {
        let json = serde_json::to_string(self).unwrap_or_default();
        format!(
            "try {{ localStorage.setItem({}, {}); }} catch (e) {{}}",
            js_string(key),
            js_string(&json)
        )
    }

    /// Where the home page's main button goes for a learner at this place.
    pub fn route(&self) -> Route {
        level_route(&self.level).unwrap_or(Route::Letter {})
    }

    /// The home page's main button for a learner at this place
    /// (sparkhill decision 0008 item 1): **Carry on** with the level
    /// they reached.
    pub fn carry_on(&self) -> &'static str {
        match self.level.as_str() {
            "word" => "Carry on with words",
            "capital" => "Carry on with capitals",
            _ => "Carry on with letters",
        }
    }
}

/// `localStorage` key for `learner`'s place.
pub fn key(learner: &str) -> String {
    format!("blueeel.place.{learner}")
}

/// JavaScript that forgets `learner`'s place, once they have graduated, so
/// the home page offers **Try a letter** again.
pub fn clear_js(key: &str) -> String {
    format!(
        "try {{ localStorage.removeItem({}); }} catch (e) {{}}",
        js_string(key)
    )
}

/// JavaScript that puts the learner back on the technique chosen in
/// Settings, as when a teacher picks a new one there.
pub fn reset_round_js(key: &str) -> String {
    format!(
        "try {{ const k = {}; const p = JSON.parse(localStorage.getItem(k) || 'null'); \
         if (p) {{ p.round = null; p.finished = false; localStorage.setItem(k, JSON.stringify(p)); }} }} catch (e) {{}}",
        js_string(key)
    )
}

/// The practice page for a level's name.
fn level_route(level: &str) -> Option<Route> {
    match level {
        "letter" => Some(Route::Letter {}),
        "word" => Some(Route::Word {}),
        "capital" => Some(Route::Capital {}),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn carry_on_opens_the_level_the_learner_reached() {
        let saved = serde_json::to_string(&Place::at("word")).unwrap_or_default();
        let place = Place::parse(&saved);
        assert_eq!(place.as_ref().map(Place::route), Some(Route::Word {}));
        assert_eq!(
            place.as_ref().map(Place::carry_on),
            Some("Carry on with words")
        );
        assert_eq!(Place::at("letter").carry_on(), "Carry on with letters");
        assert_eq!(Place::at("capital").carry_on(), "Carry on with capitals");
        assert_eq!(
            Place::finished("capital", Technique::Pattern).route(),
            Route::Capital {}
        );
    }

    #[test]
    fn two_learners_on_one_device_keep_their_own_technique_round() {
        // Ada moved on to Pattern in the letters; Bo has only started.
        let ada = Place::round("letter", Technique::Pattern);
        let bo = Place::at("letter");
        assert_ne!(key("Ada"), key("Bo"));
        let ada = Place::parse(&serde_json::to_string(&ada).unwrap_or_default());
        let bo = Place::parse(&serde_json::to_string(&bo).unwrap_or_default());
        assert_eq!(
            ada.as_ref().and_then(|p| p.technique_in("letter")),
            Some(Technique::Pattern)
        );
        assert_eq!(bo.as_ref().and_then(|p| p.technique_in("letter")), None);
        // A round belongs to its level: the words start from Settings.
        assert_eq!(ada.and_then(|p| p.technique_in("word")), None);
    }

    #[test]
    fn a_place_saved_before_rounds_still_reads() {
        let old = Place::parse("{\"level\":\"word\",\"finished\":false}");
        assert_eq!(old, Some(Place::at("word")));
    }

    #[test]
    fn nothing_saved_or_bad_data_opens_the_letters() {
        assert_eq!(Place::parse(""), None);
        assert_eq!(
            Place::parse("{\"level\":\"moon\",\"finished\":false}"),
            None
        );
        assert_eq!(Place::parse("not json"), None);
    }

    #[test]
    fn places_are_kept_per_learner_and_quoted_safely() {
        assert_eq!(key("Ada"), "blueeel.place.Ada");
        let js = Place::at("word").save_js(&key("O'Brien \"Bo\""));
        assert!(js.contains("\"blueeel.place.O'Brien \\\"Bo\\\"\""));
        assert!(clear_js(&key("Ada")).contains("removeItem(\"blueeel.place.Ada\")"));
    }
}
