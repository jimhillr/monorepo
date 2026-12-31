//! The product Worker's half: its delete handler.
//!
//! A product that keeps rows in `product_db` tables with an owner column
//! uses [`OwnedTables`]; one with its own store implements [`Handler`].
//! Either way its Worker mounts `worker::route`, and refuses every
//! signed-in call of an account that is closed ([`OwnedTables::closed`]).

#[cfg(target_arch = "wasm32")]
mod lookup;
mod owned;
#[cfg(target_arch = "wasm32")]
mod route;

pub use owned::{OwnedTables, Store};
#[cfg(target_arch = "wasm32")]
pub use route::{Account, route};

use crate::wire::{Applied, Current, Standing};

/// What a product does with somebody's rows. The account service may ask
/// for the same thing twice, so each must be safe to repeat.
#[allow(async_fn_in_trait)] // Workers run on one thread.
pub trait Handler {
    /// Hide everything `sub` has and refuse their calls until
    /// [`Handler::open`].
    ///
    /// # Errors
    ///
    /// Why it couldn't; the account service asks again later.
    async fn close(&self, sub: &str) -> Result<(), String>;

    /// Bring everything back.
    ///
    /// # Errors
    ///
    /// As [`Handler::close`].
    async fn open(&self, sub: &str) -> Result<(), String>;

    /// Delete everything for good, files and grants included.
    ///
    /// # Errors
    ///
    /// As [`Handler::close`].
    async fn erase(&self, sub: &str) -> Result<(), String>;
}

/// Does what `current` says for `sub`.
///
/// # Errors
///
/// The handler's, so the account service keeps asking.
pub async fn apply(handler: &impl Handler, sub: &str, current: Current) -> Result<Applied, String> {
    match current.standing {
        Standing::Open => handler.open(sub).await?,
        Standing::Closed { .. } => handler.close(sub).await?,
        Standing::Erase => handler.erase(sub).await?,
    }
    Ok(Applied { rev: current.rev })
}
