//! What a person does, and what must be true after each step.

use auth_sdk_account::wire::{AccountState, Action, Standing};

use super::world::{ADA, DAY, HOUR, World};
use crate::service::AskError;

const PRODUCTS: [&str; 2] = ["eel", "recipes"];

fn deleted(world: &World) -> AccountState {
    AccountState::Deleted {
        erase_at: world.now.get() + 90 * DAY,
    }
}

fn everywhere(world: &World, want: Standing) {
    for product in PRODUCTS {
        assert_eq!(world.at(product), Some(want), "{product}");
    }
}

fn everywhere_closed(world: &World) {
    for product in PRODUCTS {
        let at = world.at(product);
        assert!(matches!(at, Some(Standing::Closed { .. })), "{at:?}");
    }
}

#[test]
fn auth_009_delete_undo_delete_again_and_erase_now() {
    let world = World::new();
    assert_eq!(world.state(), AccountState::Open);

    // Delete: closed in every product, and the sign-in still works, or
    // they could never undo it.
    assert_eq!(world.ask(Action::Delete), Ok(deleted(&world)));
    everywhere_closed(&world);
    assert_eq!(world.log(), Vec::<String>::new());

    // Keep my account: back everywhere, with nothing left on record.
    assert_eq!(world.ask(Action::Keep), Ok(AccountState::Open));
    everywhere(&world, Standing::Open);
    assert_eq!(world.kept(), "0 accounts, 0 answers, 0 named");

    // Delete again, then erase now: the sign-in is blocked at once.
    world.later(DAY);
    assert_eq!(world.ask(Action::Delete), Ok(deleted(&world)));
    assert_eq!(world.ask(Action::EraseNow), Ok(AccountState::Erasing));
    assert_eq!(world.log(), [format!("block {ADA}")]);
    everywhere_closed(&world);
    assert_eq!(world.ask(Action::Keep), Err(AskError::TooLate));

    // Nothing is erased while their last token may still work.
    world.later(HOUR);
    everywhere_closed(&world);
    world.later(HOUR);
    everywhere(&world, Standing::Erase);
    let want = [
        &format!("block {ADA}"),
        "eel erased",
        "recipes erased",
        &format!("delete {ADA}"),
    ];
    assert_eq!(world.log(), want);
    assert_eq!(world.kept(), "1 accounts, 0 answers, 0 named");

    // The record itself goes after 400 days.
    world.later(400 * DAY);
    assert_eq!(world.kept(), "0 accounts, 0 answers, 0 named");
}

#[test]
fn auth_009_day_90_erases_without_anybody_asking() {
    let world = World::new();
    world.ask(Action::Delete).unwrap();
    assert_eq!(world.later(90 * DAY - 1).looked_at, 0);
    assert!(matches!(world.state(), AccountState::Deleted { .. }));
    world.later(1);
    assert_eq!(world.state(), AccountState::Erasing);
    world.later(2 * HOUR);
    assert_eq!(world.log().len(), 4);
}

#[test]
fn auth_009_auth0_keeps_the_user_until_every_product_has_erased() {
    let world = World::new();
    world.ask(Action::EraseNow).unwrap();
    world.down.borrow_mut().insert("recipes");
    let swept = world.later(2 * HOUR);
    assert_eq!(swept.failures, ["erasing: trying again"]);
    assert_eq!(world.log(), [&format!("block {ADA}"), "eel erased"]);
    // Every hour, only the product that is behind is asked again.
    world.down.borrow_mut().clear();
    assert_eq!(world.later(HOUR).failures, Vec::<String>::new());
    assert_eq!(
        world.log()[2..],
        ["recipes erased".to_owned(), format!("delete {ADA}")]
    );
}

#[test]
fn a_product_that_is_down_hears_of_it_later() {
    let world = World::new();
    world.down.borrow_mut().insert("recipes");
    assert!(world.ask(Action::Delete).is_ok());
    assert_eq!(world.at("recipes"), None);
    // They changed their mind before it heard of either.
    assert_eq!(world.ask(Action::Keep), Ok(AccountState::Open));
    assert_eq!(world.kept(), "1 accounts, 1 answers, 1 named");
    world.down.borrow_mut().clear();
    world.later(HOUR);
    assert_eq!(world.at("recipes"), Some(Standing::Open));
    assert_eq!(world.kept(), "0 accounts, 0 answers, 0 named");
}

#[test]
fn auth0_being_down_delays_erasing_but_never_the_ask() {
    let world = World::new();
    world.down.borrow_mut().insert("auth0");
    assert_eq!(world.ask(Action::EraseNow), Ok(AccountState::Erasing));
    everywhere_closed(&world);
    // Two hours count from when the sign-in was really blocked.
    world.later(3 * HOUR);
    world.down.borrow_mut().clear();
    world.later(HOUR);
    assert_eq!(world.log(), [format!("block {ADA}")]);
    world.later(2 * HOUR);
    assert_eq!(world.log().len(), 4);
}

#[test]
fn asking_twice_is_asking_once() {
    let world = World::new();
    let first = world.ask(Action::Delete);
    world.now.set(world.now.get() + DAY);
    assert_eq!(world.ask(Action::Delete), first);
    assert_eq!(world.ask(Action::EraseNow), Ok(AccountState::Erasing));
    assert_eq!(world.ask(Action::EraseNow), Ok(AccountState::Erasing));
    assert_eq!(world.ask(Action::Delete), Ok(AccountState::Erasing));
    assert_eq!(world.log(), [format!("block {ADA}")]);
}

#[test]
fn an_erased_account_that_comes_back_is_a_new_one() {
    let world = World::new();
    world.ask(Action::EraseNow).unwrap();
    world.later(2 * HOUR);
    // A Google sign-in keeps its account ID.
    assert_eq!(world.state(), AccountState::Open);
    assert_eq!(world.ask(Action::Keep), Ok(AccountState::Open));
    assert_eq!(world.ask(Action::Delete), Ok(deleted(&world)));
    everywhere_closed(&world);
    assert_eq!(world.ask(Action::Keep), Ok(AccountState::Open));
    everywhere(&world, Standing::Open);
}
