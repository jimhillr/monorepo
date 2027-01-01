//! **Download my data**: everything Cued keeps about a person, with titles
//! and episodes by name (CUED-017).

use std::collections::{BTreeMap, BTreeSet};

use auth_sdk_account::product::Store;
use cued_core::suggestion::State;
use cued_core::{Day, EpisodeId};
use cued_wire::TitleId;
use product_db::{Op, Select};
use serde::Serialize;

use super::limits::Row as Uses;
use super::titles::Facts;
use super::{App, Fault, Sources, day_of};
use crate::tables::DAILY_USES;

#[derive(Serialize)]
pub(super) struct Export {
    about: &'static str,
    made_on: Day,
    watchlist: Vec<Added>,
    watched: Vec<Seen>,
    /// Since when they share with their partner.
    sharing_since: Option<Day>,
    /// Until when their invite link works.
    invite_link_ends_on: Option<Day>,
    you_suggested: Vec<Suggested>,
    your_partner_suggested: Vec<Suggested>,
    together_only: Vec<Named>,
    agreed: Option<Agreed>,
    /// How often they did something Cued limits, on the last day they did.
    counts: Vec<Count>,
}

const ABOUT: &str = "Everything Cued keeps about you. Your partner's account ID is kept too, and is theirs, so it isn't here.";

#[derive(Serialize)]
struct Named {
    id: TitleId,
    title: String,
    year: Option<u16>,
}

#[derive(Serialize)]
struct Added {
    #[serde(flatten)]
    title: Named,
    added_on: Day,
}

#[derive(Serialize)]
struct Seen {
    #[serde(flatten)]
    title: Named,
    /// None of these for a film.
    season: Option<u32>,
    episode: Option<u32>,
    episode_name: Option<String>,
    on: Day,
    /// It was together-only, and they went ahead.
    went_ahead: bool,
}

#[derive(Serialize)]
struct Suggested {
    #[serde(flatten)]
    title: Named,
    state: State,
    on: Day,
}

#[derive(Serialize)]
struct Agreed {
    version: u32,
    on: Day,
}

#[derive(Serialize)]
struct Count {
    what: String,
    on: Day,
    times: usize,
}

impl<S: Store, T: Sources> App<'_, S, T> {
    /// `GET /api/export`. It needs no agreement and no title source.
    pub(super) async fn export(&self, account: &str) -> Result<Export, Fault> {
        let list = self.list_rows(account).await?;
        let watched = self.watched_rows(account).await?;
        let partner = self.partner(account).await?;
        let marked = self.together_only(account, partner.as_ref()).await?;
        let (sent, came) = match &partner {
            Some(partner) => (
                self.suggested(account, &partner.id).await?,
                self.suggested(&partner.id, account).await?,
            ),
            None => (Vec::new(), Vec::new()),
        };
        let every: BTreeSet<TitleId> = list
            .iter()
            .map(|row| row.title)
            .chain(watched.iter().map(|row| row.title))
            .chain(sent.iter().chain(&came).map(|row| row.title))
            .chain(marked.iter().copied())
            .collect();
        let facts = self.facts(every.iter().copied()).await?;
        let name = |id: TitleId| match facts.get(&id).map(Facts::card) {
            Some(card) => Named {
                id,
                title: card.title,
                year: card.year,
            },
            // The row still counts, even if our copy of its title is lost.
            None => Named {
                id,
                title: String::new(),
                year: None,
            },
        };
        let episodes: BTreeMap<EpisodeId, (u32, Option<u32>, String)> = facts
            .values()
            .filter_map(|facts| match facts {
                Facts::Show(show) => Some(&show.show.episodes),
                Facts::Film(_) => None,
            })
            .flatten()
            .map(|e| (e.id, (e.season, e.number, e.name.clone())))
            .collect();
        let suggested = |rows: Vec<super::suggest::Suggested>| {
            let rows = rows.into_iter().map(|row| Suggested {
                title: name(row.title),
                state: row.state,
                on: day_of(row.at_ms),
            });
            rows.collect()
        };
        let counts = Select::all(&DAILY_USES).filter("account_id", Op::Eq, account);
        let counts: Vec<Uses> = self.store.all(&counts).await?;
        Ok(Export {
            about: ABOUT,
            made_on: self.today,
            watchlist: list
                .iter()
                .map(|row| Added {
                    title: name(row.title),
                    added_on: day_of(row.added_at_ms),
                })
                .collect(),
            watched: watched
                .into_iter()
                .map(|row| {
                    let episode = row.episode().and_then(|id| episodes.get(&id));
                    Seen {
                        title: name(row.title),
                        season: episode.map(|(season, ..)| *season),
                        episode: episode.and_then(|(_, number, _)| *number),
                        episode_name: episode.map(|(.., name)| name.clone()),
                        on: row.on_day,
                        went_ahead: row.went_ahead.is_some(),
                    }
                })
                .collect(),
            sharing_since: partner.map(|partner| partner.since),
            invite_link_ends_on: self.invite_ends(account).await?.map(day_of),
            you_suggested: suggested(sent),
            your_partner_suggested: suggested(came),
            together_only: marked.into_iter().map(name).collect(),
            agreed: self.agreed(account).await?.map(|row| Agreed {
                version: row.agreed_version,
                on: day_of(row.agreed_at_ms),
            }),
            counts: counts
                .into_iter()
                .map(|row| Count {
                    what: row.what,
                    on: day_of(row.day * super::DAY_MS),
                    times: row.uses,
                })
                .collect(),
        })
    }
}
