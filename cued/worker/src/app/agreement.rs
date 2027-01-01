//! What everyone agrees to before Cued keeps anything new for them
//! (`docs/privacy/agreement.toml`, standards/docs/agreements.md).
//!
//! Only the committed version counts. Someone on an older one, or on none,
//! can still see, download, clear and delete everything.

use std::sync::LazyLock;

use auth_sdk_account::product::Store;
use cued_wire::{Agree, Agreement};
use product_db::{Insert, Op, Select};
use serde::Deserialize;

use super::{App, Fault, Sources, column};
use crate::tables::PEOPLE;

pub(super) const COMMITTED: &str = include_str!("../../../docs/privacy/agreement.toml");

const CHANGED: Fault = Fault::Refused(409, "This changed a moment ago. Read it again first.");

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Document {
    pub version: u32,
    /// What this version changed.
    pub changed: String,
    pub points: Vec<String>,
}

/// `None` only if the file can't be read, which a test keeps from landing;
/// nobody has agreed to anything then.
pub(super) static NEWEST: LazyLock<Option<Document>> =
    LazyLock::new(|| toml::from_str(COMMITTED).ok());

#[derive(Deserialize)]
pub(super) struct Row {
    pub agreed_version: u32,
    pub agreed_at_ms: u64,
}

impl<S: Store, T: Sources> App<'_, S, T> {
    pub(super) async fn agreed(&self, account: &str) -> Result<Option<Row>, Fault> {
        let mine = Select::all(&PEOPLE).filter("account_id", Op::Eq, account);
        Ok(self.store.all(&mine).await?.into_iter().next())
    }

    /// Refuses whatever keeps or shares something new, until they agree to
    /// the newest version.
    pub(super) async fn need_agreement(&self, account: &str) -> Result<(), Fault> {
        const FIRST: Fault = Fault::Refused(
            409,
            "Read what you agree to first: open Cued again and it is the first page.",
        );
        let newest = NEWEST.as_ref().ok_or(FIRST)?.version;
        match self.agreed(account).await? {
            Some(row) if row.agreed_version == newest => Ok(()),
            _ => Err(FIRST),
        }
    }

    /// `GET /api/agreement`.
    pub(super) async fn agreement(&self, account: &str) -> Result<Agreement, Fault> {
        let newest = NEWEST.as_ref().ok_or(CHANGED)?;
        let agreed = self.agreed(account).await?.map(|row| row.agreed_version);
        Ok(Agreement {
            version: newest.version,
            changed: newest.changed.clone(),
            points: newest.points.clone(),
            agreed,
        })
    }

    /// `POST /api/agreement`, to the version they were shown.
    pub(super) async fn agree(&self, account: &str, shown: Agree) -> Result<(), Fault> {
        if NEWEST.as_ref().map(|newest| newest.version) != Some(shown.version) {
            return Err(CHANGED);
        }
        let row = Insert::row(&PEOPLE)
            .value("account_id", account)
            .value("agreed_version", i64::from(shown.version))
            .value("agreed_at_ms", column(self.now_ms))
            .or_update(&["agreed_version", "agreed_at_ms"]);
        Ok(self.store.write(&[row.into()]).await?)
    }
}
