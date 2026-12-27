//! `docs/privacy.toml`: what the portal is sent, where it goes and how long
//! it stays. The `/privacy` page is built from it, so the page and the
//! manifest can't disagree. The format is the design system's
//! (`design_system/privacy`), read here without its page builder, which the
//! Worker doesn't need.

use serde::Deserialize;

/// The committed `docs/privacy.toml`.
pub const PRIVACY_TOML: &str = include_str!("../docs/privacy.toml");

/// The parts of the manifest the page shows.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Manifest {
    /// When it last changed, `YYYY-MM-DD`.
    pub last_changed: String,
    pub sent: Vec<Sent>,
    #[serde(rename = "vendor")]
    pub vendors: Vec<Vendor>,
}

/// One kind of data the browser sends.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Sent {
    pub what: String,
    pub to: String,
    pub why: String,
    pub kept: String,
}

/// A company that handles it for us.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Vendor {
    pub name: String,
    pub role: String,
    pub location: String,
}

impl Manifest {
    /// The committed manifest.
    ///
    /// # Errors
    /// When `docs/privacy.toml` is malformed (its test fails first).
    pub fn committed() -> Result<Self, String> {
        toml::from_str(PRIVACY_TOML).map_err(|e| e.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_manifest_names_both_companies() -> Result<(), String> {
        let manifest = Manifest::committed()?;
        let names: Vec<&str> = manifest.vendors.iter().map(|v| v.name.as_str()).collect();
        assert_eq!(names, ["Cloudflare", "Stripe"]);
        assert_ne!(manifest.sent.len(), 0);
        Ok(())
    }

    /// The page says the browser keeps nothing; a stored entry would make
    /// that false.
    #[test]
    fn the_portal_keeps_nothing_in_the_browser() -> Result<(), String> {
        let table: toml::Table = PRIVACY_TOML.parse().map_err(|e| format!("{e}"))?;
        assert!(!table.contains_key("stored"));
        Ok(())
    }
}
