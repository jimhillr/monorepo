//! The page's locale in a Dioxus app.

use dioxus::prelude::*;

use crate::I18n;

/// Gives every component below the page's locale, starting from `first`. An
/// app calls it once, at its root. Set the signal it returns when a locale's
/// files have arrived and every `tr!` shows them.
pub fn use_i18n_provider(first: impl FnOnce() -> I18n) -> Signal<I18n> {
    use_context_provider(|| Signal::new(first()))
}

/// The page's locale, or `en-US` in an app without [`use_i18n_provider`]. A
/// component that calls it renders again when the locale changes. It keeps
/// no hook state, so it may be called in a loop or a condition.
#[must_use]
pub fn use_i18n() -> I18n {
    try_consume_context::<Signal<I18n>>().map_or_else(I18n::en_us, |current| current())
}
