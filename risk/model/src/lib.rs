//! The threat model: the `docs/threat.toml` each project keeps, with its
//! entries in `docs/risks/`, and the rules
//! (THR-001 to THR-015) that hold it to `standards/docs/security.md`.
//! THR-004 (drift) reads the matches of the cost check's shared detectors
//! in `standards/radar/detectors.toml`, through `cost_model`. The design is in
//! `risk/docs/plans/2026-11-threat-check.md`.
//!
//! No I/O: callers read the files and pass their text in, so pane, the eval
//! engine and the deep review can use the same rules.

mod date;
mod drift;
mod endpoints;
mod entries;
mod finding;
mod live;
mod live_check;
mod repo_files;
mod rules;
pub mod security_txt;
mod summary;
mod surfaces;
mod threat_file;

pub use date::Date;
pub use drift::check_drift;
pub use entries::{EntryText, ModelText, RISKS_DIR, is_model_file};
pub use finding::{Code, Finding};
pub use live::{Account, LiveFinding, Model, PagesProject, Probe, Target, check_live, targets};
pub use live_check::LiveCheck;
pub use repo_files::{inventory_of, inventory_reads};
pub use rules::{
    Context, REQUIRED_HEADERS, REVIEW_MAX_DAYS, THREAT_FILE, Workflow, check_project,
    parse_setting_ids, workflow_secrets,
};
pub use summary::{
    Change, FilePair, ModelPair, NEEDS_HUMAN_LABEL, SECURITY_LABEL, Summary, is_security_file,
    summarize,
};
pub use surfaces::{
    Deployable, Domain, EndpointRow, Host, IacHost, Inventory, LiveAccessApp, LiveAccount,
    LivePages, LiveWorker, Sources, inventory, parse_wrangler, url_host,
};
pub use threat_file::{
    Access, Auth, Data, Endpoint, Flow, Kind, Secret, Stride, Surface, Threat, ThreatFile, Where,
    parse_threat_file,
};
