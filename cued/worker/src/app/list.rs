//! A person's watchlist, and the page of one title.

use std::collections::BTreeSet;

use auth_sdk_account::product::Store;
use cued_core::{Episode, Show, Watched, progress};
use cued_wire::{
    Card, Credit, Detail, EpisodeLine, Listed, Season, SeriesFilm, SeriesLine, Standing, TitleId,
    TitlePage,
};
use product_db::{Delete, Insert, Op, Select, Write};
use serde::Deserialize;

use super::titles::{Facts, StoredFilm, film_card};
use super::watched::Records;
use super::{App, Fault, Sources, column};
use crate::tables::LIST_ITEMS;

/// A row of [`LIST_ITEMS`].
#[derive(Deserialize)]
pub(super) struct Row {
    pub title: TitleId,
    pub added_at_ms: u64,
}

/// One person's list and records, for telling where a title stands with
/// them.
#[derive(Default)]
pub(super) struct Side {
    /// Every title they added, finished ones too, the latest first.
    pub added: Vec<TitleId>,
    pub records: Records,
}

impl<S: Store, T: Sources> App<'_, S, T> {
    /// Every title the person has added, the latest first.
    pub(super) async fn list_rows(&self, account: &str) -> Result<Vec<Row>, Fault> {
        let mine = Select::all(&LIST_ITEMS).filter("account_id", Op::Eq, account);
        let mut rows: Vec<Row> = self.store.all(&mine).await?;
        rows.sort_by_key(|row| (std::cmp::Reverse(row.added_at_ms), row.title));
        Ok(rows)
    }

    async fn added(&self, account: &str) -> Result<Vec<TitleId>, Fault> {
        let rows = self.list_rows(account).await?;
        Ok(rows.into_iter().map(|row| row.title).collect())
    }

    /// Every title the person has added, finished ones too.
    pub(super) async fn on_list(&self, account: &str) -> Result<BTreeSet<TitleId>, Fault> {
        Ok(self.added(account).await?.into_iter().collect())
    }

    pub(super) async fn side(&self, account: &str) -> Result<Side, Fault> {
        Ok(Side {
            added: self.added(account).await?,
            records: self.records(account).await?,
        })
    }

    /// Where a title stands with a person. One they finished is no longer on
    /// their list, though its row stays for when a tick is undone.
    pub(super) fn standing(&self, side: &Side, facts: &Facts) -> Standing {
        if self.finished(facts, &side.records.watched) {
            Standing::Watched
        } else if side.added.contains(&facts.id()) {
            Standing::Listed
        } else {
            Standing::Neither
        }
    }

    pub(super) fn finished(&self, facts: &Facts, watched: &Watched) -> bool {
        match facts {
            Facts::Show(show) => progress::caught_up(&show.show, watched, self.today),
            Facts::Film(film) => watched.film(film.film.id),
        }
    }

    /// `GET /api/watchlist`: what is left to watch, the latest added first.
    /// A watched film and a show with every released episode watched are
    /// left out.
    pub(super) async fn watchlist(&self, account: &str) -> Result<Vec<Listed>, Fault> {
        let mine = self.side(account).await?;
        let partner = self.partner(account).await?;
        let theirs = match &partner {
            Some(partner) => self.side(&partner.id).await?,
            None => Side::default(),
        };
        let marked = self.together_only(account, partner.as_ref()).await?;
        let titles = self.facts(mine.added.iter().copied()).await?;
        let left = mine.added.iter().filter_map(|id| {
            let facts = titles.get(id)?;
            (self.standing(&mine, facts) == Standing::Listed).then(|| Listed {
                card: facts.card(),
                progress: self.progress_of(facts, &mine.records.watched),
                theirs: self.standing(&theirs, facts),
                together: super::together::between(*id, &marked, &mine, &theirs),
            })
        });
        Ok(left.collect())
    }

    /// Adds a title. Adding it again changes nothing.
    pub(super) async fn add(&self, account: &str, id: TitleId) -> Result<(), Fault> {
        let mine = self.side(account).await?;
        let facts = self.facts_of(id).await?;
        if self.finished(&facts, &mine.records.watched) {
            return Err(Fault::Refused(409, "You have already watched that."));
        }
        if mine.added.contains(&id) {
            return Ok(());
        }
        self.save(account, vec![self.list_row(account, id)]).await
    }

    pub(super) fn list_row(&self, account: &str, id: TitleId) -> Write {
        Insert::row(&LIST_ITEMS)
            .value("account_id", account)
            .value("title", id.to_string())
            .value("added_at_ms", column(self.now_ms))
            // The same tap from two devices at once.
            .or_update(&["added_at_ms"])
            .into()
    }

    /// Takes a title off, and its together-only mark, which needs both.
    pub(super) async fn remove(&self, account: &str, id: TitleId) -> Result<(), Fault> {
        let row = Delete::rows(&LIST_ITEMS)
            .filter("account_id", Op::Eq, account)
            .filter("title", Op::Eq, id.to_string());
        let mut writes = vec![row.into()];
        if let Some(partner) = self.partner(account).await? {
            writes.extend(super::together::lift([account, &partner.id], id));
        }
        Ok(self.store.write(&writes).await?)
    }

    /// `GET /api/titles/<id>`.
    pub(super) async fn title(&self, account: &str, id: TitleId) -> Result<TitlePage, Fault> {
        let mine = self.side(account).await?;
        let facts = self.facts_of(id).await?;
        let detail = match &facts {
            Facts::Show(show) => self.show_detail(&show.show, show.ended, &mine.records.watched),
            Facts::Film(film) => self.film_detail(film, &mine.records).await?,
        };
        Ok(TitlePage {
            card: facts.card(),
            credit: Credit::of(id).ok_or(Fault::Refused(404, "There is no such title."))?,
            standing: self.standing(&mine, &facts),
            partner: self.with_partner(account, &mine, &facts).await?,
            detail,
        })
    }

    fn show_detail(&self, show: &Show, ended: bool, watched: &Watched) -> Detail {
        let line = |episode: &Episode| self.episode_line(episode, watched);
        let mut seasons: Vec<Season> = Vec::new();
        for episode in show.in_order() {
            match seasons.last_mut() {
                Some(season) if season.number == episode.season => {
                    season.episodes.push(line(episode));
                }
                _ => seasons.push(Season {
                    number: episode.season,
                    watched: progress::season_watched(show, episode.season, watched),
                    episodes: vec![line(episode)],
                }),
            }
        }
        let specials = show.episodes.iter().filter(|e| e.is_special());
        Detail::Show {
            ended,
            progress: self.progress(show, watched),
            seasons,
            specials: specials.map(line).collect(),
        }
    }

    pub(super) fn episode_line(&self, episode: &Episode, watched: &Watched) -> EpisodeLine {
        EpisodeLine {
            id: episode.id,
            number: episode.number,
            name: episode.name.clone(),
            released: episode.released,
            out: episode.is_out(self.today),
            watched: watched.episode(episode.id),
        }
    }

    async fn film_detail(&self, stored: &StoredFilm, records: &Records) -> Result<Detail, Fault> {
        let line = |film: &cued_core::Film| SeriesFilm {
            card: Card { ..film_card(film) },
            watched: records.watched.film(film.id),
        };
        let series = self.series_of([stored]).await?;
        Ok(Detail::Film {
            released: stored.film.released,
            out: stored.film.is_out(self.today),
            watched: records.watched.films.get(&stored.film.id).copied(),
            series: series
                .iter()
                .map(|series| SeriesLine {
                    title: series.title.clone(),
                    films: series.films.iter().map(line).collect(),
                })
                .collect(),
        })
    }
}
