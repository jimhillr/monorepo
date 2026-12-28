use super::*;
use crate::name::Token;
use crate::target::{Answer, Outcome, Stale, Target};

fn take(target: &mut Target, who: &str, seq: Seq, now: Millis) -> Answer {
    target.acquire(holder(who), &wanted(seq), &Needs::new(), PACE, now)
}

fn token(answer: &Answer) -> Token {
    match answer {
        Answer::Granted { token, .. } => *token,
        other => panic!("not granted: {other:?}"),
    }
}

/// A job elsewhere that holds the lease and puts `seq` live.
fn deployed(target: &mut Target, seq: Seq, now: Millis) {
    let token = token(&take(target, "job", seq, now));
    let version = version(&format!("v{seq}"));
    target.check(token, version.clone(), now).unwrap();
    target
        .complete(token, Outcome::Live { version }, now)
        .unwrap();
}

#[test]
fn only_one_holder_has_the_lease() {
    let mut target = Target::default();
    let first = take(&mut target, "a", 1, T0);
    let held = Answer::Held {
        by: holder("a"),
        until: T0 + PACE.lease,
    };
    assert_eq!(take(&mut target, "b", 1, T0), held);
    assert_eq!(take(&mut target, "b", 2, T0), held);
    // Asking again, when the answer got lost, gives the same lease.
    assert_eq!(take(&mut target, "a", 1, T0 + 5), first);
}

#[test]
fn an_older_or_equal_commit_is_superseded() {
    let mut target = Target::default();
    deployed(&mut target, 43, T0);
    assert_eq!(take(&mut target, "b", 42, T0), Answer::Superseded);
    assert_eq!(take(&mut target, "b", 43, T0), Answer::Superseded);
    assert!(matches!(
        take(&mut target, "b", 44, T0),
        Answer::Granted {
            token: 2,
            verify: false,
            ..
        }
    ));
}

#[test]
fn a_lease_that_ran_out_can_do_nothing() {
    let mut target = Target::default();
    let old = token(&take(&mut target, "a", 1, T0));
    let end = T0 + PACE.lease;
    assert_eq!(target.wake_at(), Some(end));
    assert_eq!(target.holds(old, end - 1), Ok(()));
    let mut other = target.clone();
    assert_eq!(target.check(old, version("v1"), end), Err(Stale));
    assert_eq!(target.renew(old, PACE, end), Err(Stale));
    let done = Outcome::Failed { why: String::new() };
    assert_eq!(target.complete(old, done, end), Err(Stale));
    assert_eq!(target.past[0].outcome, Outcome::Expired);

    // The next holder is told to look first, and the old token stays dead.
    let next = take(&mut other, "b", 1, end);
    assert!(matches!(
        next,
        Answer::Granted {
            token: 2,
            verify: true,
            ..
        }
    ));
    assert_eq!(other.check(old, version("v1"), end), Err(Stale));
}

#[test]
fn a_renewed_lease_lasts_its_full_time_again() {
    let mut target = Target::default();
    let token = token(&take(&mut target, "a", 1, T0));
    let later = T0 + PACE.lease - 1;
    assert_eq!(target.renew(token, PACE, later), Ok(later + PACE.lease));
    assert_eq!(target.holds(token, later + PACE.lease - 1), Ok(()));
}

#[test]
fn a_version_never_cleared_cannot_be_recorded_live() {
    let mut target = Target::default();
    let token = token(&take(&mut target, "a", 1, T0));
    let live = |v: &str| Outcome::Live {
        version: version(v),
    };
    assert_eq!(target.complete(token, live("v1"), T0), Err(Stale));
    target.check(token, version("v1"), T0).unwrap();
    assert_eq!(target.complete(token, live("v2"), T0), Err(Stale));
    assert_eq!(target.complete(token, Outcome::Expired, T0), Err(Stale));
    assert_eq!(target.complete(token, live("v1"), T0), Ok(()));
}

#[test]
fn nothing_older_than_a_version_in_doubt_goes_live() {
    let mut target = Target::default();
    deployed(&mut target, 1, T0);
    let lost = token(&take(&mut target, "a", 5, T0));
    target.check(lost, version("v5"), T0).unwrap();
    let end = T0 + PACE.lease;
    assert_eq!(take(&mut target, "b", 4, end), Answer::Superseded);
    // A second lost lease that never switched doesn't clear the doubt.
    assert!(matches!(
        take(&mut target, "b", 5, end),
        Answer::Granted { .. }
    ));
    let end = end + PACE.lease;
    assert_eq!(take(&mut target, "c", 4, end), Answer::Superseded);
    assert_eq!(target.doubt.as_ref().map(|d| d.seq), Some(5));
}

#[test]
fn a_dependent_target_waits_for_what_it_needs() {
    let mut target = Target::default();
    let mut wanted = wanted(7);
    wanted.needs.insert(name("infra"), 7);
    let mut ask = |reached: &Needs| target.acquire(holder("a"), &wanted, reached, PACE, T0);
    let wait = Answer::Wait {
        on: vec![name("infra")],
    };
    assert_eq!(ask(&Needs::new()), wait);
    assert_eq!(ask(&Needs::from([(name("infra"), 6)])), wait);
    assert!(matches!(
        ask(&Needs::from([(name("infra"), 8)])),
        Answer::Granted { token: 1, .. }
    ));
}

#[test]
fn a_pinned_target_goes_nowhere_until_unpinned() {
    let mut target = Target::default();
    deployed(&mut target, 1, T0);
    target.pin("because".into(), T0);
    target.pin("again".into(), T0 + 1);
    let pinned = Answer::Pinned {
        why: "because".into(),
    };
    assert_eq!(take(&mut target, "a", 2, T0), pinned);
    target.want(wanted(2), T0);
    assert_eq!(target.wake_at(), None);
    assert_eq!(target.start(&Needs::new(), PACE, T0), Some(pinned));
    let later = T0 + 10;
    target.unpin(later);
    assert_eq!(target.wake_at(), Some(later));
    assert!(matches!(
        target.start(&Needs::new(), PACE, later),
        Some(Answer::Granted { .. })
    ));
}

#[test]
fn only_the_newest_commit_waits_and_it_keeps_what_the_others_needed() {
    let needs = |seq: Seq, on: &str| {
        let mut wanted = wanted(seq);
        wanted.needs.insert(name(on), seq);
        wanted
    };
    // In any order, and told twice.
    for order in [[41, 42, 43], [43, 42, 41], [42, 43, 41]] {
        let mut target = Target::default();
        for seq in order.into_iter().chain(order) {
            let on = ["infra", "db", "infra"][usize::try_from(seq - 41).unwrap()];
            target.want(needs(seq, on), T0);
        }
        let newest = target.wanted.clone().unwrap();
        assert_eq!(newest.seq, 43);
        let both = Needs::from([(name("infra"), 43), (name("db"), 42)]);
        assert_eq!(newest.needs, both);
        // Waiting is tried again later, not in a loop.
        let answer = target.start(&Needs::new(), PACE, T0).unwrap();
        assert!(matches!(answer, Answer::Wait { on } if on.len() == 2));
        assert_eq!(target.start(&both, PACE, T0), None);
        assert_eq!(target.wake_at(), Some(T0 + PACE.retry));
        let started = target.start(&both, PACE, T0 + PACE.retry);
        assert!(matches!(started, Some(Answer::Granted { .. })));
        assert_eq!(target.wanted, None);
        // Hearing of it again while it deploys asks for nothing.
        target.want(wanted(43), T0 + PACE.retry);
        assert_eq!(target.wanted, None);
    }
}

#[test]
fn it_remembers_only_the_last_deploys() {
    let mut target = Target::default();
    for seq in 1..=30 {
        deployed(&mut target, seq, T0);
    }
    assert_eq!(target.past.len(), 20);
    assert_eq!(target.past[19].seq, 30);
}
