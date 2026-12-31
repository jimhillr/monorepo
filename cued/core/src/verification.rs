//! Kani proofs (FV rules in
//! [formal-verification.md](../../../standards/docs/formal-verification.md)).
//! Each holds for every input up to its stated bound. Run them with
//! `cargo kani -p cued_core` from `cued/`.

use crate::access::may_read;
use crate::pairing::{Invite, PairingError, Partnered, accept};
use crate::up_next::{Place, left};

fn any_place() -> Place {
    Place {
        watched: kani::any(),
        out: kani::any(),
        special: kani::any(),
    }
}

/// Proves: `left`
///
/// Up next takes every episode and film through this one function. For
/// every show or series of up to 4 places, it suggests nothing unless one
/// of them was watched, never one already watched, not out or a special,
/// and misses none that remains, in order. Bound: 4 places; the rule looks at
/// each place alone once it knows one was watched.
#[kani::proof]
#[kani::unwind(6)]
fn only_the_rest_of_something_started_is_suggested() {
    let all: [Place; 4] = [any_place(), any_place(), any_place(), any_place()];
    let count: usize = kani::any_where(|count| *count <= 4);
    let places = &all[..count];
    let started = places.iter().any(|place| place.watched);
    let mut next = left(places);
    let mut suggested = next.next();
    for (at, place) in places.iter().enumerate() {
        let expected = started && !place.watched && place.out && !place.special;
        assert_eq!(suggested == Some(at), expected);
        if expected {
            suggested = next.next();
        }
    }
    assert!(suggested.is_none());
}

/// Proves: `may_read`
///
/// Nobody but the owner and their current partner reads a list, and with
/// sharing ended only the owner does. Every trio of people, no bound.
#[kani::proof]
fn only_the_owner_and_their_partner_read_a_list() {
    let viewer: u64 = kani::any();
    let owner: u64 = kani::any();
    let partner: Option<u64> = kani::any();
    let allowed = may_read(&viewer, &owner, partner.as_ref());
    assert_eq!(allowed, viewer == owner || partner == Some(viewer));
    if partner.is_none() {
        assert_eq!(allowed, viewer == owner);
    }
}

/// Proves: `accept`, `Partnership::partner_of`
///
/// A partnership begins only from an open link, inside its time, between two
/// different people who both have no partner, and joins exactly those two.
/// Every pair of people, time and answer about partners, no bound.
#[kani::proof]
fn a_link_pairs_only_two_free_people() {
    let maker: u64 = kani::any();
    let accepter: u64 = kani::any();
    let ends: u64 = kani::any();
    let now: u64 = kani::any();
    let open: bool = kani::any();
    let partnered = Partnered {
        maker: kani::any(),
        accepter: kani::any(),
    };
    let invite = open.then_some(Invite { maker, ends });
    match accept(invite, accepter, partnered, now) {
        Ok(pair) => {
            assert!(open && now < ends && maker != accepter);
            assert!(!partnered.maker && !partnered.accepter);
            assert_eq!(pair.partner_of(&maker), Some(&accepter));
            assert_eq!(pair.partner_of(&accepter), Some(&maker));
            let other: u64 = kani::any_where(|p| *p != maker && *p != accepter);
            assert_eq!(pair.partner_of(&other), None);
        }
        Err(error) => {
            assert!(
                !open || now >= ends || maker == accepter || partnered.maker || partnered.accepter
            );
            // Never tells a stranger that the link's maker has a partner.
            if partnered.maker {
                assert_eq!(error, PairingError::LinkNoLongerWorks);
            }
        }
    }
}
