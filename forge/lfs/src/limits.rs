//! The store's limits, read from `lfs.toml` (forge decision 0021 points 3
//! and 5).

use serde::Deserialize;

/// The committed `lfs.toml`.
pub const LFS_TOML: &str = include_str!("../lfs.toml");

/// How big one object and the whole store may get.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Limits {
    /// The largest object accepted, in bytes.
    pub max_object_bytes: u64,
    /// The most bytes the store may hold; uploads past it are refused.
    pub quota_bytes: u64,
    /// The most objects one batch request may name.
    pub max_batch_objects: usize,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct File {
    limits: Limits,
}

impl Limits {
    /// Reads the `[limits]` table of an `lfs.toml`.
    pub fn from_toml(text: &str) -> Result<Self, String> {
        toml::from_str::<File>(text)
            .map(|file| file.limits)
            .map_err(|e| format!("lfs.toml: {e}"))
    }

    /// The limits in the committed `lfs.toml`.
    pub fn committed() -> Result<Self, String> {
        Self::from_toml(LFS_TOML)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn committed_limits_match_the_decision() {
        let limits = Limits::committed().expect("lfs.toml parses");
        assert_eq!(limits.max_object_bytes, 95_000_000);
        assert_eq!(limits.quota_bytes, 8_000_000_000);
    }

    #[test]
    fn unknown_keys_are_refused() {
        let err = Limits::from_toml(
            "[limits]\nmax_object_bytes = 1\nquota_bytes = 2\nmax_batch_objects = 3\nquota = 4\n",
        );
        assert!(err.is_err());
    }
}
