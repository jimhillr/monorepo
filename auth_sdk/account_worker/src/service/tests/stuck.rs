//! What pane's health light is told about deletions that don't finish.

use auth_sdk_account::wire::{Action, Stuck, WaitingOn};

use super::world::{ADA, DAY, HOUR, World};
use crate::service::STUCK_LIMIT;

fn waiting(on: &[(&str, usize)]) -> Stuck {
    let waiting_on = on.iter().map(|&(name, accounts)| WaitingOn {
        name: name.into(),
        accounts,
    });
    Stuck {
        accounts: 1,
        or_more: false,
        waiting_on: waiting_on.collect(),
    }
}

/// Runs the hourly cron for `hours`.
fn hours(world: &World, hours: u64) {
    for _ in 0..hours {
        world.later(HOUR);
    }
}

#[test]
fn a_deletion_that_goes_well_is_never_stuck() {
    let world = World::new();
    assert_eq!(world.stuck(), Stuck::default());
    world.ask(Action::Delete).unwrap();
    for _ in 0..95 * 24 {
        world.later(HOUR);
        assert_eq!(world.stuck(), Stuck::default());
    }
    assert_eq!(world.log().len(), 4);
    world.later(400 * DAY);
    assert_eq!(world.stuck(), Stuck::default());
}

#[test]
fn a_product_that_stays_down_is_named_after_a_day() {
    for action in [Action::Delete, Action::EraseNow] {
        let world = World::new();
        world.down.borrow_mut().insert("recipes");
        world.ask(action).unwrap();
        hours(&world, 23);
        assert_eq!(world.stuck(), Stuck::default(), "{action:?}");
        hours(&world, 3);
        assert_eq!(world.stuck(), waiting(&[("recipes", 1)]), "{action:?}");
        // It answers again, so the next hour finishes the job.
        world.down.borrow_mut().clear();
        hours(&world, 1);
        assert_eq!(world.stuck(), Stuck::default(), "{action:?}");
    }
}

#[test]
fn an_account_somebody_kept_but_a_product_still_hides_is_stuck() {
    let world = World::new();
    world.ask(Action::Delete).unwrap();
    world.later(HOUR);
    world.down.borrow_mut().insert("eel");
    world.ask(Action::Keep).unwrap();
    hours(&world, 24);
    assert_eq!(world.stuck(), waiting(&[("eel", 1)]));
}

#[test]
fn auth0_is_named_when_it_cannot_block_and_when_it_cannot_delete() {
    let world = World::new();
    world.down.borrow_mut().insert("auth0");
    world.ask(Action::EraseNow).unwrap();
    hours(&world, 24);
    assert_eq!(world.stuck(), waiting(&[("auth0", 1)]));

    // Blocked at last: the two hours it then waits are not a problem.
    world.down.borrow_mut().clear();
    hours(&world, 1);
    assert_eq!(world.stuck(), Stuck::default());
    hours(&world, 1);
    assert_eq!(world.stuck(), Stuck::default());
    world.down.borrow_mut().insert("auth0");
    hours(&world, 26);
    assert_eq!(world.log().last().unwrap(), "recipes erased");
    assert_eq!(world.stuck(), waiting(&[("auth0", 1)]));
}

#[test]
fn a_cron_that_stopped_is_noticed() {
    let world = World::new();
    world.ask(Action::EraseNow).unwrap();
    world.now.set(world.now.get() + DAY + 2 * HOUR);
    assert_eq!(world.stuck(), waiting(&[("the hourly run", 1)]));

    // On day 90 too, but not in the hours just after it.
    let world = World::new();
    world.ask(Action::Delete).unwrap();
    world.now.set(world.now.get() + 90 * DAY + HOUR);
    assert_eq!(world.stuck(), Stuck::default());
    world.now.set(world.now.get() + DAY);
    assert_eq!(world.stuck(), waiting(&[("the hourly run", 1)]));
}

#[test]
fn it_counts_accounts_and_never_says_whose() {
    let world = World::new();
    world.down.borrow_mut().insert("eel");
    for n in 0..=STUCK_LIMIT {
        world
            .ask_as(&format!("auth0|{n}"), Action::EraseNow)
            .unwrap();
    }
    world.now.set(world.now.get() + DAY);
    let stuck = world.stuck();
    assert_eq!((stuck.accounts, stuck.or_more), (40, true));
    let said = serde_json::to_string(&stuck).unwrap();
    assert_eq!(
        said,
        r#"{"accounts":40,"or_more":true,"waiting_on":[{"name":"eel","accounts":40}]}"#
    );
    assert!(!said.contains(ADA));
}
