//! Asking the account service for an email, or for the account behind one
//! ([standards decision 0056](../../../../standards/docs/decisions/0056-account-ids-not-emails.md)).
//! Use the answer and drop it: never store or log it.

use serde::Serialize;
use serde::de::DeserializeOwned;
use worker::{Headers, Method, Result};

use super::Account;
use crate::wire::{
    ACCOUNT_LOOKUP, AccountFound, AccountWith, EMAIL_LOOKUP, EmailFound, EmailOf, Why,
};

impl Account {
    /// The confirmed email `sub` has now. `None` when there is none to
    /// use: the account is unknown, unconfirmed, blocked or being deleted.
    ///
    /// # Errors
    ///
    /// Nobody knows yet: a limit is reached, or Auth0 is down. Ask again
    /// later; it says nothing about the account.
    pub async fn email_of(&self, sub: &str, why: Why) -> Result<Option<String>> {
        let sub = sub.to_owned();
        let found: EmailFound = self.look_up(EMAIL_LOOKUP, &EmailOf { sub, why }).await?;
        Ok(found.email)
    }

    /// The ID of the account whose confirmed email is `email`, as somebody
    /// typed it. Check the ID against the product's own table, and give one
    /// answer for "no account" and "not one of ours".
    ///
    /// # Errors
    ///
    /// As [`Account::email_of`].
    pub async fn account_with(&self, email: &str) -> Result<Option<String>> {
        let email = email.to_owned();
        let found: AccountFound = self.look_up(ACCOUNT_LOOKUP, &AccountWith { email }).await?;
        Ok(found.sub)
    }

    async fn look_up<T: DeserializeOwned>(&self, what: &str, ask: &impl Serialize) -> Result<T> {
        let path = format!("/v1/{}/{what}", self.product);
        let body = serde_json::to_string(ask)?;
        let mut response = self
            .send(&path, Method::Post, Headers::new(), Some(body))
            .await?;
        match response.status_code() {
            200 => response.json().await,
            status => Err(format!("the account service answered {status}").into()),
        }
    }
}
