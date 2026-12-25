//! A product's Admin area ([standards decision 0055](../../../standards/docs/decisions/0055-each-product-stands-on-its-own.md)
//! item 8), the same in every product because each mounts this library:
//!
//! - [`Attention`]: what waits for the product's admin, as counts and one
//!   date. The product's API Worker answers it from a Workers RPC method,
//!   `attention()`, which only a Worker bound to it can call, and pane
//!   shows it. It can't hold a name, an address or any text.
//! - [`Inbox`]: the four inboxes, in the order and words every product and
//!   pane use.
//! - `ui` (feature `ui`): the Admin inbox page, the front door to them.

pub mod attention;
pub mod inbox;

#[cfg(feature = "ui")]
pub mod ui;

pub use attention::{Attention, Day, Fresh, Open, Privacy};
pub use inbox::Inbox;
