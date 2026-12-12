//! The one-tap light/dark switch an app puts in its header, instead of an
//! Appearance picker in the footer (Jim, 2026-12-05). Promoted from Bear
//! Down's masthead toggle so every app shows the same control.
//!
//! ```ignore
//! use design_system_dioxus::SchemeToggle;
//!
//! rsx! { header { SchemeToggle {} } }
//! ```
//!
//! Without a saved choice the page follows `prefers-color-scheme`; a tap
//! saves the opposite of what is showing. It keeps the saved theme and
//! accessible mode, and shares its state with every other control through
//! [`use_theme`](crate::use_theme).

use dioxus::prelude::*;

use crate::{Choice, Icon, IconName, set_theme, use_theme};

/// What the toggle shows and does for the scheme on screen: its icon, its
/// caption, its accessible name and the scheme a tap saves.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Face {
    icon: IconName,
    caption: &'static str,
    label: &'static str,
    next: &'static str,
}

/// The face for a saved `scheme` (`light`, `dark` or `system`), where
/// `system_dark` is whether the device prefers dark.
fn face(scheme: &str, system_dark: bool) -> Face {
    let dark = match scheme {
        "dark" => true,
        "light" => false,
        _ => system_dark,
    };
    if dark {
        Face {
            icon: IconName::Sun,
            caption: "Light",
            label: "Switch to light mode",
            next: "light",
        }
    } else {
        Face {
            icon: IconName::Moon,
            caption: "Dark",
            label: "Switch to dark mode",
            next: "dark",
        }
    }
}

/// A button that flips between light and dark. `default_theme` is used only
/// before the saved choice has been read (desktop and server renders); in
/// the browser the saved theme is kept.
#[component]
pub fn SchemeToggle(#[props(default, into)] default_theme: String) -> Element {
    let choice = use_theme();
    let current = choice.read().clone().unwrap_or(Choice {
        theme: default_theme,
        scheme: "system".into(),
        a11y: "system".into(),
    });
    let shown = face(&current.scheme, system_prefers_dark());
    rsx! {
        button {
            r#type: "button",
            class: "ds-scheme-toggle",
            aria_label: "{shown.label}",
            onclick: move |_| {
                set_theme(
                    choice,
                    Choice {
                        scheme: shown.next.into(),
                        ..current.clone()
                    },
                );
            },
            Icon { name: shown.icon }
            "{shown.caption}"
        }
    }
}

#[cfg(target_arch = "wasm32")]
fn system_prefers_dark() -> bool {
    web_sys::window()
        .and_then(|w| w.match_media("(prefers-color-scheme: dark)").ok().flatten())
        .is_some_and(|m| m.matches())
}

#[cfg(not(target_arch = "wasm32"))]
fn system_prefers_dark() -> bool {
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_saved_scheme_wins_over_the_device() {
        assert_eq!(face("dark", false).next, "light");
        assert_eq!(face("light", true).next, "dark");
    }

    #[test]
    fn without_a_saved_scheme_it_follows_the_device() {
        assert_eq!(face("system", true).caption, "Light");
        assert_eq!(face("system", false).caption, "Dark");
    }

    #[test]
    fn the_name_says_what_a_tap_does() {
        assert_eq!(face("dark", false).label, "Switch to light mode");
        assert_eq!(face("light", false).label, "Switch to dark mode");
    }
}
