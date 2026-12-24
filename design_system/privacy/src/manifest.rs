//! `<project>/docs/privacy.toml`: everything an app stores in the browser,
//! sends, and which services process it (design_system decision 0001,
//! point 3). The privacy page is built from it, and `chores consent check`
//! will keep it true.

use design_system_i18n::{Message, msg};
use serde::Deserialize;

/// An app's privacy manifest.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Manifest {
    /// The app's name as visitors know it, such as "Bear Down".
    pub app: String,
    /// When the manifest last changed, `YYYY-MM-DD`. The page shows the
    /// later of this and the shared text's date.
    pub last_changed: String,
    /// A note for an app made for learners; most apps have none.
    #[serde(default)]
    pub children: Option<String>,
    /// What the app keeps in the browser.
    #[serde(default)]
    pub stored: Vec<Stored>,
    /// What the browser sends, and where.
    #[serde(default)]
    pub sent: Vec<Sent>,
    /// The services that process it.
    #[serde(default, rename = "vendor")]
    pub vendors: Vec<Vendor>,
}

/// One key or script kept on the visitor's device.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Stored {
    /// The storage key, or the script's host.
    pub key: String,
    /// Where it lives.
    pub kind: Kind,
    /// Who sets it: `us` or a vendor's name.
    #[serde(default = "us")]
    pub set_by: String,
    /// Why it is there, from the closed list.
    pub purpose: Purpose,
    /// How long it is kept, in words ("until you clear it").
    pub lifetime: String,
    /// Whether it leaves the device.
    #[serde(default)]
    pub leaves_device: bool,
    /// What it is for, in words a visitor reads.
    pub why: String,
    /// `aggregate` for cookieless, first-party, aggregate measurement that
    /// stays on without asking (decision 0001, point 6).
    #[serde(default)]
    pub exempt: Option<Exempt>,
}

/// One kind of data the browser sends.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Sent {
    /// What is sent.
    pub what: String,
    /// The service that receives it.
    pub to: String,
    /// Why, in words a visitor reads.
    pub why: String,
    /// How long it is kept.
    pub kept: String,
    /// Why it is there, from the closed list.
    pub purpose: Purpose,
    /// True when only counts are ever published.
    #[serde(default)]
    pub counts_only: bool,
    /// As for [`Stored::exempt`].
    #[serde(default)]
    pub exempt: Option<Exempt>,
}

/// A service that processes the app's data.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Vendor {
    /// Its name, such as "Cloudflare".
    pub name: String,
    /// What it does for the app.
    pub role: String,
    /// Where it keeps data.
    pub location: String,
}

/// Where a stored entry lives.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    LocalStorage,
    SessionStorage,
    Cookie,
    IndexedDb,
    Script,
}

impl Kind {
    /// How the page names it.
    pub fn label(self) -> Message {
        match self {
            Kind::LocalStorage => msg::DS_PRIVACY_KIND_LOCAL_STORAGE,
            Kind::SessionStorage => msg::DS_PRIVACY_KIND_SESSION_STORAGE,
            Kind::Cookie => msg::DS_PRIVACY_KIND_COOKIE,
            Kind::IndexedDb => msg::DS_PRIVACY_KIND_INDEXED_DB,
            Kind::Script => msg::DS_PRIVACY_KIND_SCRIPT,
        }
    }
}

/// Why an entry exists (decision 0001, point 1).
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Purpose {
    /// The site can't work without it.
    Necessary,
    /// A choice the visitor made on purpose.
    Preference,
    /// Counting how the site is used.
    Measurement,
    /// Testing one version of the page against another.
    Experiment,
    /// Recording sessions to find problems.
    Replay,
}

/// Why an entry that would need consent doesn't.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Exempt {
    /// Cookieless, first-party and reported only in aggregate.
    Aggregate,
}

/// Whether an entry with this purpose and exemption asks first.
pub fn asks_first(purpose: Purpose, exempt: Option<Exempt>) -> bool {
    matches!(
        purpose,
        Purpose::Measurement | Purpose::Experiment | Purpose::Replay
    ) && exempt.is_none()
}

impl Stored {
    /// Whether the visitor is asked before it is stored.
    pub fn asks_first(&self) -> bool {
        asks_first(self.purpose, self.exempt)
    }
}

impl Sent {
    /// Whether the visitor is asked before it is sent.
    pub fn asks_first(&self) -> bool {
        asks_first(self.purpose, self.exempt)
    }
}

fn us() -> String {
    "us".to_string()
}

impl Manifest {
    /// Reads a `privacy.toml`.
    ///
    /// # Errors
    ///
    /// When the text isn't a valid manifest.
    pub fn parse(text: &str) -> Result<Manifest, toml::de::Error> {
        toml::from_str(text)
    }
}

impl Manifest {
    /// A short fingerprint of the entries that ask first, which the consent
    /// answer (`jimhillr.consent.v1`) keeps, so adding or changing one asks
    /// the visitor again (decision 0001, point 5). It is FNV-1a 64 over
    /// `purpose key` lines for stored entries and `purpose what` lines for
    /// sent ones, sorted, as 16 hex digits. Wording elsewhere in the manifest
    /// doesn't change it.
    pub fn consent_hash(&self) -> String {
        let mut lines: Vec<String> = self
            .stored
            .iter()
            .filter(|entry| entry.asks_first())
            .map(|entry| format!("stored {:?} {}", entry.purpose, entry.key))
            .chain(
                self.sent
                    .iter()
                    .filter(|entry| entry.asks_first())
                    .map(|entry| format!("sent {:?} {}", entry.purpose, entry.what)),
            )
            .collect();
        lines.sort();
        let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
        for byte in lines.join("\n").bytes() {
            hash ^= u64::from(byte);
            hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
        }
        format!("{hash:016x}")
    }
}

#[cfg(test)]
mod consent_hash_tests {
    use super::Manifest;

    const BASE: &str = r#"
app = "Test"
last_changed = "2026-12-20"

[[stored]]
key = "t.pref"
kind = "local_storage"
purpose = "preference"
lifetime = "forever"
why = "A choice."

[[stored]]
key = "t.ab"
kind = "local_storage"
purpose = "experiment"
lifetime = "forever"
why = "An arm."
"#;

    fn hash(text: &str) -> String {
        Manifest::parse(text)
            .unwrap_or_else(|err| panic!("invalid manifest: {err}"))
            .consent_hash()
    }

    #[test]
    fn only_entries_that_ask_first_change_it() {
        let base = hash(BASE);
        assert_eq!(base.len(), 16);
        assert_eq!(base, hash(&BASE.replace("A choice.", "Another choice.")));
        assert_eq!(base, hash(&BASE.replace("t.pref", "t.other")));
        assert_ne!(base, hash(&BASE.replace("t.ab", "t.arm")));
        assert_ne!(
            base,
            hash(&BASE.replace("purpose = \"experiment\"", "purpose = \"measurement\""))
        );
    }
}
