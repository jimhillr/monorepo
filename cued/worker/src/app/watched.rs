//! What a person watched: reading it, one tap to mark, one tap to undo.

use std::collections::{BTreeMap, BTreeSet};

use auth_sdk_account::product::Store;
use cued_core::together::{Tick, tick};
use cued_core::{Day, EpisodeId, FilmId, ShowId, Watched, progress};
use cued_wire::{Mark, Marked, Progress, TitleId, WatchedTitle, What};
use product_db::{Delete, Insert, Op, Select, Write};
use serde::Deserialize;

use super::titles::Facts;
use super::{App, Fault, Sources, column};
use crate::tables::WATCHED;

/// The most episodes one tap marks. D1 runs at most 1,000 statements for
/// one request, and this leaves room for the rest of them.
const MOST_AT_ONCE: usize = 900;

/// A row of [`WATCHED`].
#[derive(Deserialize)]
pub(super) struct Row {
    item: String,
    pub title: TitleId,
    pub on_day: Day,
    at_ms: u64,
    pub went_ahead: Option<u8>,
}

impl Row {
    /// `None` for a film.
    pub fn episode(&self) -> Option<EpisodeId> {
        let number = self.item.strip_prefix("episode-")?;
        number.parse().ok().map(EpisodeId)
    }
}

/// A person's records: for the rules, and by title for the pages.
#[derive(Default)]
pub(super) struct Records {
    pub watched: Watched,
    /// The last time each title was marked.
    pub last: BTreeMap<TitleId, (Day, u64)>,
    /// What they went ahead with, though its title was together-only.
    went_ahead: Vec<(TitleId, String, Day)>,
    items: BTreeSet<String>,
}

impl Records {
    pub fn shows(&self) -> impl Iterator<Item = ShowId> + '_ {
        self.last.keys().filter_map(|title| match title {
            TitleId::Show(show) => Some(*show),
            TitleId::Film(_) => None,
        })
    }

    /// The last day they went ahead with something of `title` that `other`
    /// hasn't watched.
    pub fn went_ahead_of(&self, other: &Self, title: TitleId) -> Option<Day> {
        let ahead = self.went_ahead.iter();
        ahead
            .filter(|(of, item, _)| *of == title && !other.items.contains(item))
            .map(|(.., on)| *on)
            .max()
    }

    pub fn films(&self) -> impl Iterator<Item = FilmId> + '_ {
        self.watched.films.keys().copied()
    }
}

fn episode_item(id: EpisodeId) -> String {
    format!("episode-{}", id.0)
}

impl<S: Store, T: Sources> App<'_, S, T> {
    pub(super) async fn watched_rows(&self, account: &str) -> Result<Vec<Row>, Fault> {
        let mine = Select::all(&WATCHED).filter("account_id", Op::Eq, account);
        Ok(self.store.all(&mine).await?)
    }

    pub(super) async fn records(&self, account: &str) -> Result<Records, Fault> {
        let rows = self.watched_rows(account).await?;
        let mut records = Records::default();
        for row in rows {
            match row.title {
                TitleId::Film(film) => {
                    records.watched.films.insert(film, row.on_day);
                }
                TitleId::Show(_) => {
                    if let Some(id) = row.episode() {
                        records.watched.episodes.insert(id, row.on_day);
                    }
                }
            }
            let last = records
                .last
                .entry(row.title)
                .or_insert((row.on_day, row.at_ms));
            *last = (*last).max((row.on_day, row.at_ms));
            if row.went_ahead.is_some() {
                let ahead = (row.title, row.item.clone(), row.on_day);
                records.went_ahead.push(ahead);
            }
            records.items.insert(row.item);
        }
        Ok(records)
    }

    /// Marks what `mark` names as watched today, or takes the mark off. A
    /// together-only title is asked about first.
    pub(super) async fn mark(&self, account: &str, mark: Mark) -> Result<Marked, Fault> {
        if !mark.watched {
            self.store.write(&[unmark(account, mark.what)]).await?;
            return Ok(Marked::Done);
        }
        self.need_agreement(account).await?;
        let partner = self.partner(account).await?;
        let marked = self.together_only(account, partner.as_ref()).await?;
        let together_only = marked.contains(&mark.what.title());
        let writes = match tick(together_only, mark.go_ahead) {
            Tick::Record => self.marks(account, mark.what, false).await?,
            Tick::RecordAnyway => self.marks(account, mark.what, true).await?,
            Tick::WarnFirst => {
                // Nothing to ask about when it is all watched already.
                let new = !self.marks(account, mark.what, true).await?.is_empty();
                let answer = if new {
                    Marked::TogetherOnly
                } else {
                    Marked::Done
                };
                return Ok(answer);
            }
        };
        self.save(account, writes).await?;
        Ok(Marked::Done)
    }

    /// The rows that mark `what`, less those already there.
    async fn marks(
        &self,
        account: &str,
        what: What,
        went_ahead: bool,
    ) -> Result<Vec<Write>, Fault> {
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
                let row = self.mark_row(account, title.to_string(), title, None, went_ahead);
                return Ok(vec![row]);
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
            let season = seasons.get(id).copied();
            self.mark_row(account, episode_item(*id), title, season, went_ahead)
        };
        Ok(episodes.iter().map(row).collect())
    }

    fn mark_row(
        &self,
        account: &str,
        item: String,
        title: TitleId,
        season: Option<u32>,
        went_ahead: bool,
    ) -> Write {
        Insert::row(&WATCHED)
            .value("account_id", account)
            .value("item", item)
            .value("title", title.to_string())
            .value("season", season.map(i64::from))
            .value("on_day", self.today.to_string())
            .value("at_ms", column(self.now_ms))
            .value("went_ahead", went_ahead.then_some(1_i64))
            // The same tap from two devices at once.
            .or_update(&["at_ms"])
            .into()
    }

    /// `GET /api/watched`.
    pub(super) async fn watched_titles(&self, account: &str) -> Result<Vec<WatchedTitle>, Fault> {
        let records = self.records(account).await?;
        let facts = self.facts(records.last.keys().copied()).await?;
        let mut titles: Vec<(u64, WatchedTitle)> = records
            .last
            .iter()
            .filter_map(|(title, (on, at_ms))| {
                let facts = facts.get(title)?;
                let watched = WatchedTitle {
                    card: facts.card(),
                    on: *on,
                    progress: self.progress_of(facts, &records.watched),
                };
                Some((*at_ms, watched))
            })
            .collect();
        titles.sort_by(|(a_ms, a), (b_ms, b)| {
            (b.on, b_ms)
                .cmp(&(a.on, a_ms))
                .then(a.card.title.cmp(&b.card.title))
        });
        Ok(titles.into_iter().map(|(_, title)| title).collect())
    }

    /// How far along a show is. `None` for a film.
    pub(super) fn progress_of(&self, facts: &Facts, watched: &Watched) -> Option<Progress> {
        match facts {
            Facts::Show(show) => Some(self.progress(&show.show, watched)),
            Facts::Film(_) => None,
        }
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
