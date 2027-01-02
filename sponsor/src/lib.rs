//! `jimhillr-sponsor`: the sponsorship portal
//! ([cost decision 0001](../../cost/docs/decisions/0001-sponsorship-portal-and-payments.md)).
//!
//! One page per app, a plain HTML form and `POST /go`, which starts a
//! hosted Stripe checkout with the app and the link's placement written on
//! the payment. No JavaScript, no cookies, no personal data kept. The rules
//! live in plain-Rust modules that `cargo test` checks; `worker_glue` only
//! connects them to the Workers runtime.

pub mod catalog;
pub mod go;
pub mod html;
pub mod key;
pub mod pages;
pub mod privacy;
pub mod routes;
#[cfg(kani)]
mod verification;

#[cfg(target_arch = "wasm32")]
mod worker_glue;
