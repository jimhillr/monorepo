//! An account's current email, and the account behind an email
//! ([standards decision 0056](../../../../standards/docs/decisions/0056-account-ids-not-emails.md)
//! items 5 to 7). Nothing found is kept or logged.
//!
//! There is one "nothing" for an account that is unknown, unconfirmed,
//! blocked or being deleted, so a product never learns which.

use auth_sdk_account::wire::{Standing, Why};
use product_db::Error;

use super::turns::LookupError;
use super::{Db, Products, Service};
use crate::vendor::{User, Vendor};

/// The longest email address there can be.
const LONGEST_EMAIL: usize = 254;

/// What a lookup answers.
#[derive(Debug, PartialEq, Eq)]
pub struct Looked {
    /// The email, or the account ID.
    pub found: Option<String>,
    /// Lookups this product has made today for the same reason, to log.
    pub today: u64,
}

impl<D: Db, V: Vendor, P: Products> Service<'_, D, V, P> {
    /// The confirmed email of `sub`, for `product`.
    ///
    /// # Errors
    ///
    /// [`LookupError`], when nobody knows yet.
    pub async fn email_of(
        &self,
        product: &str,
        sub: &str,
        why: Why,
    ) -> Result<Looked, LookupError> {
        let today = self.turn(product, why.name()).await?;
        let user = match sub {
            // Auth0 would list every user.
            "" => None,
            sub => self.vendor.user(sub).await.map_err(LookupError::Vendor)?,
        };
        let email = user.and_then(User::confirmed_email);
        // Asked last, so a delete that came meanwhile counts.
        let found = match email {
            Some(email) if self.is_open(sub).await? => Some(email),
            _ => None,
        };
        Ok(Looked { found, today })
    }

    /// The account whose confirmed email is `typed`, for `product`.
    ///
    /// # Errors
    ///
    /// As [`Service::email_of`].
    pub async fn account_with(&self, product: &str, typed: &str) -> Result<Looked, LookupError> {
        let today = self.turn(product, "find").await?;
        let Some(email) = address(typed) else {
            return Ok(Looked { found: None, today });
        };
        let users = self.vendor.users_with(&email).await;
        let mut subs = users
            .map_err(LookupError::Vendor)?
            .into_iter()
            .filter_map(|user| {
                let sub = user.user_id.clone()?;
                (user.confirmed_email()?.to_lowercase() == email).then_some(sub)
            });
        // With two, nobody can say which one was meant.
        let found = match (subs.next(), subs.next()) {
            (Some(sub), None) if self.is_open(&sub).await? => Some(sub),
            _ => None,
        };
        Ok(Looked { found, today })
    }

    async fn is_open(&self, sub: &str) -> Result<bool, Error> {
        Ok(self.standing(sub).await?.standing == Standing::Open)
    }
}

/// `typed` as Auth0 keeps it, in lower case; `None` when it can't be an
/// address, which saves a call.
fn address(typed: &str) -> Option<String> {
    let email = typed.trim().to_lowercase();
    let (name, host) = email.split_once('@')?;
    let odd = |c: char| c.is_whitespace() || c.is_control();
    let good = !name.is_empty()
        && !host.is_empty()
        && !host.contains('@')
        && !email.contains(odd)
        && email.len() <= LONGEST_EMAIL;
    good.then_some(email)
}
