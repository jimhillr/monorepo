//! Films and film series from
//! [Wikidata's query service](https://www.wikidata.org/wiki/Wikidata:SPARQL_query_service).

use std::cmp::Reverse;
use std::collections::BTreeMap;

use cued_core::{Day, Film, FilmId, FilmSeries, SeriesId};
use serde::Deserialize;

use crate::pace::Limit;
use crate::words::in_url;
use crate::{Found, Kind, Source, SourceId, Unanswered};

/// Fewer than the 60 seconds of computing a minute the service gives each
/// client: each query here takes 1 to 2 seconds.
pub(crate) const LIMIT: Limit = Limit {
    requests: 10,
    seconds: 60,
};

const API: &str = "https://query.wikidata.org/sparql";
const SEARCH: &str = include_str!("wikidata/search.rq");
const FILM: &str = include_str!("wikidata/film.rq");
const SERIES: &str = include_str!("wikidata/series.rq");

/// Collections that Wikidata calls film series but nobody watches as one, so
/// one film seen would put dozens in Up next. The queries already leave out
/// shared universes and brands.
const NOT_SERIES: [(u64, &str); 3] = [
    (56_070_713, "Walt Disney Animation Studios feature film"),
    (104_830_727, "Studio Ghibli Feature Films"),
    (2_111_133, "Batman in film"),
];

/// More films than this is a collection too. James Bond, the longest real
/// series checked, has 28.
const MOST_FILMS: usize = 40;

/// A film, and the series to ask [`crate::Catalog::film_series`] about.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FilmFacts {
    pub film: Film,
    pub series: Vec<SeriesId>,
}

#[derive(Deserialize)]
struct Answer<T> {
    results: Results<T>,
}

#[derive(Deserialize)]
struct Results<T> {
    bindings: Vec<T>,
}

#[derive(Deserialize)]
struct Text {
    value: String,
}

#[derive(Deserialize)]
struct FilmRow {
    film: Text,
    title: Option<Text>,
    dates: Option<Text>,
    series: Option<Text>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SeriesRow {
    series: Text,
    series_title: Option<Text>,
    film: Text,
    title: Option<Text>,
    place: Option<Text>,
    dates: Option<Text>,
}

pub(crate) fn search_url(words: &str) -> String {
    url(&SEARCH.replace("$WORDS", words))
}

pub(crate) fn film_url(number: u64) -> String {
    url(&FILM.replace("$FILM", &format!("wd:Q{number}")))
}

/// `None` when none of these are series worth asking about.
pub(crate) fn series_url(series: &[SeriesId]) -> Option<String> {
    let mut numbers: Vec<u64> = series
        .iter()
        .filter_map(|series| SourceId::from_catalog_number(series.0))
        .filter(|id| id.source == Source::Wikidata && is_series(id.number))
        .map(|id| id.number)
        .collect();
    numbers.sort_unstable();
    numbers.dedup();
    let names: Vec<String> = numbers.iter().map(|n| format!("wd:Q{n}")).collect();
    (!names.is_empty()).then(|| url(&SERIES.replace("$SERIES", &names.join(" "))))
}

fn url(query: &str) -> String {
    format!("{API}?format=json&query={}", in_url(query))
}

pub(crate) fn read_search(body: &str) -> Result<Vec<Found>, Unanswered> {
    let found = read_films(body)?.into_iter().map(|facts| Found {
        year: facts.film.released.map(Day::year),
        poster: None,
        title: facts.film.title,
        kind: Kind::Film {
            film: facts.film.id,
            released: facts.film.released,
            series: facts.series,
        },
    });
    Ok(found.collect())
}

pub(crate) fn read_film(body: &str) -> Result<FilmFacts, Unanswered> {
    read_films(body)?.pop().ok_or(Unanswered::NoSuchTitle)
}

/// The films in an answer that have a name to show.
fn read_films(body: &str) -> Result<Vec<FilmFacts>, Unanswered> {
    let answer: Answer<FilmRow> =
        serde_json::from_str(body).map_err(|why| Unanswered::unreadable(&why))?;
    let rows = answer.results.bindings.into_iter();
    Ok(rows
        .filter_map(|row| {
            let mut series: Vec<SeriesId> = words(row.series.as_ref())
                .filter_map(item)
                .filter(|number| is_series(*number))
                .filter_map(|number| catalog(number).map(SeriesId))
                .collect();
            series.sort_unstable();
            Some(FilmFacts {
                film: Film {
                    id: FilmId(catalog(item(&row.film.value)?)?),
                    title: row.title?.value,
                    released: earliest(row.dates.as_ref()),
                },
                series,
            })
        })
        .collect())
}

pub(crate) fn read_series(body: &str) -> Result<Vec<FilmSeries>, Unanswered> {
    let answer: Answer<SeriesRow> =
        serde_json::from_str(body).map_err(|why| Unanswered::unreadable(&why))?;
    let mut found: BTreeMap<u64, (String, Vec<Placed>)> = BTreeMap::new();
    for row in answer.results.bindings {
        let Some(series) = item(&row.series.value).filter(|number| is_series(*number)) else {
            continue;
        };
        let (Some(film), Some(title)) = (item(&row.film.value).and_then(catalog), row.title) else {
            continue;
        };
        let (name, films) = found.entry(series).or_default();
        if let Some(title) = row.series_title {
            *name = title.value;
        }
        films.push(Placed {
            place: row.place.and_then(|place| place.value.parse().ok()),
            film: Film {
                id: FilmId(film),
                title: title.value,
                released: earliest(row.dates.as_ref()),
            },
        });
    }
    Ok(found
        .into_iter()
        .filter(|(_, (_, films))| films.len() <= MOST_FILMS)
        .filter_map(|(series, (title, films))| {
            Some(FilmSeries {
                id: SeriesId(catalog(series)?),
                title,
                films: in_order(films),
            })
        })
        .collect())
}

/// A film and its number in the series, if anyone gave it one.
struct Placed {
    place: Option<f64>,
    film: Film,
}

/// Puts a series in order. When at least two films are numbered, the ones
/// with no number are extras, such as a short or a ride, and are left out.
/// Films with no number between them go by release, and so do two films that
/// share a number.
fn in_order(mut films: Vec<Placed>) -> Vec<Film> {
    if films.iter().filter(|film| film.place.is_some()).count() >= 2 {
        films.retain(|film| film.place.is_some());
    } else {
        for film in &mut films {
            film.place = None;
        }
    }
    let place = |film: &Placed| film.place.unwrap_or(0.0);
    films.sort_by(|a, b| {
        let released = |film: &Placed| (Reverse(film.film.released.is_some()), film.film.released);
        place(a)
            .total_cmp(&place(b))
            .then_with(|| released(a).cmp(&released(b)))
            .then_with(|| a.film.id.cmp(&b.film.id))
    });
    films.into_iter().map(|placed| placed.film).collect()
}

fn is_series(number: u64) -> bool {
    NOT_SERIES.iter().all(|(not, _)| *not != number)
}

/// The number in `Q42` or in an item's full address.
fn item(text: &str) -> Option<u64> {
    text.rsplit('/').next()?.strip_prefix('Q')?.parse().ok()
}

fn catalog(number: u64) -> Option<u64> {
    let source = Source::Wikidata;
    SourceId { source, number }.catalog_number()
}

fn words(text: Option<&Text>) -> impl Iterator<Item = &str> {
    text.into_iter()
        .flat_map(|text| text.value.split_whitespace())
}

/// The first release anywhere, from dates written `1962-10-05/11`: the day
/// and how exact it is.
fn earliest(dates: Option<&Text>) -> Option<Day> {
    words(dates).filter_map(day_out).min()
}

/// The day by which the film was out: the last one of the year or month when
/// that is all Wikidata knows, so nothing is suggested before it is out.
fn day_out(date: &str) -> Option<Day> {
    let (day, precision) = date.split_once('/')?;
    let day: Day = day.parse().ok()?;
    match precision {
        "9" => Day::new(day.year(), 12, 31).ok(),
        "10" => Some(day.end_of_month()),
        "11" => Some(day),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_film_is_out_at_the_end_of_a_vague_date() {
        let out = |text: &str| day_out(text).map(|day| day.to_string());
        assert_eq!(out("1963-10-10/11").as_deref(), Some("1963-10-10"));
        assert_eq!(out("1964-02-01/10").as_deref(), Some("1964-02-29"));
        assert_eq!(out("1963-01-01/9").as_deref(), Some("1963-12-31"));
        assert_eq!(out("1960-01-01/8"), None);
        assert_eq!(out("-0044-03-15/11"), None);
        assert_eq!(out(""), None);
    }

    #[test]
    fn collections_are_never_asked_about() {
        let ids: Vec<SeriesId> = NOT_SERIES
            .iter()
            .filter_map(|(number, _)| catalog(*number).map(SeriesId))
            .collect();
        assert_eq!(ids.len(), NOT_SERIES.len());
        assert_eq!(series_url(&ids), None);
    }
}
