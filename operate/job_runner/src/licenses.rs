//! The daily license audit (LIC-001 to LIC-007): every crate, npm package
//! and font in the repo against `standards/licenses.toml`. Its report
//! ([`crate::problems`]) is for pane's "Licenses" light.
//!
//! The rules are `chores/license_rules`, which `chores licenses` runs on
//! pull requests too.

/// Where the latest report is kept.
pub const REPORT_KEY: &str = "reports/licenses.json";
