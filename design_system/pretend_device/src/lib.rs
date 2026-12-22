//! A pretend device for Rust tests of a Dioxus screen.
//!
//! The screen's components run in a `VirtualDom` with no browser. Each
//! script they run with `document::eval` is answered from a table, as if
//! the device had saved it, and kept so a test can check what was saved.
//! A test presses buttons and fills fields by their words, and reads the
//! screen by role and name, so it reads like the Playwright test it
//! replaces:
//!
//! ```
//! use design_system_pretend_device::Screen;
//! use dioxus::prelude::*;
//!
//! #[component]
//! fn Counter() -> Element {
//!     let mut count = use_signal(|| 0);
//!     rsx! {
//!         h1 { "Count {count}" }
//!         button { onclick: move |_| count += 1, "Add one" }
//!     }
//! }
//!
//! let mut screen = Screen::new(Counter, (), &[]);
//! screen.click("Add one");
//! screen.assert_role("heading", "Count 1");
//! ```
//!
//! Tests only: add it as a dev-dependency. The Dioxus internals it leans
//! on are listed in its README, for whoever upgrades Dioxus.

mod device;
mod elements;
mod roles;
mod screen;

pub use roles::Named;
pub use screen::{Screen, assert_has};
