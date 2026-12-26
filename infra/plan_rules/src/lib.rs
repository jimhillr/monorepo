//! How to read an OpenTofu plan: which differences count and what they
//! touch, in names only. Shared by the `infra` CLI and the job runner's
//! Container (`operate/job_runner`), so a plan means the same on both.

pub mod hidden;
pub mod plan;
pub mod rulesets;
pub mod summary;
