//! A person's watchlist, and the page of one title.

use std::collections::BTreeSet;

use auth_sdk_account::product::Store;
use cued_catalog::Transport;
use cued_core::{Episode, Show, Watched, progress};
use cued_wire::{
    Card, Credit, Detail, EpisodeLine, Listed, Season, SeriesFilm, SeriesLine, Standing, TitleId,
    TitlePage,
};
use product_db::{Delete, Insert, Op, Select};
use serde::Deserialize;

use super::titles::{StoredFilm, film_card};
use super::watched::Records;
use super::{App, Fault, column};
use crate::tables::LIST_ITEMS;

/// A row of [`LIST_ITEMS`].
#[derive(Deserialize)]
struct Row {
    title: TitleId,
    added_at_ms: u64,
}

impl<S: Store, T: Transport> App<'_, S, T> {
    async fn rows(&self, account: &str) -> Result<Vec<Row>, Fault> {
        let mine = Select::all(&LIST_ITEMS).filter("account_id", Op::Eq, account);
        let mut rows: Vec<Row> = self.store.all(&mine).await?;
        rows.sort_by_key(|row| (std::cmp::Reverse(row.added_at_ms), row.title));
        Ok(rows)
    }

    /// Every title the person has added, finished ones too.
    pub(super) async fn on_list(&self, account: &str) -> Result<BTreeSet<TitleId>, Fault> {
        let rows = self.rows(account).await?;
        Ok(rows.into_iter().map(|row| row.title).collect())
    }

    /// `GET /api/watchlist`: what is left to watch, the latest added first.
    /// A watched film and a show with every released episode watched are
    /// left out.
    pub(super) async fn watchlist(&self, account: &str) -> Result<Vec<Listed>, Fault> {
        let rows = self.rows(account).await?;
        let watched = self.records(account).await?.watched;
        let shows = rows.iter().filter_map(|row| match row.title {
            TitleId::Show(show) => Some(show),
            TitleId::Film(_) => None,
        });
        let shows = self.shows(shows).await?;
        let films = rows.iter().filter_map(|row| match row.title {
            TitleId::Film(film) => Some(film),
            TitleId::Show(_) => None,
        });
        let films = self.films(films).await?;
        let left = rows.iter().filter_map(|row| match row.title {
            TitleId::Show(id) => {
                let show = shows.get(&id)?;
                let left = !progress::caught_up(&show.show, &watched, self.today);
                left.then(|| Listed {
                    card: show.card(),
                    progress: Some(self.progress(&show.show, &watched)),
                })
            }
            TitleId::Film(id) => (!watched.film(id)).then_some(Listed {
                card: film_card(&films.get(&id)?.film),
                progress: None,
            }),
        });
        Ok(left.collect())
    }

    /// Adds a title. Adding it again changes nothing.
    pub(super) async fn add(&self, account: &str, id: TitleId) -> Result<(), Fault> {
        let watched = self.records(account).await?.watched;
        let finished = match id {
            TitleId::Show(show) => {
                progress::caught_up(&self.show(show).await?.show, &watched, self.today)
            }
            TitleId::Film(film) => {
                self.film(film).await?;
                watched.film(film)
            }
        };
        if finished {
            return Err(Fault::Refused(409, "You have already watched that."));
        }
        let row = Insert::row(&LIST_ITEMS)
            .value("account_id", account)
            .value("title", id.to_string())
            .value("added_at_ms", column(self.now_ms));
        if self.on_list(account).await?.contains(&id) {
            return Ok(());
        }
        // The same tap from two devices at once.
        let row = row.or_update(&["added_at_ms"]);
        Ok(self.store.write(&[row.into()]).await?)
    }

    pub(super) async fn remove(&self, account: &str, id: TitleId) -> Result<(), Fault> {
        let row = Delete::rows(&LIST_ITEMS)
            .filter("account_id", Op::Eq, account)
            .filter("title", Op::Eq, id.to_string());
        Ok(self.store.write(&[row.into()]).await?)
    }

    /// `GET /api/titles/<id>`.
    pub(super) async fn title(&self, account: &str, id: TitleId) -> Result<TitlePage, Fault> {
        let listed = self.on_list(account).await?.contains(&id);
        let records = self.records(account).await?;
        let (card, finished, detail) = match id {
            TitleId::Show(show) => {
                let stored = self.show(show).await?;
                let finished = progress::caught_up(&stored.show, &records.watched, self.today);
                let detail = self.show_detail(&stored.show, stored.ended, &records.watched);
                (stored.card(), finished, detail)
            }
            TitleId::Film(film) => {
                let stored = self.film(film).await?;
                let finished = records.watched.film(film);
                let detail = self.film_detail(&stored, &records).await?;
                (film_card(&stored.film), finished, detail)
            }
        };
        let standing = match (finished, listed) {
            (true, _) => Standing::Watched,
            (false, true) => Standing::Listed,
            (false, false) => Standing::Neither,
        };
        let credit = Credit::of(id).ok_or(Fault::Refused(404, "There is no such title."))?;
        Ok(TitlePage {
            card,
            credit,
            standing,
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
