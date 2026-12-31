//! Asking the account service for the email somebody signs in with now, or
//! for the account behind one ([standards decision
//! 0056](../../../standards/docs/decisions/0056-account-ids-not-emails.md)).
//! Each answer is used once and dropped: never stored, never logged.
//!
//! Until `sparkhill/issues/blue-eel-emails-2-stop.md`, Blue Eel also keeps
//! the emails it always kept, so a caller that hears [`Unknown`] falls back
//! to those. An answer of "nobody" is an answer, and never falls back: the
//! stored address may be someone else's by now.

pub use auth_sdk_account::wire::Why;

/// Nobody knows yet: a limit is reached, or the account service or Auth0
/// is down. It says nothing about the person.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Unknown;

/// The account service, or a list in the tests.
#[allow(async_fn_in_trait)] // Only this crate implements it, on one thread.
pub trait Lookup {
    /// The confirmed email `sub` has now, or `None` when they have none.
    ///
    /// # Errors
    ///
    /// [`Unknown`].
    async fn email_of(&self, sub: &str, why: Why) -> Result<Option<String>, Unknown>;

    /// The account whose confirmed email is `email`, as somebody typed it.
    ///
    /// # Errors
    ///
    /// [`Unknown`].
    async fn account_with(&self, email: &str) -> Result<Option<String>, Unknown>;
}

/// The Worker's own, over the `ACCOUNT` service binding: `None` without it.
#[cfg(target_arch = "wasm32")]
impl Lookup for Option<auth_sdk_account::product::Account> {
    async fn email_of(&self, sub: &str, why: Why) -> Result<Option<String>, Unknown> {
        let account = self.as_ref().ok_or(Unknown)?;
        account.email_of(sub, why).await.map_err(unknown)
    }

    async fn account_with(&self, email: &str) -> Result<Option<String>, Unknown> {
        let account = self.as_ref().ok_or(Unknown)?;
        account.account_with(email).await.map_err(unknown)
    }
}

/// The error says only which status the account service answered.
#[cfg(target_arch = "wasm32")]
#[allow(clippy::needless_pass_by_value)] // As `map_err` passes it.
fn unknown(error: worker::Error) -> Unknown {
    worker::console_log!("email lookup: {error}");
    Unknown
}

#[cfg(test)]
pub mod tests {
    use super::{Lookup, Unknown, Why};
    use std::cell::RefCell;

    /// The account service in the tests: who has which email now, and
    /// everything it was asked.
    #[derive(Debug, Default)]
    pub struct Accounts {
        /// `None` while nobody knows.
        pub known: Option<Vec<(&'static str, &'static str)>>,
        pub asked: RefCell<Vec<String>>,
    }

    impl Accounts {
        /// One that answers for `known` and says "nobody" of anyone else.
        #[must_use]
        pub fn with(known: &[(&'static str, &'static str)]) -> Self {
            Self {
                known: Some(known.to_vec()),
                ..Self::default()
            }
        }

        fn ask(&self, what: &str) -> Result<&[(&'static str, &'static str)], Unknown> {
            self.asked.borrow_mut().push(what.to_owned());
            self.known.as_deref().ok_or(Unknown)
        }
    }

    #[allow(clippy::unused_async_trait_impl)] // Nothing here waits.
    impl Lookup for Accounts {
        async fn email_of(&self, sub: &str, _: Why) -> Result<Option<String>, Unknown> {
            let found = self.ask(sub)?.iter().find(|(s, _)| *s == sub);
            Ok(found.map(|(_, email)| (*email).to_owned()))
        }

        async fn account_with(&self, email: &str) -> Result<Option<String>, Unknown> {
            let found = self.ask(email)?.iter().find(|(_, e)| *e == email);
            Ok(found.map(|(sub, _)| (*sub).to_owned()))
        }
    }
}
