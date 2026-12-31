//! Looking up an email, and the account behind one.

use auth_sdk_account::wire::{Action, Why};
use futures_executor::block_on;

use super::world::{ADA, DAY, World};
use crate::service::{LOOKUPS_PER_DAY, Looked, LookupError, TOKENS_PER_DAY};
use crate::vendor::User;

const EMAIL: &str = "ada@example.com";

fn ada() -> User {
    User {
        user_id: Some(ADA.to_owned()),
        email: Some(EMAIL.to_owned()),
        email_verified: true,
        blocked: false,
    }
}

fn world_with(users: &[User]) -> World {
    let world = World::new();
    world.users.replace(users.to_vec());
    world
}

type Answer = Result<Looked, LookupError>;

fn email_for(world: &World, product: &str) -> Answer {
    block_on(world.service().email_of(product, ADA, Why::Notice))
}

fn email(world: &World) -> Option<String> {
    email_for(world, "eel").unwrap().found
}

fn account(world: &World, typed: &str) -> Option<String> {
    let looked = block_on(world.service().account_with("eel", typed));
    looked.unwrap().found
}

/// Lets a second pass.
fn tick(world: &World) {
    world.now.set(world.now.get() + 1000);
}

#[test]
fn auth_012_a_confirmed_account_is_found_both_ways() {
    let world = world_with(&[ada()]);
    assert_eq!(email(&world).as_deref(), Some(EMAIL));
    assert_eq!(account(&world, EMAIL).as_deref(), Some(ADA));
    assert_eq!(account(&world, " Ada@Example.COM ").as_deref(), Some(ADA));
}

#[test]
fn auth_012_unknown_unconfirmed_and_blocked_all_answer_nothing() {
    let unconfirmed = User {
        email_verified: false,
        ..ada()
    };
    let blocked = User {
        blocked: true,
        ..ada()
    };
    let no_email = User {
        email: None,
        ..ada()
    };
    for users in [vec![], vec![unconfirmed], vec![blocked], vec![no_email]] {
        let world = world_with(&users);
        assert_eq!(email(&world), None);
        assert_eq!(account(&world, EMAIL), None);
    }
}

#[test]
fn auth_012_an_account_being_deleted_answers_nothing_until_it_is_kept() {
    let world = world_with(&[ada()]);
    world.ask(Action::Delete).unwrap();
    assert_eq!((email(&world), account(&world, EMAIL)), (None, None));
    tick(&world);
    world.ask(Action::Keep).unwrap();
    assert_eq!(email(&world).as_deref(), Some(EMAIL));
    tick(&world);
    world.ask(Action::EraseNow).unwrap();
    assert_eq!((email(&world), account(&world, EMAIL)), (None, None));
}

#[test]
fn what_cannot_be_an_account_never_reaches_auth0() {
    let world = world_with(&[ada()]);
    let nobody = block_on(world.service().email_of("eel", "", Why::Check));
    assert_eq!(nobody.unwrap().found, None);
    let long = format!("{}@example.com", "a".repeat(250));
    for typed in ["", "ada", "@example.com", "ada@", "a@b@c", "a b@c", &long] {
        world.now.set(world.now.get() + 1000);
        assert_eq!(account(&world, typed), None, "{typed}");
    }
    assert!(!world.log().iter().any(|l| l.starts_with("read")));
}

#[test]
fn two_accounts_with_one_email_answer_nothing() {
    let twin = User {
        user_id: Some("other|ada".to_owned()),
        ..ada()
    };
    let world = world_with(&[ada(), twin]);
    assert_eq!(account(&world, EMAIL), None);
}

#[test]
fn auth_012_auth0_being_down_is_an_error_and_never_nothing() {
    let world = world_with(&[ada()]);
    world.down.borrow_mut().insert("auth0");
    let down = Err(LookupError::Vendor("auth0 is down".to_owned()));
    assert_eq!(email_for(&world, "eel"), down);
    let account = block_on(world.service().account_with("eel", EMAIL));
    assert_eq!(account, down);
}

#[test]
fn lookups_take_turns_a_second_apart_and_a_long_line_is_turned_away() {
    let world = world_with(&[ada()]);
    for ms in [0, 1000, 2000, 3000, 4000, 5000] {
        // The line is one for every product.
        let product = if ms % 2000 == 0 { "eel" } else { "recipes" };
        email_for(&world, product).unwrap();
        assert!(world.log().contains(&format!("wait {ms}")), "{ms}");
    }
    assert_eq!(email_for(&world, "eel"), Err(LookupError::Busy));
    tick(&world);
    assert!(email_for(&world, "eel").is_ok());
}

#[test]
fn auth_012_a_product_that_reaches_its_limit_stops_until_tomorrow() {
    let world = world_with(&[ada()]);
    // Noon, so the day doesn't end during the test.
    world.now.set(world.now.get() / DAY * DAY + DAY / 2);
    for n in 1..=LOOKUPS_PER_DAY {
        let why = if n % 2 == 0 { Why::Notice } else { Why::Check };
        let looked = block_on(world.service().email_of("eel", ADA, why));
        assert_eq!(looked.unwrap().today, n.div_ceil(2));
        tick(&world);
    }
    assert_eq!(email_for(&world, "eel"), Err(LookupError::Full));
    // Another product has its own.
    assert_eq!(email_for(&world, "recipes").unwrap().today, 1);
    world.now.set(world.now.get() + DAY);
    assert_eq!(email_for(&world, "eel").unwrap().today, 1);
}

#[test]
fn lookups_stop_before_they_buy_too_many_tokens() {
    let world = world_with(&[ada()]);
    world.now.set(world.now.get() / DAY * DAY + DAY / 2);
    world.token.set(false);
    for _ in 0..TOKENS_PER_DAY {
        email_for(&world, "eel").unwrap();
        tick(&world);
    }
    assert_eq!(email_for(&world, "recipes"), Err(LookupError::Full));
    // A Worker that still has a token can go on.
    world.token.set(true);
    assert!(email_for(&world, "recipes").is_ok());
}

#[test]
fn auth_012_nothing_about_the_person_is_kept() {
    let world = world_with(&[ada()]);
    email(&world);
    account(&world, EMAIL);
    let day = world.now.get() / DAY;
    let kept = world.lookup_rows();
    let at = world.now.get();
    assert_eq!(
        kept,
        format!("{day} eel notice 1,{day} eel find 1 1 {at},2 {}", at + 1000)
    );
    assert_eq!(world.kept(), "0 accounts, 0 answers, 0 named");
}
