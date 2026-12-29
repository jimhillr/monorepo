//! The license audit's rules (LIC-001 to LIC-007,
//! standards/docs/licenses.md), with no I/O. `chores licenses` and the job
//! runner's Container (`operate/job_runner`) both use them, so a pull request
//! and the daily audit judge a license the same way.

#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

pub mod assets;
pub mod audit;
pub mod built;
pub mod lockfile;
pub mod npm;
pub mod policy;
pub mod report;
pub mod spdx;
#[cfg(test)]
mod tests;

use anyhow::Result;
use serde::Serialize;

pub use audit::{Audit, Entry, Finding, Lockfiles, audit};

/// The files under audit: a clone on disk, or a commit in a bare repository.
pub trait Repo {
    /// Every tracked path, from the repo's root.
    fn tracked(&self) -> &[String];

    /// A file's text, or `None` when there is no such file.
    ///
    /// # Errors
    ///
    /// When the file is there but can't be read as text.
    fn read(&self, path: &str) -> Result<Option<String>>;

    /// Whether `path` is a file.
    fn has(&self, path: &str) -> bool;
}

/// One third-party package in one lockfile.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Package {
    pub ecosystem: &'static str,
    pub name: String,
    pub version: String,
    /// The SPDX expression the package declares, if any.
    pub license: Option<String>,
    /// Built into what we ship: reachable from the workspace through
    /// normal dependencies (cargo), or not `dev` (npm). Only the summary and
    /// the notices read it, never a finding.
    pub shipped: bool,
    /// Who builds it in: the packages that ask for it other than for fuzzing
    /// or their own tests, and every one of our own crates that asks for it
    /// at all. Empty when nothing we build can hold it (LIC-007).
    pub built_by: Vec<String>,
}
