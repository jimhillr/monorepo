//! AV4's side-by-side test suite.
//!
//! The port is finished when version 6 does what release 5.12.8 does.
//! This crate is how that is shown: one plan of made-up input is played
//! on both programs, and what each showed and saved is compared.
//!
//! 1. [`plan`] makes a plan from a seed: data steps (customers, orders,
//!    payments, products, stock, expenses: creates, changes and
//!    deletes) and click steps (every pressable thing in [`screens`],
//!    many times, in a random order), with a look at the screen and a
//!    copy of the database at set stages.
//! 2. [`run`] plays a plan through a [`driver`] and writes a results
//!    folder.
//! 3. [`compare`] reads two results folders and lists what differs,
//!    apart from the [`differences`] kept on purpose.
//!
//! Everything typed is [`made_up`]. No customer's file is an input.
//! `docs/decisions/0003-side-by-side-test-suite.md` has the design and
//! what is still to build.

pub mod choose;
#[cfg(windows)]
pub mod classic;
pub mod compare;
pub mod differences;
pub mod disk;
pub mod driver;
pub mod dump;
pub mod made_up;
pub mod plan;
pub mod rehearsal;
pub mod rng;
pub mod run;
pub mod screens;
#[cfg(windows)]
pub mod win32;
