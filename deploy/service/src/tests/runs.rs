use super::sim::{Stop, World};
use super::*;
use crate::run::{Action, Report, Step};
use crate::target::{Outcome, Stale};

#[test]
fn a_deploy_goes_live_step_by_step() {
    let mut world = World::new();
    world.deploy(1);
    let steps = [
        Step::Verify,
        Step::Upload,
        Step::Switch,
        Step::Confirm,
        Step::Smoke,
    ];
    assert_eq!(world.steps, steps);
    assert!(world.agrees());
    assert_eq!(world.live_seq(), Some(1));
    assert_eq!(world.target.wake_at(), None);
}

#[test]
fn a_failed_smoke_test_goes_back_and_pins() {
    let mut world = World::new();
    world.deploy(1);
    let good = world.cloud.live.clone();
    world.cloud.sick = vec![2];
    world.deploy(2);
    assert_eq!(world.cloud.live, good);
    assert!(world.agrees());
    assert_eq!(world.live_seq(), Some(1));
    let last = world.target.past.last().unwrap();
    assert_eq!(last.outcome, Outcome::RolledBack { why: "sick".into() });
    // The fix waits for Jim, and then goes live.
    world.deploy(3);
    assert_eq!(world.live_seq(), Some(1));
    world.target.unpin(world.now);
    world.settle(None);
    assert_eq!(world.live_seq(), Some(3));
}

#[test]
fn a_first_deploy_goes_back_to_what_was_there_before_us() {
    let mut world = World::new();
    world.cloud.live = Some(version("by-hand"));
    world.cloud.sick = vec![1];
    world.deploy(1);
    assert_eq!(world.cloud.live, Some(version("by-hand")));
    assert!(world.target.pin.is_some());

    let mut empty = World::new();
    empty.cloud.sick = vec![1];
    empty.deploy(1);
    let last = &empty.target.past.last().unwrap().outcome;
    assert!(matches!(last, Outcome::Broken { .. }));
    assert!(empty.target.unknown && empty.target.pin.is_some());
}

#[test]
fn a_version_someone_else_made_live_stops_everything() {
    let mut world = World::new();
    world.deploy(1);
    world.cloud.live = Some(version("by-hand"));
    world.deploy(2);
    assert_eq!(world.cloud.live, Some(version("by-hand")));
    assert_eq!(world.cloud.uploads, 1);
    assert!(world.target.pin.is_some());
}

#[test]
fn a_switch_that_never_takes_leaves_the_old_version() {
    let mut world = World::new();
    world.deploy(1);
    world.cloud.stuck = vec![version("v2-2")];
    world.deploy(2);
    assert!(world.agrees());
    assert_eq!(world.target.pin, None);
    let tries = world.steps.iter().filter(|s| **s == Step::Switch).count();
    assert_eq!(tries, 1 + 3);

    // The rollback can't take either: say so, and stay put.
    let mut world = World::new();
    world.deploy(1);
    world.cloud.stuck = vec![version("v1-1")];
    world.cloud.sick = vec![2];
    world.deploy(2);
    assert_eq!(world.cloud.live, Some(version("v2-2")));
    let last = &world.target.past.last().unwrap().outcome;
    assert!(matches!(last, Outcome::Broken { .. }));
}

#[test]
fn an_upload_that_keeps_failing_changes_nothing() {
    let mut world = World::new();
    world.deploy(1);
    world.target.want(wanted(2), world.now);
    let mut tries = 0;
    while let Some(task) = world.next() {
        if matches!(task.action, Action::Upload { .. }) {
            tries += 1;
            let failed = Report::Failed("full".into());
            world.target.report(&task, failed, PACE, world.now).unwrap();
        } else {
            world.act(&task);
        }
    }
    assert_eq!(tries, 3);
    assert!(world.agrees() && !world.target.unknown);
    let last = &world.target.past.last().unwrap().outcome;
    assert_eq!(last, &Outcome::Failed { why: "full".into() });
}

#[test]
fn a_newer_commit_that_lands_meanwhile_goes_next() {
    let mut world = World::new();
    world.target.want(wanted(1), T0);
    let task = world.next().unwrap();
    for seq in 2..=4 {
        world.target.want(wanted(seq), world.now);
    }
    world.act(&task);
    world.settle(None);
    assert_eq!(world.cloud.switches, [version("v1-1"), version("v4-2")]);
}

#[test]
fn a_slow_worker_cannot_switch_or_report_after_its_lease() {
    let mut world = World::new();
    world.target.want(wanted(1), T0);
    for _ in 0..2 {
        let task = world.next().unwrap();
        world.act(&task);
    }
    let switch = world.next().unwrap();
    assert_eq!(switch.step, Step::Switch);
    world.now += PACE.lease;
    let late = world
        .target
        .report(&switch, Report::Switched, PACE, world.now);
    assert_eq!(late, Err(Stale));
    assert_eq!(world.target.next(PACE, world.now), None);
    assert!(world.target.unknown);
}

/// Stops the Worker at every step, before and after the call took effect,
/// for less and more than a lease, with a good and a bad version. However
/// it stops, what is live in the end is what the record says.
#[test]
fn a_worker_that_stops_anywhere_still_ends_with_the_right_version() {
    for sick in [false, true] {
        for how in [Stop::Before, Stop::After] {
            for away in [0, PACE.lease / 2, PACE.lease, PACE.lease * 3] {
                for at in 0..12 {
                    let mut world = World::new();
                    world.deploy(1);
                    if sick {
                        world.cloud.sick = vec![2];
                    }
                    world.target.want(wanted(2), world.now);
                    world.settle(Some((at, how, away)));
                    let case = format!("sick {sick}, {how:?} task {at}, away {away}");
                    assert!(world.agrees(), "{case}: {:?}", world.target);
                    let live = if sick { 1 } else { 2 };
                    assert_eq!(world.live_seq(), Some(live), "{case}");
                    assert_eq!(world.target.pin.is_some(), sick, "{case}");
                    assert!(!world.target.unknown, "{case}");
                    assert_eq!(world.target.lease, None, "{case}");
                }
            }
        }
    }
}
