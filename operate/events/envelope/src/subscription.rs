//! What a subscription says. Each one is a file in the project that
//! listens, `<project>/subscriptions/<name>.toml` (the format is in
//! `operate/docs/subscription-format.md`), built into the hub, so every
//! listener is reviewed and visible.

use serde::{Deserialize, Serialize};

use crate::event::EventType;

/// The longest an event may wait for others to go with it, in seconds.
pub const MAX_WAIT_SECONDS: u32 = 600;
/// The most events one delivery may hold.
pub const MAX_BATCH_EVENTS: u32 = 100;
/// What the name of every signing secret ends with (secrets decision 0003).
pub const SECRET_SUFFIX: &str = "_WEBHOOK_SECRET";

/// One listener.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Subscription {
    /// `<project>/<name>`, its key everywhere.
    pub key: String,
    pub description: String,
    /// The event types it asked for.
    pub types: Vec<EventType>,
    /// Off: the hub sends it nothing and keeps no place for it.
    pub on: bool,
    pub deliver: Deliver,
    pub batch: Batch,
}

/// How its events reach it. Either way it can also read the log itself.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Deliver {
    /// Never pushed: it reads events after its place when it runs.
    Pull,
    /// A Worker on our account, over a service binding of the hub's.
    Binding {
        binding: String,
        path: String,
        secret: String,
    },
    /// Anything else, over public HTTPS.
    Https { url: String, secret: String },
}

impl Deliver {
    /// The name of the secret that signs its deliveries.
    #[must_use]
    pub fn secret(&self) -> Option<&str> {
        match self {
            Self::Pull => None,
            Self::Binding { secret, .. } | Self::Https { secret, .. } => Some(secret),
        }
    }
}

/// How events are put together into one delivery.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Batch {
    /// Wait this long after the oldest unsent event for more to join it.
    pub wait_seconds: u32,
    /// Send at once when this many are waiting; the most in one delivery.
    pub max_events: u32,
}

impl Default for Batch {
    fn default() -> Self {
        Self {
            wait_seconds: 0,
            max_events: 50,
        }
    }
}

#[cfg(feature = "files")]
pub use files::{check_all, parse};

#[cfg(feature = "files")]
mod files {
    use std::collections::BTreeMap;

    use super::{
        Batch, Deliver, Deserialize, EventType, MAX_BATCH_EVENTS, MAX_WAIT_SECONDS, SECRET_SUFFIX,
        Subscription,
    };

    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    struct File {
        name: String,
        description: String,
        types: Vec<EventType>,
        #[serde(default)]
        state: State,
        #[serde(default)]
        deliver: Option<DeliverTable>,
        #[serde(default)]
        batch: Batch,
    }

    #[derive(Deserialize, Default, PartialEq)]
    #[serde(rename_all = "snake_case")]
    enum State {
        #[default]
        On,
        Off,
    }

    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    struct DeliverTable {
        binding: Option<String>,
        path: Option<String>,
        url: Option<String>,
        secret: String,
    }

    fn kebab(text: &str) -> bool {
        !text.is_empty()
            && text.len() <= 60
            && !text.starts_with('-')
            && !text.ends_with('-')
            && text
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
    }

    fn upper_snake(text: &str) -> bool {
        text.starts_with(|c: char| c.is_ascii_uppercase())
            && text
                .bytes()
                .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'_')
    }

    fn plain_path(path: &str) -> bool {
        path.starts_with('/')
            && path
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"/._-".contains(&b))
    }

    /// A public HTTPS address with a host name, a path and nothing else.
    fn plain_https(url: &str) -> bool {
        let Some((host, path)) = url
            .strip_prefix("https://")
            .and_then(|rest| rest.split_once('/'))
        else {
            return false;
        };
        let name = host.contains('.')
            && host.ends_with(|c: char| c.is_ascii_lowercase())
            && host
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b".-".contains(&b));
        name && plain_path(&format!("/{path}"))
    }

    fn read_deliver(table: Option<DeliverTable>) -> Result<Deliver, String> {
        let Some(t) = table else {
            return Ok(Deliver::Pull);
        };
        if !upper_snake(&t.secret) || !t.secret.ends_with(SECRET_SUFFIX) {
            return Err(format!(
                "deliver.secret names a Worker secret ending in {SECRET_SUFFIX}, never its value"
            ));
        }
        match (t.binding, t.path, t.url) {
            (Some(binding), Some(path), None) => {
                if !upper_snake(&binding) {
                    return Err("deliver.binding is a service binding's name, like INBOX".into());
                }
                if !plain_path(&path) {
                    return Err("deliver.path is a path like /events".into());
                }
                Ok(Deliver::Binding {
                    binding,
                    path,
                    secret: t.secret,
                })
            }
            (None, None, Some(url)) => {
                if !plain_https(&url) {
                    return Err("deliver.url is a plain https:// address with a path".into());
                }
                Ok(Deliver::Https {
                    url,
                    secret: t.secret,
                })
            }
            _ => Err("deliver needs `binding` and `path`, or `url`, and not both".into()),
        }
    }

    /// Reads `<project>/subscriptions/<stem>.toml`.
    ///
    /// # Errors
    ///
    /// What is wrong with the file.
    pub fn parse(project: &str, stem: &str, text: &str) -> Result<Subscription, String> {
        let file: File = toml::from_str(text).map_err(|e| e.message().to_string())?;
        if file.name != stem {
            return Err(format!("name must be the file's name, `{stem}`"));
        }
        if !kebab(stem) {
            return Err("name is kebab-case, at most 60 characters".into());
        }
        if file.description.trim().is_empty() {
            return Err("description says who listens and why".into());
        }
        let mut types = file.types;
        types.sort_unstable();
        let asked = types.len();
        types.dedup();
        if types.is_empty() || types.len() != asked {
            return Err("types lists each event type it wants, once".into());
        }
        if file.batch.wait_seconds > MAX_WAIT_SECONDS {
            return Err(format!("batch.wait_seconds is at most {MAX_WAIT_SECONDS}"));
        }
        if !(1..=MAX_BATCH_EVENTS).contains(&file.batch.max_events) {
            return Err(format!("batch.max_events is 1 to {MAX_BATCH_EVENTS}"));
        }
        Ok(Subscription {
            key: format!("{project}/{stem}"),
            description: file.description,
            types,
            on: file.state == State::On,
            deliver: read_deliver(file.deliver)?,
            batch: file.batch,
        })
    }

    /// What is wrong across every subscription together: each signs with a
    /// secret of its own.
    #[must_use]
    pub fn check_all(all: &[Subscription]) -> Vec<String> {
        let mut by_secret: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
        for s in all {
            if let Some(secret) = s.deliver.secret() {
                by_secret.entry(secret).or_default().push(&s.key);
            }
        }
        by_secret
            .into_iter()
            .filter(|(_, keys)| keys.len() > 1)
            .map(|(secret, keys)| {
                format!(
                    "{} share {secret}: each subscription has a secret of its own",
                    keys.join(" and ")
                )
            })
            .collect()
    }
}

#[cfg(all(test, feature = "files"))]
#[path = "subscription_tests.rs"]
mod tests;
