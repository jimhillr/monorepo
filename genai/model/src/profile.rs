//! Per-agent capability and model profile schema (`genai/agents/*.toml`).

use std::fmt;

use serde::{Deserialize, Serialize};

/// Lifecycle status of a vendor agent profile.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProfileStatus {
    Active,
    Experimental,
    Deprecated,
}

/// How the vendor harness reports credit or rate-limit telemetry.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TelemetryMode {
    Metered,
    ManualOrConservative,
}

/// How parallel worker workspaces are isolated from one another.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WorkspaceIsolation {
    GitWorktree,
    SessionClone,
}

/// How agent sessions authenticate to forges.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AuthMethod {
    SecretsDeviceLogin,
    GithubAppAndCreds,
}

impl AuthMethod {
    /// Return the `snake_case` name of this auth method.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::SecretsDeviceLogin => "secrets_device_login",
            Self::GithubAppAndCreds => "github_app_and_creds",
        }
    }
}

/// Model assignments and inheritance caveats for a vendor.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ModelConfig {
    pub orchestrator_mode: String,
    pub orchestrator_planning_model: String,
    pub orchestrator_execution_model: String,
    pub worker_complex_model: String,
    pub worker_simple_model: String,
    pub inherit_caveat: String,
}

/// Operational capabilities and ceilings for a vendor.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CapabilitiesConfig {
    pub telemetry_mode: TelemetryMode,
    pub supports_six_day_pacing: bool,
    pub workspace_isolation: WorkspaceIsolation,
    pub auth_method: AuthMethod,
    pub forge_writer_cap: usize,
    pub actor_overflow_cap: usize,
    pub skill_discovery_path: String,
}

/// Complete capability and model profile for one AI coding agent vendor.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AgentProfile {
    pub id: String,
    pub display_name: String,
    pub status: ProfileStatus,
    pub last_reviewed: String,
    pub adapter_doc: String,
    pub startup_skill: String,
    pub models: ModelConfig,
    pub capabilities: CapabilitiesConfig,
}

/// Error returned when parsing or validating an agent profile fails.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProfileError(String);

impl ProfileError {
    fn new(message: impl Into<String>) -> Self {
        Self(message.into())
    }
}

impl fmt::Display for ProfileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for ProfileError {}

/// Parse and validate an agent profile TOML string.
///
/// # Errors
///
/// Returns `ProfileError` if TOML parsing fails or any field violates the
/// `genai/agents/` schema invariants.
pub fn parse_profile(expected_id: Option<&str>, text: &str) -> Result<AgentProfile, ProfileError> {
    let profile: AgentProfile = toml::from_str(text)
        .map_err(|e| ProfileError::new(format!("invalid profile TOML: {e}")))?;
    validate_profile(&profile, expected_id)?;
    Ok(profile)
}

/// Validate an [`AgentProfile`] against `genai/agents/` schema invariants.
///
/// # Errors
///
/// Returns `ProfileError` if `id`, `last_reviewed`, required strings, or
/// concurrency caps are out of range.
pub fn validate_profile(
    profile: &AgentProfile,
    expected_id: Option<&str>,
) -> Result<(), ProfileError> {
    if !is_valid_id(&profile.id) {
        return Err(ProfileError::new(format!(
            "profile id {:?} must be lowercase alphanumeric/underscore/hyphen starting with a letter",
            profile.id
        )));
    }
    if let Some(expected) = expected_id
        && profile.id != expected
    {
        return Err(ProfileError::new(format!(
            "profile id {:?} does not match filename stem {:?}",
            profile.id, expected
        )));
    }
    validate_non_empty_fields(profile)?;
    if !is_valid_date(&profile.last_reviewed) {
        return Err(ProfileError::new(format!(
            "last_reviewed {:?} must be a valid YYYY-MM-DD date",
            profile.last_reviewed
        )));
    }
    validate_caps(&profile.capabilities)
}

fn validate_non_empty_fields(profile: &AgentProfile) -> Result<(), ProfileError> {
    let required = [
        ("display_name", &profile.display_name),
        ("adapter_doc", &profile.adapter_doc),
        ("startup_skill", &profile.startup_skill),
        (
            "models.orchestrator_mode",
            &profile.models.orchestrator_mode,
        ),
        (
            "models.orchestrator_planning_model",
            &profile.models.orchestrator_planning_model,
        ),
        (
            "models.orchestrator_execution_model",
            &profile.models.orchestrator_execution_model,
        ),
        (
            "models.worker_complex_model",
            &profile.models.worker_complex_model,
        ),
        (
            "models.worker_simple_model",
            &profile.models.worker_simple_model,
        ),
        ("models.inherit_caveat", &profile.models.inherit_caveat),
        (
            "capabilities.skill_discovery_path",
            &profile.capabilities.skill_discovery_path,
        ),
    ];
    for (name, value) in required {
        if value.trim().is_empty() {
            return Err(ProfileError::new(format!("{name} must not be empty")));
        }
    }
    Ok(())
}

fn validate_caps(caps: &CapabilitiesConfig) -> Result<(), ProfileError> {
    if caps.forge_writer_cap == 0 || caps.forge_writer_cap > 5 {
        return Err(ProfileError::new(format!(
            "capabilities.forge_writer_cap ({}) must be between 1 and 5",
            caps.forge_writer_cap
        )));
    }
    if caps.actor_overflow_cap > 4 {
        return Err(ProfileError::new(format!(
            "capabilities.actor_overflow_cap ({}) must be at most 4",
            caps.actor_overflow_cap
        )));
    }
    Ok(())
}

/// Detect the active agent vendor from environment/filesystem markers.
pub fn detect_vendor(antigravity_present: bool, claude_present: bool) -> Option<&'static str> {
    if antigravity_present {
        Some("antigravity")
    } else if claude_present {
        Some("claude")
    } else {
        None
    }
}

fn is_valid_id(id: &str) -> bool {
    let mut chars = id.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    first.is_ascii_lowercase()
        && chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' || c == '-')
}

fn is_valid_date(date: &str) -> bool {
    let b = date.as_bytes();
    if b.len() != 10 || b[4] != b'-' || b[7] != b'-' {
        return false;
    }
    let digits = b[0..4].iter().chain(&b[5..7]).chain(&b[8..10]);
    if !digits.copied().all(|c| c.is_ascii_digit()) {
        return false;
    }
    let month: u8 = date[5..7].parse().unwrap_or(0);
    let day: u8 = date[8..10].parse().unwrap_or(0);
    (1..=12).contains(&month) && (1..=31).contains(&day)
}

#[cfg(test)]
mod tests {
    use super::*;

    const ANTIGRAVITY_TOML: &str = include_str!("../../agents/antigravity.toml");
    const CLAUDE_TOML: &str = include_str!("../../agents/claude.toml");

    #[test]
    fn committed_profiles_parse_and_validate() -> Result<(), ProfileError> {
        let anti = parse_profile(Some("antigravity"), ANTIGRAVITY_TOML)?;
        assert_eq!(anti.id, "antigravity");
        assert_eq!(anti.models.worker_complex_model, "pro");
        assert_eq!(anti.models.worker_simple_model, "flash");
        assert_eq!(anti.capabilities.forge_writer_cap, 5);
        assert_eq!(anti.capabilities.actor_overflow_cap, 4);

        let claude = parse_profile(Some("claude"), CLAUDE_TOML)?;
        assert_eq!(claude.id, "claude");
        assert_eq!(claude.models.worker_complex_model, "opus");
        assert_eq!(claude.models.worker_simple_model, "sonnet");
        assert_eq!(claude.capabilities.telemetry_mode, TelemetryMode::Metered);
        Ok(())
    }

    #[test]
    fn rejects_mismatched_id_bad_date_and_caps_over_budget() {
        let mismatch = parse_profile(Some("claude"), ANTIGRAVITY_TOML);
        assert!(mismatch.is_err());

        let bad_date = ANTIGRAVITY_TOML.replace("2026-12-06", "2026-13-06");
        assert!(parse_profile(Some("antigravity"), &bad_date).is_err());

        let over_cap = ANTIGRAVITY_TOML.replace("forge_writer_cap = 5", "forge_writer_cap = 6");
        assert!(parse_profile(Some("antigravity"), &over_cap).is_err());

        let over_actor =
            ANTIGRAVITY_TOML.replace("actor_overflow_cap = 4", "actor_overflow_cap = 5");
        assert!(parse_profile(Some("antigravity"), &over_actor).is_err());

        let zero_cap = ANTIGRAVITY_TOML.replace("forge_writer_cap = 5", "forge_writer_cap = 0");
        assert!(parse_profile(Some("antigravity"), &zero_cap).is_err());
    }

    #[test]
    fn rejects_empty_fields_and_unknown_keys() {
        let empty = ANTIGRAVITY_TOML.replace(
            "worker_complex_model = \"pro\"",
            "worker_complex_model = \"\"",
        );
        assert!(parse_profile(Some("antigravity"), &empty).is_err());

        let unknown = format!("{ANTIGRAVITY_TOML}\nextra_field = \"nope\"\n");
        assert!(parse_profile(Some("antigravity"), &unknown).is_err());
    }

    #[test]
    fn detects_vendor_priority_order() {
        assert_eq!(detect_vendor(true, false), Some("antigravity"));
        assert_eq!(detect_vendor(true, true), Some("antigravity"));
        assert_eq!(detect_vendor(false, true), Some("claude"));
        assert_eq!(detect_vendor(false, false), None);
    }
}
