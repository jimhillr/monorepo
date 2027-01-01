//! Titles two partners keep to watch together (CUED-013, CUED-014).

use std::collections::BTreeSet;

use auth_sdk_account::product::Store;
use cued_core::together;
use cued_wire::{Standing, TitleId, Together};
use product_db::{Delete, Insert, Op, Select, Write};
use serde::Deserialize;

use super::list::Side;
use super::pairing::Partner;
use super::{App, Fault, Sources};
use crate::tables::TOGETHER_ONLY;

#[derive(Deserialize)]
struct Row {
    title: TitleId,
}

impl<S: Store, T: Sources> App<'_, S, T> {
    /// The titles `account` and their partner marked.
    pub(super) async fn together_only(
        &self,
        account: &str,
        partner: Option<&Partner>,
    ) -> Result<BTreeSet<TitleId>, Fault> {
        let Some(partner) = partner else {
            return Ok(BTreeSet::new());
        };
        let marked = Select::all(&TOGETHER_ONLY)
            .filter("account_id", Op::Eq, account)
            .filter("partner_id", Op::Eq, partner.id.as_str());
        let rows: Vec<Row> = self.store.all(&marked).await?;
        Ok(rows.into_iter().map(|row| row.title).collect())
    }

    /// Sets the mark on a title both have, or lifts it. Either may.
    pub(super) async fn set_together_only(
        &self,
        account: &str,
        id: TitleId,
        on: bool,
    ) -> Result<(), Fault> {
        const NOT_BOTH: Fault = Fault::Refused(409, "It has to be on both your lists first.");
        let partner = self.need_partner(account).await?;
        let both = [account, partner.id.as_str()];
        if !on {
            return Ok(self.store.write(&lift(both, id)).await?);
        }
        self.need_agreement(account).await?;
        let facts = self.facts_of(id).await?;
        let mine = self.standing(&self.side(account).await?, &facts);
        let theirs = self.standing(&self.side(&partner.id).await?, &facts);
        together::mark(mine == Standing::Listed, theirs == Standing::Listed)
            .map_err(|_| NOT_BOTH)?;
        let row = |one: &str, other: &str| -> Write {
            Insert::row(&TOGETHER_ONLY)
                .value("account_id", one)
                .value("title", id.to_string())
                .value("partner_id", other)
                .or_update(&["partner_id"])
                .into()
        };
        let writes = vec![row(both[0], both[1]), row(both[1], both[0])];
        self.save(account, writes).await
    }
}

/// Takes the mark off for both.
pub(super) fn lift(both: [&str; 2], id: TitleId) -> [Write; 2] {
    both.map(|account| {
        Delete::rows(&TOGETHER_ONLY)
            .filter("account_id", Op::Eq, account)
            .filter("title", Op::Eq, id.to_string())
            .into()
    })
}

/// What `mine` sees of a title's mark.
pub(super) fn between(
    id: TitleId,
    marked: &BTreeSet<TitleId>,
    mine: &Side,
    theirs: &Side,
) -> Together {
    Together {
        only: marked.contains(&id),
        went_ahead: theirs.records.went_ahead_of(&mine.records, id),
    }
}
