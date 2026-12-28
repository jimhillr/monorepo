//! The envelope every event travels in, with the `CloudEvents` 1.0 field
//! names, and one Rust type for each event type.
//!
//! A new event type is a new [`EventType`], a new struct and a new arm of
//! [`Data`]; the compiler then finds every place that has to know it.

use std::num::NonZeroU64;

use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::Value;

use crate::field::{Branch, CommitId, EventId, Link};
use crate::paths::Paths;
use crate::time::Time;

/// The `CloudEvents` version of the envelope.
pub const SPEC_VERSION: &str = "1.0";

/// The most an event's JSON may be. The fields' own limits keep a real one
/// near 700 bytes, and a landing's changed paths add at most
/// [`crate::paths::MAX_PATHS_BYTES`].
pub const MAX_EVENT_BYTES: usize = 4096;

/// What happened.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum EventType {
    /// A person or the reviewer account approved a change's newest commit.
    #[serde(rename = "forge.change.approved")]
    ChangeApproved,
    /// A reviewer asked for changes.
    #[serde(rename = "forge.change.changes_requested")]
    ChangesRequested,
    /// The merger put a change on `main`.
    #[serde(rename = "forge.change.landed")]
    ChangeLanded,
    /// Someone closed a change without landing it.
    #[serde(rename = "forge.change.closed")]
    ChangeClosed,
    /// Every check on a change's newest commit has finished.
    #[serde(rename = "forge.checks.finished")]
    ChecksFinished,
}

impl EventType {
    /// Every type, for listings and checks.
    pub const ALL: [Self; 5] = [
        Self::ChangeApproved,
        Self::ChangesRequested,
        Self::ChangeLanded,
        Self::ChangeClosed,
        Self::ChecksFinished,
    ];

    /// The name in an event's `type`.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::ChangeApproved => "forge.change.approved",
            Self::ChangesRequested => "forge.change.changes_requested",
            Self::ChangeLanded => "forge.change.landed",
            Self::ChangeClosed => "forge.change.closed",
            Self::ChecksFinished => "forge.checks.finished",
        }
    }
}

/// Who saw it happen.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Source {
    /// The merger itself, the same whichever forge holds the change.
    #[serde(rename = "forge/merger")]
    Merger,
    /// GitHub, by its webhook.
    #[serde(rename = "forge/github")]
    GitHub,
    /// GitLab, by its webhook.
    #[serde(rename = "forge/gitlab")]
    GitLab,
}

impl Source {
    /// Whether this source may say that. Only the merger lands changes, so
    /// only it says one landed; what people and checks do, a forge says.
    #[must_use]
    pub fn may_say(self, kind: EventType) -> bool {
        (self == Self::Merger) == (kind == EventType::ChangeLanded)
    }
}

/// Whether a change's checks passed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ChecksState {
    Passed,
    Failed,
}

/// A change (a pull request or merge request) that landed on `main`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Landed {
    /// The change's number on the forge that holds it.
    pub number: u64,
    /// The commit on `main`, the same on every forge.
    pub commit: CommitId,
    /// The change's page.
    pub link: Link,
    /// Its place in the order things landed: the gate adds one for each
    /// commit it puts on `main`, so the larger is the newer. A number can
    /// be missing (a change from a fork has no event).
    pub seq: NonZeroU64,
    /// The files it changed, or the folders they are in. `None` when the
    /// gate couldn't tell: treat it as a change to everything.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub changed: Option<Paths>,
}

/// A change a person did something to: approved, asked for changes, closed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Change {
    pub number: u64,
    /// The change's newest commit when it happened.
    pub head: CommitId,
    pub link: Link,
}

/// A change whose checks all finished.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Checks {
    pub number: u64,
    /// The commit the checks ran on.
    pub head: CommitId,
    pub state: ChecksState,
    pub link: Link,
}

/// An event's `data`, one shape for each [`EventType`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Data {
    ChangeApproved(Change),
    ChangesRequested(Change),
    ChangeLanded(Landed),
    ChangeClosed(Change),
    ChecksFinished(Checks),
}

impl Data {
    /// The type this data belongs to.
    #[must_use]
    pub fn kind(&self) -> EventType {
        match self {
            Self::ChangeApproved(_) => EventType::ChangeApproved,
            Self::ChangesRequested(_) => EventType::ChangesRequested,
            Self::ChangeLanded(_) => EventType::ChangeLanded,
            Self::ChangeClosed(_) => EventType::ChangeClosed,
            Self::ChecksFinished(_) => EventType::ChecksFinished,
        }
    }

    fn read(kind: EventType, value: Value) -> Result<Self, String> {
        Ok(match kind {
            EventType::ChangeApproved => Self::ChangeApproved(from(value)?),
            EventType::ChangesRequested => Self::ChangesRequested(from(value)?),
            EventType::ChangeLanded => Self::ChangeLanded(from(value)?),
            EventType::ChangeClosed => Self::ChangeClosed(from(value)?),
            EventType::ChecksFinished => Self::ChecksFinished(from(value)?),
        })
    }

    fn write(&self) -> serde_json::Result<Value> {
        match self {
            Self::ChangeApproved(d) | Self::ChangesRequested(d) | Self::ChangeClosed(d) => {
                serde_json::to_value(d)
            }
            Self::ChangeLanded(d) => serde_json::to_value(d),
            Self::ChecksFinished(d) => serde_json::to_value(d),
        }
    }
}

fn from<T: DeserializeOwned>(value: Value) -> Result<T, String> {
    serde_json::from_value(value).map_err(|e| format!("data: {e}"))
}

/// The envelope as JSON holds it, before `data` is read by its type.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Envelope {
    specversion: String,
    id: EventId,
    source: Source,
    #[serde(rename = "type")]
    kind: EventType,
    time: Time,
    subject: Branch,
    data: Value,
}

/// One event. Reading one checks every field, so code that holds an
/// `Event` holds a good one.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "Envelope", into = "Envelope")]
pub struct Event {
    id: EventId,
    source: Source,
    time: Time,
    subject: Branch,
    data: Data,
}

impl Event {
    /// An event from its parts.
    ///
    /// # Errors
    ///
    /// A source that can't say this ([`Source::may_say`]), or a landing
    /// whose ID isn't [`Event::landed_id`] of its commit.
    pub fn new(
        id: EventId,
        source: Source,
        time: Time,
        subject: Branch,
        data: Data,
    ) -> Result<Self, String> {
        if !source.may_say(data.kind()) {
            return Err(format!("this source can't say {}", data.kind().name()));
        }
        if let Data::ChangeLanded(landed) = &data
            && id != Self::landed_id(&landed.commit)
        {
            return Err("a landing's ID is `landed:` and its commit on main".into());
        }
        Ok(Self {
            id,
            source,
            time,
            subject,
            data,
        })
    }

    /// The merger's own event for a change it put on `main`. Its ID comes
    /// from the commit, so telling the hub twice is harmless.
    ///
    /// # Errors
    ///
    /// Never for parts that hold; the checks are [`Event::new`]'s.
    pub fn landed(time: Time, subject: Branch, landed: Landed) -> Result<Self, String> {
        Self::new(
            Self::landed_id(&landed.commit),
            Source::Merger,
            time,
            subject,
            Data::ChangeLanded(landed),
        )
    }

    /// The one ID a landing of `commit` has.
    #[must_use]
    pub fn landed_id(commit: &CommitId) -> EventId {
        EventId::landed(commit)
    }

    #[must_use]
    pub fn id(&self) -> &EventId {
        &self.id
    }

    #[must_use]
    pub fn source(&self) -> Source {
        self.source
    }

    #[must_use]
    pub fn time(&self) -> Time {
        self.time
    }

    /// The branch it is about.
    #[must_use]
    pub fn subject(&self) -> &Branch {
        &self.subject
    }

    #[must_use]
    pub fn data(&self) -> &Data {
        &self.data
    }

    #[must_use]
    pub fn kind(&self) -> EventType {
        self.data.kind()
    }

    /// Reads an event from JSON.
    ///
    /// # Errors
    ///
    /// JSON over [`MAX_EVENT_BYTES`], an unknown type or field, or a field
    /// that doesn't hold. The message never repeats the text it was given.
    pub fn from_json(text: &str) -> Result<Self, String> {
        if text.len() > MAX_EVENT_BYTES {
            return Err(format!("an event is at most {MAX_EVENT_BYTES} bytes"));
        }
        serde_json::from_str(text).map_err(|e| {
            // serde quotes the text it was given; a caller may log this.
            let message = e.to_string();
            let safe = message
                .split(['`', '"'])
                .next()
                .unwrap_or_default()
                .trim_end();
            format!("not an event: {safe}")
        })
    }

    /// The event as JSON.
    ///
    /// # Errors
    ///
    /// Only what `serde_json` can fail on, which these types never hit.
    pub fn to_json(&self) -> Result<String, String> {
        serde_json::to_string(self).map_err(|e| e.to_string())
    }
}

impl TryFrom<Envelope> for Event {
    type Error = String;

    fn try_from(e: Envelope) -> Result<Self, String> {
        if e.specversion != SPEC_VERSION {
            return Err("specversion must be 1.0".into());
        }
        let data = Data::read(e.kind, e.data)?;
        Self::new(e.id, e.source, e.time, e.subject, data)
    }
}

impl From<Event> for Envelope {
    fn from(e: Event) -> Self {
        Self {
            specversion: SPEC_VERSION.into(),
            kind: e.kind(),
            // A struct of numbers and checked strings always serializes.
            data: e.data.write().unwrap_or_default(),
            id: e.id,
            source: e.source,
            time: e.time,
            subject: e.subject,
        }
    }
}

#[cfg(test)]
#[path = "event_tests.rs"]
mod tests;
