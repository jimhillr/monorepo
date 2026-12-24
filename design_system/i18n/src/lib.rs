//! Translated text for every app (`design_system` decision 0002).
//!
//! Every text a person reads is a message in a [Fluent](https://projectfluent.org)
//! file. `en-US` is written by hand in `locales/en-US/<feature>.ftl` and
//! compiled in; each other locale is loaded at run time and falls back along
//! its chain (`es-MX`, `es`, `en-US`) message by message.
//! `design_system_i18n_build` turns each `en-US` message into a [`Message`]
//! constant, so a misspelt id or a missing argument fails to compile:
//!
//! ```
//! use design_system_i18n::{I18n, msg, tr_in};
//!
//! let i18n = I18n::en_us();
//! assert_eq!(tr_in!(i18n, msg::DS_FOOTER_BY, app = "Bear Down"), "Bear Down by jimhillr");
//! ```
//!
//! ```compile_fail
//! # use design_system_i18n::{I18n, msg, tr_in};
//! tr_in!(I18n::en_us(), msg::DS_FOOTER_BY); // `app` is missing
//! ```
//!
//! ```compile_fail
//! # use design_system_i18n::{I18n, msg, tr_in};
//! tr_in!(I18n::en_us(), msg::DS_FOOTER_BYE, app = "Bear Down"); // no such message
//! ```
//!
//! In a Dioxus app (the `dioxus` feature) `tr!` reads the page's locale from
//! [`use_i18n`], so it needs no first argument. How an app adds its own
//! messages is in `design_system/docs/i18n.md`.

// The generated code names this crate from the outside, as an app's does.
extern crate self as design_system_i18n;

#[cfg(feature = "dioxus")]
mod hook;
mod i18n;
mod label;
mod locale;
mod message;
mod tagged;

/// The shared components' messages: `locales/en-US/`, one constant each.
/// Every id starts with `ds-`, so no app's message can take its place.
pub mod msg {
    include!(concat!(env!("OUT_DIR"), "/messages.rs"));
}

pub use fluent_bundle::FluentValue as Value;
#[cfg(feature = "dioxus")]
pub use hook::{use_i18n, use_i18n_provider};
pub use i18n::{I18n, LoadError};
pub use label::Label;
pub use locale::{Direction, Locale, UnknownLocale};
pub use message::{Catalog, Message, Part};
pub use tagged::tagged;
