//! Where each learner is in the course, kept in the browser's
//! `localStorage` beside their progress (`progress.rs`), so **Begin** on the
//! home page opens the level they reached, and a level they finished but
//! didn't press **Go** on still says they are ready for the next one.

use crate::Route;
use crate::progress::js_string;
use serde::{Deserialize, Serialize};

/// A learner's level, and whether they have finished it with the current
/// technique (but not yet pressed **Go**).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Place {
    pub level: String,
    pub finished: bool,
}

impl Place {
    /// Practising `level`, not finished.
    pub fn at(level: &str) -> Self {
        Place {
            level: level.to_string(),
            finished: false,
        }
    }

    /// `level` finished with the current technique.
    pub fn finished(level: &str) -> Self {
        Place {
            level: level.to_string(),
            finished: true,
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

    /// Where **Begin** goes for a learner at this place.
    pub fn route(&self) -> Route {
        level_route(&self.level).unwrap_or(Route::Letter {})
    }
}

/// `localStorage` key for `learner`'s place.
pub fn key(learner: &str) -> String {
    format!("blueeel.place.{learner}")
}

/// JavaScript that forgets `learner`'s place, once they have graduated, so
/// **Begin** starts the course again.
pub fn clear_js(key: &str) -> String {
    format!(
        "try {{ localStorage.removeItem({}); }} catch (e) {{}}",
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
    fn begin_opens_the_level_the_learner_reached() {
        let saved = serde_json::to_string(&Place::at("word")).unwrap_or_default();
        let place = Place::parse(&saved);
        assert_eq!(place.as_ref().map(Place::route), Some(Route::Word {}));
        assert_eq!(Place::finished("capital").route(), Route::Capital {});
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
