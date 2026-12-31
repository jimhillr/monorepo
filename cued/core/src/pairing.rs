//! Invite links and partnerships (points 6 and 7 of
//! [the plan's assumptions](../../docs/plans/2026-12-mvp.md#what-i-assumed)).
//!
//! Only open invites are kept. A link that was used, cancelled or never
//! existed is one nobody has a record of, so all three get the same answer.

use thiserror::Error;

/// How long an invite link works, in seconds: 7 days.
pub const INVITE_SECONDS: u64 = 7 * 24 * 60 * 60;

/// An open invite. The link's secret is not here: the caller finds the
/// invite by the secret's hash.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Invite<A> {
    pub maker: A,
    /// When it stops working, in Unix seconds.
    pub ends: u64,
}

/// Why no invite was made or no partnership began.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Error)]
pub enum PairingError {
    #[error("you already share with a partner")]
    YouHaveAPartner,
    #[error("this link no longer works")]
    LinkNoLongerWorks,
    #[error("this is your own link")]
    OwnLink,
}

/// Makes an invite for someone with no partner.
///
/// # Errors
///
/// When the maker already has a partner.
pub fn invite<A>(maker: A, has_partner: bool, now: u64) -> Result<Invite<A>, PairingError> {
    if has_partner {
        return Err(PairingError::YouHaveAPartner);
    }
    Ok(Invite {
        maker,
        ends: now.saturating_add(INVITE_SECONDS),
    })
}

/// Two people who share, in an order that is the same whoever invited whom.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Partnership<A> {
    first: A,
    second: A,
}

impl<A: Ord> Partnership<A> {
    fn new(one: A, other: A) -> Self {
        let (first, second) = if one <= other {
            (one, other)
        } else {
            (other, one)
        };
        Self { first, second }
    }

    /// The other person, or `None` for someone not in this partnership.
    #[must_use]
    pub fn partner_of(&self, person: &A) -> Option<&A> {
        if *person == self.first {
            Some(&self.second)
        } else if *person == self.second {
            Some(&self.first)
        } else {
            None
        }
    }

    /// Both people, in the order to store them in.
    #[must_use]
    pub fn people(&self) -> (&A, &A) {
        (&self.first, &self.second)
    }
}

/// What the caller read about the two people just before pairing them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Partnered {
    pub maker: bool,
    pub accepter: bool,
}

/// Pairs the person who opened a link with the one who made it. `invite` is
/// `None` when no open invite has that link's secret. The caller deletes the
/// invite in the same write that stores the partnership.
///
/// # Errors
///
/// When the link no longer works, is the accepter's own, or the accepter
/// already has a partner.
pub fn accept<A: Ord>(
    invite: Option<Invite<A>>,
    accepter: A,
    partnered: Partnered,
    now: u64,
) -> Result<Partnership<A>, PairingError> {
    let invite = invite
        .filter(|invite| now < invite.ends && !partnered.maker)
        .ok_or(PairingError::LinkNoLongerWorks)?;
    if invite.maker == accepter {
        return Err(PairingError::OwnLink);
    }
    if partnered.accepter {
        return Err(PairingError::YouHaveAPartner);
    }
    Ok(Partnership::new(invite.maker, accepter))
}

#[cfg(test)]
#[path = "pairing_tests.rs"]
mod tests;
