//! The gate's word that a commit landed on `main`, signed by the Standard
//! Webhooks rules the event hub uses.
//!
//! `forge` owns this contract. The hub's landing event doesn't carry `seq`
//! or the targets yet, so this body is a stand-in for it until
//! `deploy/docs/issues/deploy-phase-1-events.md`.

use events_envelope::CommitId;
use events_envelope::webhook::Secret;
use serde::{Deserialize, Serialize};

use crate::name::{Seq, TargetName};
use crate::target::Wanted;

/// The most bytes a body may have.
pub const MAX_BODY: usize = 64 * 1024;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Merged {
    pub seq: Seq,
    pub commit: CommitId,
    /// The targets this commit changed.
    pub targets: Vec<Changed>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Changed {
    pub target: TargetName,
    /// The targets this commit also changed that must be live first.
    #[serde(default)]
    pub after: Vec<TargetName>,
}

/// The three Standard Webhooks headers.
#[derive(Debug, Clone, Copy)]
pub struct Signed<'a> {
    pub id: &'a str,
    pub timestamp: &'a str,
    pub signature: &'a str,
}

/// Why an event is refused.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Refused {
    /// The gate didn't sign it, or not in the last five minutes.
    Unsigned,
    /// The gate signed something this service doesn't understand.
    Unreadable(String),
}

impl Merged {
    /// Reads an event, but only after its signature holds. `now` is in
    /// seconds.
    ///
    /// # Errors
    ///
    /// [`Refused`]: nothing in the body may be acted on.
    pub fn read(
        secret: &Secret,
        signed: Signed<'_>,
        body: &str,
        now: u64,
    ) -> Result<Self, Refused> {
        secret
            .verify(signed.id, signed.timestamp, signed.signature, body, now)
            .map_err(|_| Refused::Unsigned)?;
        let event: Self =
            serde_json::from_str(body).map_err(|e| Refused::Unreadable(e.to_string()))?;
        let circular = event.targets.iter().any(|c| c.after.contains(&c.target));
        if circular {
            return Err(Refused::Unreadable("a target can't wait for itself".into()));
        }
        Ok(event)
    }

    /// What each target is asked for.
    pub fn wanted(&self) -> impl Iterator<Item = (&TargetName, Wanted)> {
        self.targets.iter().map(|changed| {
            let wanted = Wanted {
                seq: self.seq,
                commit: self.commit.clone(),
                needs: changed
                    .after
                    .iter()
                    .map(|t| (t.clone(), self.seq))
                    .collect(),
            };
            (&changed.target, wanted)
        })
    }
}
