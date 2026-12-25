//! What Blue Eel's adults agree to, and whether they agreed to it as it is
//! now (standards decision 0057, `../../../standards/docs/agreements.md`).
//!
//! Each document is one committed file with a `version`. The database keeps
//! the version each account agreed to and when, and only the committed
//! version is live: someone who agreed to an older one is asked again, and
//! until they agree nothing new is kept or shared for them. Seeing, saving,
//! correcting, pausing, stopping and deleting always work.
//!
//! | Document | Kept | Checked by |
//! | --- | --- | --- |
//! | `learner-notice.toml` | `blue_eel_adults.notice`, each grant's `notice` | [`newest`] |
//! | `expert-agreement.toml` | `blue_eel_expert_asks.agreement` | [`crate::asks::agreed`] |
//! | `school-notice.toml` | `blue_eel_schools.terms` | [`crate::schools`] |
//! | `consent-form.txt` | each form's `wording` | [`crate::grants::forms`] |

use product_db::{Op, Update, Write};
use serde::Deserialize;

use crate::api::ApiResponse;
use crate::feedback::store::FeedbackDb as Db;
use crate::guardians::consent::Notice;
use crate::guardians::tables::ADULTS;
use crate::guardians::{AdultRow, adult_of, history, unreadable};

/// The expert agreement, as committed.
pub const EXPERT: &str = include_str!("../../docs/privacy/expert-agreement.toml");

/// What someone who agreed to an older notice is told when they try
/// something that would keep or share more.
pub const NOTICE_FIRST: &str = "what Blue Eel keeps has changed since you agreed; read it and agree on My learners or My class first";

/// The history event an adult agreeing to a newer notice writes, with an
/// empty learner ID; its detail is `notice` and the version.
pub const NOTICE_AGREED: &str = "notice_agreed";

/// `expert-agreement.toml`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExpertAgreement {
    pub version: u32,
    /// What the newest version changed.
    pub changed: String,
    pub terms: Vec<String>,
}

impl ExpertAgreement {
    /// The committed file.
    ///
    /// # Errors
    ///
    /// The file doesn't parse (a test keeps that from landing).
    pub fn committed() -> Result<Self, toml::de::Error> {
        toml::from_str(EXPERT)
    }
}

/// Whether `adult` agreed to the learner notice as it is now. A notice that
/// can't be read is nobody's.
#[must_use]
pub(crate) fn is_newest(adult: &AdultRow) -> bool {
    Notice::committed().is_ok_and(|n| i64::from(n.version) == adult.notice)
}

/// Refuses an adult who agreed to an older learner notice.
///
/// # Errors
///
/// A 409 that says where to read it and agree.
pub(crate) fn newest(adult: &AdultRow) -> Result<(), ApiResponse> {
    if is_newest(adult) {
        Ok(())
    } else {
        Err(ApiResponse::error(409, NOTICE_FIRST))
    }
}

/// [`newest`] for the account `sub`. Someone who never answered the adult
/// question agreed to nothing yet, and what asks for that question refuses
/// them itself.
///
/// # Errors
///
/// As [`newest`], or a 503 when the database can't be read.
pub(crate) async fn newest_for<D: Db>(db: &D, sub: &str) -> Result<(), ApiResponse> {
    match adult_of(db, sub).await.map_err(|_| unreadable())? {
        Some(adult) => newest(&adult),
        None => Ok(()),
    }
}

/// `sub` agrees to the learner notice at `seen`, which must be the
/// committed one. The adult question isn't asked again: their answer to it
/// hasn't changed.
///
/// # Errors
///
/// A 409 when `seen` isn't the notice as it is now.
pub(crate) fn agree(sub: &str, seen: u32, now: u64) -> Result<Vec<Write>, ApiResponse> {
    if !Notice::committed().is_ok_and(|n| n.version == seen) {
        return Err(ApiResponse::error(
            409,
            "the notice changed; read it again first",
        ));
    }
    Ok(vec![
        Update::rows(&ADULTS)
            .set("notice", i64::from(seen))
            .filter("sub", Op::Eq, sub)
            .into(),
        history("", sub, NOTICE_AGREED, &format!("notice {seen}"), now),
    ])
}

#[cfg(test)]
pub(crate) mod tests;
