//! AV4's rules without a screen.
//!
//! AV4 is a customer and order manager for direct-sales representatives,
//! first written in Visual Basic 6. This crate is the port of what the old
//! program decided: how an order adds up, what a balance is called, which
//! number a new customer gets and what a new database holds. The desktop
//! app (Dioxus) sits on top of it and adds nothing to those rules.
//!
//! Each rule here names the legacy routine it came from, so a reader can
//! put the two side by side. `docs/legacy/` in this project maps the old
//! source files.

pub mod campaign;
pub mod customer;
pub mod db;
pub mod earnings;
pub mod money;
pub mod order;
pub mod payments;
pub mod payments_tab;
pub mod products;
pub mod text;
pub mod totals;

pub use money::Money;
