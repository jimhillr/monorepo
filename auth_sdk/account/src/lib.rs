//! Delete my account, for every product
//! ([decision 0008](../../docs/decisions/0008-delete-my-account.md), risk
//! decision 0004).
//!
//! [`wire`] is what the browser, a product's Worker and the account
//! service (`auth_sdk/account_worker`) say to each other. With the
//! `product` feature, [`product`] is the product Worker's half: it passes
//! the person's ask to the account service, and closes, opens or erases
//! what the product keeps when the service says so.

pub mod wire;

#[cfg(feature = "product")]
pub mod product;
