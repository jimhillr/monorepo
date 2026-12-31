//! What a person watched: reading it, one tap to mark, one tap to undo.

use std::collections::BTreeMap;

use auth_sdk_account::product::Store;
use cued_catalog::Transport;
use cued_core::{Day, EpisodeId, FilmId, ShowId, Watched, progress};
use cued_wire::{Mark, Progress, TitleId, WatchedTitle, What};
use product_db::{Delete, Insert, Op, Select, Write};
use serde::Deserialize;

use super::titles::film_card;
use super::{App, Fault, column};
use crate::tables::WATCHED;

/// The most episodes one tap marks. D1 runs at most 1,000 statements for
/// one request, and this leaves room for the rest of them.
const MOST_AT_ONCE: usize = 900;

/// A row of [`WATCHED`].
#[derive(Deserialize)]
struct Row {
    item: String,
    title: TitleId,
    on_day: Day,
    at_ms: u64,
}

/// A person's records: for the rules, and by title for the pages.
#[derive(Default)]
pub(super) struct Records {
    pub watched: Watched,
    /// The last time each title was marked.
    pub last: BTreeMap<TitleId, (Day, u64)>,
}

impl Records {
    pub fn shows(&self) -> impl Iterator<Item = ShowId> + '_ {
        self.last.keys().filter_map(|title| match title {
            TitleId::Show(show) => Some(*show),
            TitleId::Film(_) => None,
        })
    }

    pub fn films(&self) -> impl Iterator<Item = FilmId> + '_ {
        self.watched.films.keys().copied()
    }
}

fn episode_item(id: EpisodeId) -> String {
    format!("episode-{}", id.0)
}

impl<S: Store, T: Transport> App<'_, S, T> {
    pub(super) async fn records(&self, account: &str) -> Result<Records, Fault> {
        let mine = Select::all(&WATCHED).filter("account_id", Op::Eq, account);
        let rows: Vec<Row> = self.store.all(&mine).await?;
        let mut records = Records::default();
        for row in rows {
            match row.title {
                TitleId::Film(film) => {
                    records.watched.films.insert(film, row.on_day);
                }
                TitleId::Show(_) => {
                    let number = row.item.strip_prefix("episode-");
                    if let Some(id) = number.and_then(|number| number.parse().ok()) {
                        records.watched.episodes.insert(EpisodeId(id), row.on_day);
                    }
                }
            }
            let last = records
                .last
                .entry(row.title)
                .or_insert((row.on_day, row.at_ms));
            *last = (*last).max((row.on_day, row.at_ms));
        }
        Ok(records)
    }

    /// Marks what `mark` names as watched today, or takes the mark off.
    pub(super) async fn mark(&self, account: &str, mark: Mark) -> Result<(), Fault> {
        let writes = if mark.watched {
            self.marks(account, mark.what).await?
        } else {
            vec![unmark(account, mark.what)]
        };
        if writes.is_empty() {
            return Ok(());
        }
        Ok(self.store.write(&writes).await?)
    }

    async fn marks(&self, account: &str, what: What) -> Result<Vec<Write>, Fault> {
        const NOT_OUT: Fault = Fault::Refused(409, "That isn't out yet.");
        let records = self.records(account).await?;
        let (show, episodes) = match what {
            What::Film { film } => {
                if !self.film(film).await?.film.is_out(self.today) {
                    return Err(NOT_OUT);
                }
                if records.watched.film(film) {
                    return Ok(Vec::new());
                }
                let title = TitleId::Film(film);
                return Ok(vec![self.mark_row(account, title.to_string(), title, None)]);
            }
            What::Episode { show, episode } => {
                let stored = self.show(show).await?.show;
                let Some(found) = stored.episodes.iter().find(|e| e.id == episode) else {
                    return Err(Fault::Refused(404, "There is no such episode."));
                };
                if !found.is_out(self.today) {
                    return Err(NOT_OUT);
                }
                let new = !records.watched.episode(episode);
                (stored, if new { vec![episode] } else { Vec::new() })
            }
            What::Season { show, season } => {
                let stored = self.show(show).await?.show;
                let marks = progress::to_mark(&stored, Some(season), &records.watched, self.today);
                (stored, marks)
            }
            What::Show { show } => {
                let stored = self.show(show).await?.show;
                let marks = progress::to_mark(&stored, None, &records.watched, self.today);
                (stored, marks)
            }
        };
        if episodes.len() > MOST_AT_ONCE {
            let words = "That is too many episodes at once. Mark it a season at a time.";
            return Err(Fault::Refused(409, words));
        }
        let title = TitleId::Show(show.id);
        // A special is in no season, so clearing one leaves it alone.
        let in_season = show.episodes.iter().filter(|e| !e.is_special());
        let seasons: BTreeMap<EpisodeId, u32> = in_season.map(|e| (e.id, e.season)).collect();
        let row = |id: &EpisodeId| {
            self.mark_row(account, episode_item(*id), title, seasons.get(id).copied())
        };
        Ok(episodes.iter().map(row).collect())
    }

    fn mark_row(&self, account: &str, item: String, title: TitleId, season: Option<u32>) -> Write {
        Insert::row(&WATCHED)
            .value("account_id", account)
            .value("item", item)
            .value("title", title.to_string())
            .value("season", season.map(i64::from))
            .value("on_day", self.today.to_string())
            .value("at_ms", column(self.now_ms))
            // The same tap from two devices at once.
            .or_update(&["at_ms"])
            .into()
    }

    /// `GET /api/watched`.
    pub(super) async fn watched_titles(&self, account: &str) -> Result<Vec<WatchedTitle>, Fault> {
        let records = self.records(account).await?;
        let shows = self.shows(records.shows()).await?;
        let films = self.films(records.films()).await?;
        let mut titles: Vec<(u64, WatchedTitle)> = records
            .last
            .iter()
            .filter_map(|(title, (on, at_ms))| {
                let (card, progress) = match title {
                    TitleId::Show(id) => {
                        let show = shows.get(id)?;
                        (
                            show.card(),
                            Some(self.progress(&show.show, &records.watched)),
                        )
                    }
                    TitleId::Film(id) => (film_card(&films.get(id)?.film), None),
                };
                let on = *on;
                Some((*at_ms, WatchedTitle { card, on, progress }))
            })
            .collect();
        titles.sort_by(|(a_ms, a), (b_ms, b)| {
            (b.on, b_ms)
                .cmp(&(a.on, a_ms))
                .then(a.card.title.cmp(&b.card.title))
        });
        Ok(titles.into_iter().map(|(_, title)| title).collect())
    }

    /// Released episodes that aren't specials, and how many are watched.
    pub(super) fn progress(&self, show: &cued_core::Show, watched: &Watched) -> Progress {
        let released: Vec<EpisodeId> = show
            .in_order()
            .iter()
            .filter(|episode| episode.is_out(self.today))
            .map(|episode| episode.id)
            .collect();
        Progress {
            watched: released.iter().filter(|id| watched.episode(**id)).count(),
            released: released.len(),
        }
    }
}

/// Takes marks off. It needs nothing from the title, so it works for one
/// whose episode has since gone from its source.
fn unmark(account: &str, what: What) -> Write {
    let mine = Delete::rows(&WATCHED).filter("account_id", Op::Eq, account);
    let title = what.title().to_string();
    let of_title = mine.filter("title", Op::Eq, title);
    match what {
        What::Film { .. } | What::Show { .. } => of_title,
        What::Season { season, .. } => of_title.filter("season", Op::Eq, i64::from(season)),
        What::Episode { episode, .. } => of_title.filter("item", Op::Eq, episode_item(episode)),
    }
    .into()
}
