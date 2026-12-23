//! What the consent banner asks about, read from an app's
//! `docs/privacy.toml` (design_system decision 0001, points 3 and 5): one
//! ask per consent-needing purpose the app uses, with the manifest's own
//! words and the storage keys to remove when the visitor says no.

use crate::ConsentPurpose;
use design_system_privacy::{Kind, Manifest};

/// One purpose the banner asks about.
#[derive(Clone, Debug, PartialEq)]
pub struct ConsentAsk {
    /// The purpose.
    pub purpose: ConsentPurpose,
    /// What it keeps and sends, in the manifest's words: each stored
    /// entry's `why` and each sent entry's `what`.
    pub reasons: Vec<String>,
    /// The storage it uses, `(kind, key)`, removed when it is refused or
    /// withdrawn.
    pub keys: Vec<(Kind, String)>,
}

/// The asks for `manifest`, in [`ConsentPurpose::ALL`] order. Empty when
/// nothing needs consent (entries that are `exempt` never do), and then
/// the banner shows nothing.
pub fn consent_asks(manifest: &Manifest) -> Vec<ConsentAsk> {
    let is = |purpose: ConsentPurpose, entry: design_system_privacy::Purpose| {
        ConsentPurpose::from_purpose(entry) == Some(purpose)
    };
    ConsentPurpose::ALL
        .into_iter()
        .filter_map(|purpose| {
            let stored: Vec<_> = manifest
                .stored
                .iter()
                .filter(|entry| entry.asks_first() && is(purpose, entry.purpose))
                .collect();
            let sent: Vec<_> = manifest
                .sent
                .iter()
                .filter(|entry| entry.asks_first() && is(purpose, entry.purpose))
                .collect();
            if stored.is_empty() && sent.is_empty() {
                return None;
            }
            Some(ConsentAsk {
                purpose,
                reasons: stored
                    .iter()
                    .map(|entry| entry.why.clone())
                    .chain(sent.iter().map(|entry| entry.what.clone()))
                    .collect(),
                keys: stored
                    .iter()
                    .map(|entry| (entry.kind, entry.key.clone()))
                    .collect(),
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const MANIFEST: &str = r#"
app = "Test"
last_changed = "2026-12-22"

[[stored]]
key = "t.theme"
kind = "local_storage"
purpose = "preference"
lifetime = "forever"
why = "Your theme."

[[stored]]
key = "t.ab"
kind = "local_storage"
purpose = "experiment"
lifetime = "forever"
why = "Keeps you on one version."

[[stored]]
key = "t.seen"
kind = "session_storage"
purpose = "measurement"
lifetime = "the tab"
why = "Reports a view once."

[[stored]]
key = "beacon.example"
kind = "script"
purpose = "measurement"
lifetime = "nothing"
why = "Counts page views."
exempt = "aggregate"

[[sent]]
what = "Which version you saw."
to = "us"
why = "To compare versions."
kept = "90 days"
purpose = "measurement"
"#;

    fn manifest(text: &str) -> Manifest {
        Manifest::parse(text).unwrap_or_else(|err| panic!("invalid manifest: {err}"))
    }

    #[test]
    fn one_ask_per_consent_needing_purpose() {
        let asks = consent_asks(&manifest(MANIFEST));
        let purposes: Vec<_> = asks.iter().map(|ask| ask.purpose).collect();
        assert_eq!(
            purposes,
            [ConsentPurpose::Measurement, ConsentPurpose::Experiment]
        );
        // The exempt beacon is not asked about; the sent event is.
        assert_eq!(
            asks[0].reasons,
            ["Reports a view once.", "Which version you saw."]
        );
        assert_eq!(asks[0].keys, [(Kind::SessionStorage, "t.seen".to_string())]);
        assert_eq!(asks[1].keys, [(Kind::LocalStorage, "t.ab".to_string())]);
    }

    #[test]
    fn nothing_to_ask_when_nothing_needs_consent() {
        let text = MANIFEST
            .replace("purpose = \"experiment\"", "purpose = \"preference\"")
            .replace("purpose = \"measurement\"", "purpose = \"necessary\"");
        assert!(consent_asks(&manifest(&text)).is_empty());
    }
}
