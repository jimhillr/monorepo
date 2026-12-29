//! A learner session is only practice (sparkhill decision 0007 item 5),
//! whatever address the tablet is on. The grown-up opened their own pages
//! before handing it over, so Back can still reach them, and none of them
//! has a way back to the letters. While a learner is practicing, such a
//! page draws nothing and the learner's practice takes its place.

use crate::learner_session::Phase;
use crate::{LastPractice, Route, way_back};
use dioxus::prelude::*;

/// Whether `route` has nothing for the learner practicing in `phase`:
/// anything but a practice page, Home, or the end of the course.
fn astray(phase: &Phase, route: &Route) -> bool {
    matches!(phase, Phase::Locked { .. })
        && !way_back::is_practice(route)
        && !matches!(route, Route::Congratulations {})
}

/// Opens the practice page last open in this tab in place of a page that
/// has nothing for the learner. It replaces that page in the history, so
/// Back never lands on it again. Answers whether it is doing so.
pub fn use_only_practice(phase: &Phase, route: Route) -> bool {
    let last_practice = use_context::<LastPractice>().0;
    let astray = astray(phase, &route);
    // On the route too: one Back after another opens practice each time.
    use_effect(use_reactive!(|(route, astray)| {
        if astray && !way_back::is_practice(&route) {
            navigator().replace(last_practice.peek().clone());
        }
    }));
    astray
}
