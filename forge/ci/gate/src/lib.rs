//! The `jimhillr-gate` CI job (forge decision 0004), in Rust (Jim,
//! 2026-11-29: "Everything should be rust").
//!
//! The frozen bootstrap in `jim.hill.r/forge-ci` builds this crate from one
//! commit of main and runs it with `standards/reviewers.toml` from the same
//! commit, never the copy in the change being checked, so a merge request
//! can't weaken the gate that checks it.
//!
//! The gate passes only when an open change into main has the checked
//! commit as its head, and every (domain, project) cell it touches has an
//! approval after that head from someone holding that domain's role over a
//! scope containing the project (or a human holding it opened the change).
//! Machine accounts never count. Anything else, an API error included,
//! fails closed.
//!
//! The rules are pure ([`policy`], [`gitlab`], [`github`], [`checks`]) so the tests
//! check them without a network; `main.rs` reads the host's API.

#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

pub mod checks;
pub mod ci_paths;
pub mod dependabot;
pub mod generated;
pub mod github;
pub mod gitlab;
pub mod planes;
pub mod policy;

/// Every way the gate says no.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GateError(pub String);

impl std::fmt::Display for GateError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for GateError {}

pub type Result<T> = std::result::Result<T, GateError>;

pub(crate) fn no<T>(why: impl Into<String>) -> Result<T> {
    Err(GateError(why.into()))
}
