//! Kani proofs of the checker (FV rules in
//! [formal-verification.md](../../../standards/docs/formal-verification.md),
//! decision 0026 point 6). Each harness proves its property for every input
//! up to the stated bound, not just the seasons the tests play. Run them
//! with `cargo kani -p bear_down_clinch` from `bear_down/`, one harness at
//! a time (`--harness <name>`) on a small machine.

use bear_down_core::Outcome;

use crate::check::cover;
use crate::field::{Allowed, points};
use crate::margin::{Range, worth};
use crate::rules::{Bounds, OUTCOMES, range};
use crate::side::sum::{Chance, SURE, WORTH, least};

fn any_outcome() -> Outcome {
    OUTCOMES[kani::any_where(|place: &usize| *place < 3)]
}

fn any_allowed() -> Allowed {
    Allowed {
        home: kani::any(),
        away: kani::any(),
        tie: kani::any(),
    }
}

/// Proves: `range`
///
/// Whatever results a game may still have, each of them gives both teams
/// at least the low and at most the high the range says. Bound: none, every
/// set of results and every result.
#[kani::proof]
fn a_range_holds_every_result_it_allows() {
    let allowed = any_allowed();
    let outcome = any_outcome();
    kani::assume(allowed.allows(outcome));
    let (low, high) = range(allowed);
    let (home, away) = points(outcome);
    assert!(low.0 <= home && home <= high.0);
    assert!(low.1 <= away && away <= high.1);
}

/// Proves: `Bounds::add`
///
/// The bounds a records leaf adds up really bound every finish. One step
/// of the sum: from any bounds that hold a season's records so far, after
/// one more game between any two teams with any results allowed, they
/// still hold the records, whichever allowed result the game has. A
/// finish is one such step for each game left, so by induction this holds
/// for any number of games. Nothing overflows: the records are any `u32`
/// at all, a sum too big to hold makes `add` say so, and the real records
/// then fit too. Bound: none on the games; the step itself is checked for
/// every input.
#[kani::proof]
#[kani::unwind(34)]
fn bounds_hold_in_every_finish() {
    let mut bounds = Bounds {
        low: kani::any(),
        high: kani::any(),
    };
    let mut end: [u32; 32] = kani::any();
    for team in 0..32 {
        kani::assume(bounds.low[team] <= end[team] && end[team] <= bounds.high[team]);
    }
    let home: usize = kani::any();
    let away: usize = kani::any();
    let allowed = any_allowed();
    let outcome = any_outcome();
    kani::assume(allowed.allows(outcome));
    if !bounds.add(home, away, allowed) {
        return;
    }
    // `add` took the game, so it is between two teams that exist.
    assert!(home < 32 && away < 32 && home != away);
    let (to_home, to_away) = points(outcome);
    end[home] += to_home;
    end[away] += to_away;
    let team: usize = kani::any_where(|team: &usize| *team < 32);
    assert!(bounds.low[team] <= end[team]);
    assert!(end[team] <= bounds.high[team]);
}

/// Proves: `cover`
///
/// A tree with a missing branch is refused. The walk asks this of every
/// split before it goes down any branch: when it says yes, the game has at
/// least two results left, each of them has a branch, and no branch is for
/// a result that is ruled out. So every finish the claim allows goes down
/// some branch of every split it meets, and ends at a leaf. Bound: none,
/// every set of results allowed and every set of branches.
#[kani::proof]
#[kani::unwind(4)]
fn a_tree_with_a_missing_branch_is_refused() {
    let was = any_allowed();
    let has: [bool; 3] = kani::any();
    let place: usize = kani::any_where(|place: &usize| *place < 3);
    if cover(0, was, has).is_ok() {
        assert!(has[place] == was.allows(OUTCOMES[place]));
        let branches = usize::from(has[0]) + usize::from(has[1]) + usize::from(has[2]);
        assert!(branches >= 2);
    }
}

/// Proves: `Range::add`
///
/// The range a margin leaf adds up is exact. One step of the sum: from any
/// range that holds a margin so far, after one more game with any weights
/// and any results allowed, it still holds the margin, whichever allowed
/// result the game has; and each new end is reached by one of those
/// results, so the range is no wider than it has to be. A finish is one
/// such step for each game left, so by induction this holds for any number
/// of games. Nothing overflows: a sum too big to hold makes `add` say so.
/// Bound: none on the games; the step is checked for every input.
#[kani::proof]
#[kani::unwind(4)]
fn a_margins_range_is_exact() {
    let before = Range {
        low: kani::any(),
        high: kani::any(),
    };
    let now: i64 = kani::any_where(|now: &i64| before.low <= *now && *now <= before.high);
    let (home, away): (i64, i64) = (kani::any(), kani::any());
    let allowed = any_allowed();
    let outcome = any_outcome();
    kani::assume(allowed.allows(outcome));
    let mut after = before;
    if !after.add(home, away, allowed) {
        return;
    }
    // `add` took every result allowed, so what each is worth fits.
    let Some(worth_of_it) = worth(home, away, outcome) else {
        unreachable!("a result `add` counted has a worth")
    };
    let end = now + worth_of_it;
    assert!(after.low <= end && end <= after.high);
    let reaches = |from: i64, to: i64| {
        let by = |outcome: Outcome| {
            allowed.allows(outcome)
                && worth(home, away, outcome).and_then(|term| from.checked_add(term)) == Some(to)
        };
        by(OUTCOMES[0]) || by(OUTCOMES[1]) || by(OUTCOMES[2])
    };
    assert!(reaches(before.low, after.low));
    assert!(reaches(before.high, after.high));
}

/// Proves: `least`
///
/// One step of the sum of [`crate::side`] never says more than is true: for
/// every chance inside the range, the average of the two values with that
/// chance is at least what `least` gives, rounding included. A total is made
/// of these steps, from the leaves up, so by induction it is never above the
/// true swing (theorem 3 of `docs/user/how-we-pick-proof.md`). It also stays
/// between the two values, so every step has the room the next proof needs.
/// Bound: values of at most 2^6 parts either way, and chances in steps of 1
/// in 2^5; the unit tests go through real ones.
#[kani::proof]
fn a_step_of_the_sum_is_never_above_the_truth() {
    let value = || i64::from(kani::any_where(|value: &i8| (-64..=64).contains(value)));
    let part = || i64::from(kani::any_where(|part: &u8| *part <= 32));
    let coarse = SURE / 32;
    let (low, chance, high) = (part(), part(), part());
    kani::assume(low <= chance && chance <= high);
    let (first, second) = (value(), value());
    let range = Chance {
        low: low * coarse,
        high: high * coarse,
    };
    let given = least(first, second, range);
    assert!(given * 32 <= second * 32 + chance * (first - second));
    assert!(first.min(second) <= given && given <= first.max(second));
}

/// Proves: `least`
///
/// No step overflows. Bound: none on what the sum uses, a worth of at most
/// half of [`WORTH`] either way (no seed is worth more than an even Super
/// Bowl) and any range of chances.
#[kani::proof]
fn a_step_of_the_sum_never_overflows() {
    let value = || kani::any_where(|value: &i64| (-WORTH / 2..=WORTH / 2).contains(value));
    let part = || kani::any_where(|part: &i64| (0..=SURE).contains(part));
    let range = Chance {
        low: part(),
        high: part(),
    };
    let (first, second) = (value(), value());
    least(first, second, range);
}
