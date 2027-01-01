//! The hourly cron: reads titles again when their copy is due, a few at a
//! time, and forgets old searches, turns and invite links.

use auth_sdk_account::product::Store;
use cued_catalog::{Source, Unanswered};
use cued_core::{FilmId, SeriesId, ShowId};
use product_db::{Delete, Op, Order, Select, Table, Update};
use serde::Deserialize;

use super::search::LASTS_MS;
use super::{App, Fault, Sources, column};
use crate::tables::{FILM_SERIES, FILMS, INVITES, SEARCHES, SHOWS, TURNS};

/// Titles of each kind read in one run: 240 shows a day, and under half of
/// each source's limit even when all of a run falls in one minute.
const EACH: u32 = 4;

/// Longer than any source's limit looks back.
const TURNS_LAST_MS: u64 = 60 * 60 * 1000;

/// When a title its source no longer has is looked for again.
const GONE_MS: u64 = 30 * 24 * 60 * 60 * 1000;

/// What one run did.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Refreshed {
    pub shows: usize,
    pub films: usize,
    pub series: usize,
}

#[derive(Deserialize)]
struct Due {
    id: u64,
}

impl<S: Store, T: Sources> App<'_, S, T> {
    /// One run.
    ///
    /// # Errors
    ///
    /// The first source that doesn't answer, or the database's. What was
    /// read until then is kept, and the rest is still due next hour.
    pub async fn refresh(&self) -> Result<Refreshed, Fault> {
        let old = column(self.now_ms.saturating_sub(LASTS_MS));
        let forget = Delete::rows(&SEARCHES).filter("at_ms", Op::Le, old);
        let ended = Delete::rows(&INVITES).filter("ends_at_ms", Op::Le, column(self.now_ms));
        // The latest turns a source's limit still counts are kept.
        let old = column(self.now_ms.saturating_sub(TURNS_LAST_MS));
        let turns = Delete::rows(&TURNS).filter("at_ms", Op::Le, old);
        let writes = [forget.into(), ended.into(), turns.into()];
        self.store.write(&writes).await?;

        let mut done = Refreshed::default();
        for id in self.due(&SHOWS).await? {
            let read = self.read_show(ShowId(id)).await.map(|_| ());
            self.gone_or(read, &SHOWS, id).await?;
            done.shows += 1;
        }
        for id in self.due(&FILMS).await? {
            let read = self.read_film(FilmId(id)).await.map(|_| ());
            self.gone_or(read, &FILMS, id).await?;
            done.films += 1;
        }
        for id in self.due(&FILM_SERIES).await? {
            let writes = self.read_series(&[SeriesId(id)]).await?;
            if writes.is_empty() {
                self.put_off(&FILM_SERIES, id).await?;
            } else {
                self.store.write(&writes).await?;
            }
            done.series += 1;
        }
        Ok(done)
    }

    async fn due(&self, table: &'static Table) -> Result<Vec<u64>, Fault> {
        let query = Select::all(table)
            .columns(&["id"])
            .filter("due_at_ms", Op::Le, column(self.now_ms))
            .order_by("due_at_ms", Order::Asc)
            .limit(EACH);
        let rows: Vec<Due> = self.store.all(&query).await?;
        Ok(rows.into_iter().map(|row| row.id).collect())
    }

    /// A title its source dropped keeps its copy, since people's records
    /// name it, and stops holding up the others.
    async fn gone_or(
        &self,
        read: Result<(), Fault>,
        table: &'static Table,
        id: u64,
    ) -> Result<(), Fault> {
        match read {
            Err(Fault::Source(Source::Tvmaze | Source::Wikidata, Unanswered::NoSuchTitle)) => {
                self.put_off(table, id).await
            }
            other => other,
        }
    }

    async fn put_off(&self, table: &'static Table, id: u64) -> Result<(), Fault> {
        let row = Update::rows(table)
            .set("due_at_ms", column(self.now_ms + GONE_MS))
            .filter("id", Op::Eq, column(id));
        Ok(self.store.write(&[row.into()]).await?)
    }
}
