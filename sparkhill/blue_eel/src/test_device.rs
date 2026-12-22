//! Blue Eel on the pretend device: the shared test crate
//! ([`design_system_pretend_device`](../../../design_system/pretend_device/README.md))
//! runs the app's components in a `VirtualDom` with no browser, answers its
//! JavaScript from a table and presses its buttons by their words. This
//! file adds only what is Blue Eel's own: the whole app opened at a path.

pub use design_system_pretend_device::{Screen, assert_has};
use dioxus::prelude::*;
use std::rc::Rc;

/// The whole app (header, menu and the page) opened at `path`.
#[component]
pub fn AppAt(path: String) -> Element {
    use_hook(|| {
        dioxus::history::provide_history_context(Rc::new(crate::query_history::QueryKeeping(
            Rc::new(dioxus::history::MemoryHistory::with_initial_path(&path)),
        )));
    });
    rsx! { crate::Router::<crate::Route> {} }
}

/// The app opened at `path` on a device that answers `answers`.
pub fn app_at(path: &str, answers: &[(String, String)]) -> Screen {
    Screen::new(
        AppAt,
        AppAtProps {
            path: path.to_string(),
        },
        answers,
    )
}
