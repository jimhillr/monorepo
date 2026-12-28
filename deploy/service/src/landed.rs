//! The event hub's word that commits landed on `main`: a signed delivery of
//! `forge.change.landed` events (`operate/docs/subscription-format.md`),
//! and what it asks of each target.

use events_envelope::event::{Landed, MAX_EVENT_BYTES};
use events_envelope::webhook::Secret;
use events_envelope::{Data, Event};

use crate::name::TargetName;
use crate::target::Wanted;
use crate::targets::Targets;

/// The most bytes a delivery may have: more than the 10 events
/// `deploy/subscriptions/deploy-service.toml` asks for at once.
pub const MAX_BODY: usize = 16 * MAX_EVENT_BYTES;

/// The three Standard Webhooks headers.
#[derive(Debug, Clone, Copy)]
pub struct Signed<'a> {
    pub id: &'a str,
    pub timestamp: &'a str,
    pub signature: &'a str,
}

/// Why a delivery is refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refused {
    /// The hub didn't sign it, or not in the last five minutes.
    Unsigned,
    /// The hub signed something that isn't a list of its events.
    Unreadable,
}

/// The landings in a delivery, oldest first, but only once its signature
/// holds. Other events are for someone else. `now` is in seconds.
///
/// # Errors
///
/// [`Refused`]: nothing in the body may be acted on.
pub fn read(
    secret: &Secret,
    signed: Signed<'_>,
    body: &str,
    now: u64,
) -> Result<Vec<Landed>, Refused> {
    secret
        .verify(signed.id, signed.timestamp, signed.signature, body, now)
        .map_err(|_| Refused::Unsigned)?;
    let events: Vec<Event> = serde_json::from_str(body).map_err(|_| Refused::Unreadable)?;
    let landings = events.iter().filter_map(|event| match event.data() {
        Data::ChangeLanded(landed) => Some(landed.clone()),
        _ => None,
    });
    Ok(landings.collect())
}

/// What a landing asks of each target it touches. A target waits for the
/// ones it comes after when the same landing touches them too. Asking twice
/// or out of order is harmless: a target keeps the newest
/// ([`crate::target::Target::want`]).
#[must_use]
pub fn wanted(landed: &Landed, targets: &Targets) -> Vec<(TargetName, Wanted)> {
    let seq = landed.seq.get();
    let touched = targets.touched(landed.changed.as_ref());
    touched
        .iter()
        .map(|(name, target)| {
            let needs = target.after.iter().filter(|t| touched.contains_key(*t));
            let wanted = Wanted {
                seq,
                commit: landed.commit.clone(),
                needs: needs.map(|t| (t.clone(), seq)).collect(),
            };
            ((*name).clone(), wanted)
        })
        .collect()
}
