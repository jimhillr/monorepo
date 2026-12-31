//! Shows, seasons and episodes from [TVmaze](https://www.tvmaze.com/api).

use cued_core::{Day, Episode, EpisodeId, Show, ShowId};
use serde::Deserialize;

use crate::pace::Limit;
use crate::words::in_url;
use crate::{Found, Kind, Source, SourceId, Unanswered};

/// `TVmaze` allows at least 20 calls every 10 seconds per address.
pub(crate) const LIMIT: Limit = Limit {
    requests: 20,
    seconds: 10,
};

const API: &str = "https://api.tvmaze.com";

/// A show with every episode `TVmaze` lists, and what decides when to read it
/// again.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ShowFacts {
    pub show: Show,
    pub year: Option<u16>,
    /// It has ended, so no new episodes are expected.
    pub ended: bool,
    /// A small poster, when `TVmaze` has one.
    pub poster: Option<String>,
}

#[derive(Deserialize)]
struct Hit {
    show: Facts,
}

#[derive(Deserialize)]
struct Facts {
    id: u64,
    name: String,
    status: Option<String>,
    premiered: Option<String>,
    image: Option<Image>,
}

#[derive(Deserialize)]
struct Image {
    medium: Option<String>,
}

#[derive(Deserialize)]
struct Listed {
    id: u64,
    name: Option<String>,
    season: Option<u32>,
    number: Option<u32>,
    airdate: Option<String>,
}

pub(crate) fn search_url(words: &str) -> String {
    format!("{API}/search/shows?q={}", in_url(words))
}

pub(crate) fn show_url(number: u64) -> String {
    format!("{API}/shows/{number}")
}

pub(crate) fn episodes_url(number: u64) -> String {
    format!("{API}/shows/{number}/episodes?specials=1")
}

pub(crate) fn read_search(body: &str) -> Result<Vec<Found>, Unanswered> {
    let hits: Vec<Hit> = serde_json::from_str(body).map_err(|why| Unanswered::unreadable(&why))?;
    Ok(hits
        .into_iter()
        .filter_map(|Hit { show }| {
            Some(Found {
                kind: Kind::Show {
                    show: ShowId(number(show.id)?),
                },
                year: day(show.premiered.as_deref()).map(Day::year),
                poster: show.image.and_then(|image| image.medium),
                title: show.name,
            })
        })
        .collect())
}

pub(crate) fn read_show(show: &str, episodes: &str) -> Result<ShowFacts, Unanswered> {
    let facts: Facts = serde_json::from_str(show).map_err(|why| Unanswered::unreadable(&why))?;
    let listed: Vec<Listed> =
        serde_json::from_str(episodes).map_err(|why| Unanswered::unreadable(&why))?;
    let id = number(facts.id).ok_or_else(|| Unanswered::unreadable(&"show ID"))?;
    let episodes = listed.into_iter().filter_map(|episode| {
        Some(Episode {
            id: EpisodeId(number(episode.id)?),
            season: episode.season.unwrap_or(0),
            // Specials have a season but no number, which is how the rules
            // know them.
            number: episode.number,
            name: episode.name.unwrap_or_default(),
            released: day(episode.airdate.as_deref()),
        })
    });
    Ok(ShowFacts {
        year: day(facts.premiered.as_deref()).map(Day::year),
        ended: facts.status.as_deref() == Some("Ended"),
        poster: facts.image.and_then(|image| image.medium),
        show: Show {
            id: ShowId(id),
            title: facts.name,
            episodes: episodes.collect(),
        },
    })
}

fn number(number: u64) -> Option<u64> {
    let source = Source::Tvmaze;
    SourceId { source, number }.catalog_number()
}

/// An episode with no date yet has an empty one.
fn day(text: Option<&str>) -> Option<Day> {
    text?.parse().ok()
}
