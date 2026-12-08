//! Pure `genai` domain logic: per-vendor capability and model profiles,
//! six-day credit pacing math, and per-task worker model selection.
//!
//! No filesystem, network, or subprocess I/O lives in this crate.

pub mod pacing;
pub mod profile;
pub mod task_model;

pub use pacing::{
    ACTOR_OVERFLOW_CAP, DEFAULT_T7, FIVE_HOUR_HOLD_THRESHOLD, FORGE_WRITER_CAP, PacingDecision,
    PacingError, PacingInput, PacingMode, PacingStatus, WindowStatus, conservative_slots,
    evaluate_pacing, parse_rfc3339_utc_secs,
};
pub use profile::{
    AgentProfile, AuthMethod, CapabilitiesConfig, ModelConfig, ProfileError, ProfileStatus,
    TelemetryMode, WorkspaceIsolation, detect_vendor, parse_profile, validate_profile,
};
pub use task_model::{ModelRecommendation, TaskComplexity, TaskSummary, recommend_worker_model};
