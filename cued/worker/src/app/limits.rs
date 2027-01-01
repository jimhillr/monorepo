//! How much one person may do in a day, so nobody uses up what everyone
//! shares (CUED-T9): Cued's rows written a day, and the title sources.

use auth_sdk_account::product::Store;
use product_db::{Insert, Op, Select, Write};
use serde::Deserialize;

use super::{App, DAY_MS, Fault, Sources, column};
use crate::tables::DAILY_USES;

/// Something limited: its name in [`DAILY_USES`], how many a day, and what
/// to say past that.
pub(super) struct Daily {
    pub what: &'static str,
    pub most: usize,
    pub words: &'static str,
}

pub(super) const LINKS: Daily = Daily {
    what: "invite",
    most: 10,
    words: "You have made many links today. Try again tomorrow.",
};

pub(super) const SUGGESTIONS: Daily = Daily {
    what: "suggest",
    most: 50,
    words: "You have suggested a lot today. Try again tomorrow.",
};

/// Requests that ask a title source something. One already in Cued's own
/// copy isn't counted.
pub(super) const LOOKUPS: Daily = Daily {
    what: "lookup",
    most: 300,
    words: "You have looked up a lot of new titles today. Try new ones tomorrow. Everything on your list still works.",
};

/// Titles listed and episodes or films marked: a third of what Cued may
/// write in a day.
pub(super) const SAVES: Daily = Daily {
    what: "save",
    most: 3_000,
    words: "You have marked a lot today, more than Cued can save for one person in a day. Go on tomorrow.",
};

#[derive(Deserialize)]
pub(super) struct Row {
    pub what: String,
    pub day: u64,
    pub uses: usize,
}

impl<S: Store, T: Sources> App<'_, S, T> {
    /// The write that counts `more` of `daily` today, unless that is past
    /// what one person may.
    pub(super) async fn count(
        &self,
        account: &str,
        daily: &Daily,
        more: usize,
    ) -> Result<Write, Fault> {
        let day = self.now_ms / DAY_MS;
        let query = Select::all(&DAILY_USES)
            .filter("account_id", Op::Eq, account)
            .filter("what", Op::Eq, daily.what);
        let rows: Vec<Row> = self.store.all(&query).await?;
        let today = rows.iter().find(|row| row.day == day);
        let uses = today.map_or(0, |row| row.uses) + more;
        if uses > daily.most {
            return Err(Fault::Refused(429, daily.words));
        }
        Ok(Insert::row(&DAILY_USES)
            .value("account_id", account)
            .value("what", daily.what)
            .value("day", column(day))
            .value("uses", i64::try_from(uses).unwrap_or(i64::MAX))
            .or_update(&["day", "uses"])
            .into())
    }

    /// Writes what a person adds to their own list and records, inside
    /// their share of the day. Taking something off is never counted.
    pub(super) async fn save(&self, account: &str, mut writes: Vec<Write>) -> Result<(), Fault> {
        if writes.is_empty() {
            return Ok(());
        }
        writes.push(self.count(account, &SAVES, writes.len()).await?);
        Ok(self.store.write(&writes).await?)
    }
}
