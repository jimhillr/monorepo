//! Up next: `cued_core`'s rule over the person's own records and our copy
//! of the titles, and nothing else.

use std::collections::BTreeMap;

use auth_sdk_account::product::Store;
use cued_catalog::Transport;
use cued_core::{Film, FilmId, FilmSeries, SeriesId, Show, Suggested, up_next};
use cued_wire::{Next, TitleId, Why};

use super::titles::film_card;
use super::{App, Fault};

impl<S: Store, T: Transport> App<'_, S, T> {
    /// `GET /api/up-next`.
    pub(super) async fn up_next(&self, account: &str) -> Result<Vec<Next>, Fault> {
        let records = self.records(account).await?;
        let stored = self.shows(records.shows()).await?;
        let films = self.films(records.films()).await?;
        let series = self.series_of(films.values()).await?;
        let on_list = self.on_list(account).await?;

        let shows: Vec<Show> = stored.values().map(|stored| stored.show.clone()).collect();
        let suggested = up_next(&records.watched, &shows, &series, self.today);

        let names: BTreeMap<SeriesId, &FilmSeries> =
            series.iter().map(|series| (series.id, series)).collect();
        let all_films: BTreeMap<FilmId, &Film> = series
            .iter()
            .flat_map(|series| &series.films)
            .map(|film| (film.id, film))
            .collect();
        let next = suggested
            .into_iter()
            .filter_map(|suggested| match suggested {
                Suggested::Show {
                    show,
                    next,
                    seasons_left,
                } => {
                    let stored = stored.get(&show)?;
                    let episode = stored.show.episodes.iter().find(|e| e.id == next)?;
                    Some(Next {
                        card: stored.card(),
                        listed: on_list.contains(&TitleId::Show(show)),
                        why: Why::Show {
                            next: self.episode_line(episode, &records.watched),
                            season: episode.season,
                            seasons_left,
                        },
                    })
                }
                Suggested::Film { film, series } => Some(Next {
                    card: film_card(all_films.get(&film)?),
                    listed: on_list.contains(&TitleId::Film(film)),
                    why: Why::Series {
                        series: names.get(&series)?.title.clone(),
                    },
                }),
            });
        Ok(next.collect())
    }
}
