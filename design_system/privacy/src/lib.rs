//! The standard privacy page (design_system decision 0001, points 8 and 9).
//!
//! Every jimhillr app serves the same policy at `/privacy` on its own
//! origin: the shared text in `docs/privacy/policy.md`, with the app's name
//! and its `docs/privacy.toml` tables filled in. This crate builds that page
//! as static HTML at build time, so it reads with JavaScript off and needs
//! no route in the app (WEB-201), and any app, Dioxus or not, can write it.
//!
//! ```ignore
//! let manifest = design_system_privacy::Manifest::parse(&toml)?;
//! std::fs::write("public/privacy.html", design_system_privacy::page(&manifest, "/privacy.css"))?;
//! std::fs::write("public/privacy.css", design_system_privacy::STYLESHEET)?;
//! ```

mod manifest;
mod render;

pub use manifest::{Exempt, Kind, Manifest, Purpose, Sent, Stored, Vendor, asks_first};
pub use render::{CONTACT, OPERATOR, POLICY_CHANGED, STYLESHEET, body, page};
