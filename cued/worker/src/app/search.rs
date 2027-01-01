//! Searching the title sources by name.

use auth_sdk_account::product::Store;
use cued_catalog::{Found, Kind, Searched, Source, clean_words};
use cued_wire::{Card, FoundTitle, Search, Standing, TitleId};
use product_db::{Insert, Op, Select};
use serde::Deserialize;

use super::{App, Fault, Sources, column};
use crate::tables::SEARCHES;

/// How long an answer is used again for the same words.
pub(super) const LASTS_MS: u64 = 24 * 60 * 60 * 1000;

#[derive(Deserialize)]
struct Row {
    found: String,
}

impl<S: Store, T: Sources> App<'_, S, T> {
    /// `GET /api/search?q=`.
    pub(super) async fn search(&self, account: &str, typed: &str) -> Result<Search, Fault> {
        let Some(words) = clean_words(typed) else {
            return Ok(Search::default());
        };
        let Searched { found, unanswered } = match self.searched(&words).await? {
            Some(found) => Searched {
                found,
                unanswered: Vec::new(),
            },
            None => self.ask(&words).await?,
        };
        let on_list = self.on_list(account).await?;
        let watched = self.records(account).await?.watched;
        let found = found.into_iter().map(|found| {
            let id = match found.kind {
                Kind::Show { show } => TitleId::Show(show),
                Kind::Film { film, .. } => TitleId::Film(film),
            };
            let seen = matches!(id, TitleId::Film(film) if watched.film(film));
            let standing = match (seen, on_list.contains(&id)) {
                (true, _) => Standing::Watched,
                (false, true) => Standing::Listed,
                (false, false) => Standing::Neither,
            };
            let card = Card {
                id,
                title: found.title,
                year: found.year,
            };
            FoundTitle { card, standing }
        });
        let name = |(source, _): (Source, _)| source.name().to_owned();
        Ok(Search {
            found: found.collect(),
            unanswered: unanswered.into_iter().map(name).collect(),
        })
    }

    /// What the sources said to these words lately.
    async fn searched(&self, words: &str) -> Result<Option<Vec<Found>>, Fault> {
        let since = self.now_ms.saturating_sub(LASTS_MS);
        let query = Select::all(&SEARCHES)
            .filter("words", Op::Eq, words)
            .filter("at_ms", Op::Gt, column(since));
        let rows: Vec<Row> = self.store.all(&query).await?;
        Ok(rows
            .first()
            .and_then(|row| serde_json::from_str(&row.found).ok()))
    }

    /// Asks the sources, and keeps the answer when both gave one.
    async fn ask(&self, words: &str) -> Result<Searched, Fault> {
        let searched = self.sources().await?.search(words, self.now()).await;
        if let (true, Ok(found)) = (
            searched.unanswered.is_empty(),
            serde_json::to_string(&searched.found),
        ) {
            let row = Insert::row(&SEARCHES)
                .value("words", words)
                .value("found", found)
                .value("at_ms", column(self.now_ms))
                .or_update(&["found", "at_ms"]);
            self.store.write(&[row.into()]).await?;
        }
        Ok(searched)
    }
}
