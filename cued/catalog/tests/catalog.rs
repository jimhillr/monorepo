//! The catalog against what the sources really answered (`data/README.md`).

mod recorded;

use std::collections::BTreeMap;

use cued_catalog::{Credited, Found, Kind, Paces, Source, SourceId, Unanswered};
use cued_core::{
    Day, EpisodeId, FilmId, FilmSeries, SeriesId, ShowId, Suggested, Watched, up_next,
};
use pollster::block_on;
use recorded::{CLIENT, NOW, Recorded, catalog};
use serde::Deserialize;

type Checked = Result<(), Box<dyn std::error::Error>>;

const BOND: u64 = 2_484_680;
const EON_BOND: u64 = 26_451_486;

fn on(source: Source, number: u64) -> u64 {
    let id = SourceId { source, number }.catalog_number();
    id.unwrap_or_else(|| panic!("{number} is too long"))
}

fn series_id(number: u64) -> SeriesId {
    SeriesId(on(Source::Wikidata, number))
}

fn show_id(number: u64) -> ShowId {
    ShowId(on(Source::Tvmaze, number))
}

fn titles(series: &FilmSeries) -> Vec<&str> {
    series
        .films
        .iter()
        .map(|film| film.title.as_str())
        .collect()
}

fn all_series() -> Result<BTreeMap<u64, FilmSeries>, Unanswered> {
    let found = block_on(catalog(Recorded::default()).film_series(&[series_id(BOND)], NOW))?;
    let number = |series: &FilmSeries| series.id.source_id().map_or(0, |id| id.number);
    Ok(found
        .into_iter()
        .map(|series| (number(&series), series))
        .collect())
}

/// Jim's own starter lists in `cued/watchlist/`.
#[derive(Deserialize)]
struct Watchlist {
    title: Vec<Listed>,
}

#[derive(Deserialize)]
struct Listed {
    name: String,
    year: u16,
    seasons: Option<u32>,
}

#[test]
fn cued_002_a_show_and_a_film_are_found_by_name_with_kind_and_year() {
    let shows = block_on(catalog(Recorded::default()).search("One Piece", NOW)).found;
    assert!(shows.iter().any(|found| {
        found.title == "One Piece"
            && found.year == Some(2023)
            && found.kind
                == Kind::Show {
                    show: show_id(46065),
                }
    }));

    let films = block_on(catalog(Recorded::default()).search("casino royale", NOW)).found;
    let years: Vec<Option<u16>> = films
        .iter()
        .filter(|found| found.title == "Casino Royale" && matches!(found.kind, Kind::Film { .. }))
        .map(|found| found.year)
        .collect();
    assert_eq!(years, [Some(2006), Some(1967), Some(1954), None]);
}

#[test]
fn cued_002_titles_that_are_exactly_the_words_come_first() {
    let found = block_on(catalog(Recorded::default()).search("ZOOTOPIA!", NOW)).found;
    let titles: Vec<&str> = found.iter().map(|found| found.title.as_str()).collect();
    assert_eq!(titles, ["Zootopia", "Imagining Zootopia", "Zootopia 2"]);
}

#[test]
fn cued_002_a_source_that_does_not_answer_is_named_and_the_other_still_finds() {
    let shows_down = Recorded::refusing("tvmaze", 500, None);
    let searched = block_on(catalog(shows_down).search("casino royale", NOW));
    assert_eq!(
        searched.unanswered,
        [(Source::Tvmaze, Unanswered::Status(500))]
    );
    assert_eq!(searched.found.len(), 4);

    let films_down = Recorded::refusing("wikidata", 500, None);
    let searched = block_on(catalog(films_down).search("one piece", NOW));
    assert_eq!(
        searched.unanswered,
        [(Source::Wikidata, Unanswered::Status(500))]
    );
    assert!(
        searched
            .found
            .iter()
            .any(|found| found.title == "One Piece")
    );

    let answered = block_on(catalog(Recorded::default()).search("no such thing", NOW));
    assert!(answered.found.is_empty() && answered.unanswered.is_empty());
}

#[test]
fn a_film_by_its_id_names_its_series() -> Checked {
    let ask = |number| {
        let film = FilmId(on(Source::Wikidata, number));
        block_on(catalog(Recorded::default()).film(film, NOW))
    };
    let casino = ask(151_904)?;
    assert_eq!(casino.film.title, "Casino Royale");
    assert_eq!(casino.film.released.map(Day::year), Some(2006));
    assert_eq!(casino.series, [series_id(BOND), series_id(EON_BOND)]);
    assert_eq!(ask(42), Err(Unanswered::NoSuchTitle));
    Ok(())
}

#[test]
fn cued_009_a_source_learns_only_the_words_or_the_title() -> Checked {
    let catalog = catalog(Recorded::default());
    block_on(catalog.search("casino royale", NOW));
    block_on(catalog.show(show_id(182), NOW))?;
    let sent = recorded::sent(&catalog);
    let expected = [
        "https://api.tvmaze.com/search/shows?q=casino%20royale",
        "https://query.wikidata.org/sparql?format=json&query=",
        "https://api.tvmaze.com/shows/182",
        "https://api.tvmaze.com/shows/182/episodes?specials=1",
    ];
    assert_eq!(sent.len(), expected.len());
    for (request, start) in sent.iter().zip(expected) {
        assert!(request.url.starts_with(start), "{}", request.url);
        let headers = [
            ("user-agent", CLIENT.into()),
            ("accept", "application/json".into()),
        ];
        assert_eq!(request.headers, headers);
    }
    Ok(())
}

#[test]
fn cued_005_every_bond_film_follows_from_the_first_two() -> Checked {
    let series = all_series()?;
    let both = [series[&BOND].clone(), series[&EON_BOND].clone()];
    let today: Day = "2026-12-31".parse()?;
    let seen = &both[1].films[..2];
    let watched = Watched {
        films: seen.iter().map(|film| (film.id, today)).collect(),
        ..Watched::default()
    };

    let names: BTreeMap<FilmId, (&str, Option<u16>)> = both
        .iter()
        .flat_map(|series| &series.films)
        .map(|film| (film.id, (film.title.as_str(), film.released.map(Day::year))))
        .collect();
    let mut suggested: Vec<(&str, Option<u16>)> = up_next(&watched, &[], &both, today)
        .iter()
        .map(|next| match next {
            Suggested::Film { film, .. } => names[film],
            Suggested::Show { .. } => panic!("a show from film records"),
        })
        .collect();
    suggested.sort_unstable();

    // All the films on Jim's list but the two seen, and the 1954 television
    // Casino Royale, which Wikidata counts and his list doesn't.
    let list: Watchlist = toml::from_str(include_str!("../../watchlist/bond-movies.toml"))?;
    let mut expected: Vec<(&str, Option<u16>)> = list
        .title
        .iter()
        .map(|title| (title.name.as_str(), Some(title.year)))
        .filter(|(name, _)| !["Dr. No", "From Russia with Love"].contains(name))
        .chain([("Casino Royale", Some(1954))])
        .collect();
    expected.sort_unstable();
    assert_eq!(suggested, expected);
    Ok(())
}

#[test]
fn cued_005_the_pirate_shows_have_every_season_and_point_at_the_next() -> Checked {
    let list: Watchlist = toml::from_str(include_str!("../../watchlist/pirate-shows.toml"))?;
    let today: Day = "2026-12-31".parse()?;
    let mut checked = 0;
    for number in [182, 50421, 46065, 658, 77765] {
        let facts = block_on(catalog(Recorded::default()).show(show_id(number), NOW))?;
        let show = &facts.show;
        let listed = list.title.iter().find(|title| title.name == show.title);
        let listed = listed.ok_or_else(|| format!("{} isn't on the list", show.title))?;
        let episodes = show.in_order();
        assert!(episodes.iter().all(|episode| episode.is_out(today)));
        let seasons = episodes.last().map(|episode| episode.season);
        assert_eq!(seasons, listed.seasons, "{}", show.title);

        let watched = Watched {
            episodes: [(episodes[0].id, today)].into(),
            ..Watched::default()
        };
        let next = up_next(&watched, std::slice::from_ref(show), &[], today);
        assert!(
            matches!(&next[..], [Suggested::Show { next, .. }] if *next == episodes[1].id),
            "{}",
            show.title
        );
        checked += 1;
    }
    assert_eq!(checked, list.title.len());
    Ok(())
}

#[test]
fn cued_005_a_special_is_listed_but_never_part_of_a_season() -> Checked {
    let sherlock = block_on(catalog(Recorded::default()).show(show_id(335), NOW))?;
    let specials: Vec<&str> = sherlock
        .show
        .episodes
        .iter()
        .filter(|episode| episode.is_special())
        .map(|episode| episode.name.as_str())
        .collect();
    assert!(specials.contains(&"The Abominable Bride"));
    assert_eq!(sherlock.show.in_order().len(), 12);
    assert!(sherlock.ended);
    assert_eq!(sherlock.year, Some(2010));
    Ok(())
}

#[test]
fn cued_005_well_known_series_are_whole_in_order_and_dated() -> Checked {
    let series = all_series()?;
    let whole: [(u64, &[&str]); 5] = [
        (
            // The ride has no number, so it isn't part of the trilogy.
            91558,
            &[
                "Back to the Future",
                "Back to the Future Part II",
                "Back to the Future Part III",
            ],
        ),
        (
            12_859_908,
            &["Batman Begins", "The Dark Knight", "The Dark Knight Rises"],
        ),
        (
            // Two later films have no number.
            190_214,
            &[
                "The Lord of the Rings: The Fellowship of the Ring",
                "The Lord of the Rings: The Two Towers",
                "The Lord of the Rings: The Return of the King",
            ],
        ),
        (
            // Lightyear and Toy Story 5 are both numbered 5.
            2_316_015,
            &[
                "Toy Story",
                "Toy Story 2",
                "Toy Story 3",
                "Toy Story 4",
                "Lightyear",
                "Toy Story 5",
            ],
        ),
        (
            // None of these has a number, so they go by release.
            143_039_478,
            &[
                "Alien",
                "Aliens",
                "Alien 3",
                "Alien Resurrection",
                "Prometheus",
                "Alien: Covenant",
                "Alien: Romulus",
            ],
        ),
    ];
    for (number, films) in whole {
        assert_eq!(titles(&series[&number]), films);
    }
    for (number, films) in [
        (1_210_827, 4),
        (370_180, 3),
        (98_018_448, 5),
        (868_683, 5),
        (3_225_260, 3),
        (1_587_838, 3),
        (28_956_556, 3),
        (25_540_859, 3),
    ] {
        assert_eq!(
            series[&number].films.len(),
            films,
            "{}",
            series[&number].title
        );
    }
    for film in series.values().flat_map(|series| &series.films) {
        assert!(film.released.is_some(), "{} has no date", film.title);
    }
    Ok(())
}

#[test]
fn cued_005_a_studio_or_a_character_is_not_a_series() -> Checked {
    // Zootopia is also in Walt Disney's 66 animated films.
    let zootopia = block_on(catalog(Recorded::default()).search("zootopia", NOW)).found;
    let Some(Found {
        kind: Kind::Film { series, .. },
        ..
    }) = zootopia.first()
    else {
        panic!("Zootopia wasn't found");
    };
    assert_eq!(series, &[series_id(137_809_739)]);

    // Even when asked about, none of the three is read as a series.
    let collections = Recorded::with_series("wikidata-collections.json");
    let read = block_on(catalog(collections).film_series(&[series_id(BOND)], NOW))?;
    assert_eq!(read, []);
    Ok(())
}

#[test]
fn cued_016_a_title_names_its_source_and_links_to_itself_there() {
    let show = show_id(182);
    assert_eq!(show.source_id().map(|id| id.source.name()), Some("TVmaze"));
    assert_eq!(
        show.credit_url().as_deref(),
        Some("https://www.tvmaze.com/shows/182")
    );
    let film = FilmId(on(Source::Wikidata, 151_904));
    assert_eq!(
        film.source_id().map(|id| id.source.name()),
        Some("Wikidata")
    );
    assert_eq!(
        film.credit_url().as_deref(),
        Some("https://www.wikidata.org/wiki/Q151904")
    );
    assert_eq!(FilmId(7).source_id(), None);
    let episode = EpisodeId(on(Source::Tvmaze, 13024));
    assert_eq!(
        episode.credit_url().as_deref(),
        Some("https://www.tvmaze.com/episodes/13024")
    );
}

#[test]
fn two_sources_never_share_a_catalog_number() {
    for number in [0, 1, 182, 143_039_478] {
        let numbers = [Source::Tvmaze, Source::Wikidata].map(|source| on(source, number));
        assert_ne!(numbers[0], numbers[1]);
        for (number, source) in numbers.into_iter().zip([Source::Tvmaze, Source::Wikidata]) {
            assert_eq!(
                SourceId::from_catalog_number(number).map(|id| id.source),
                Some(source)
            );
        }
    }
    let source = Source::Tvmaze;
    assert_eq!(
        SourceId {
            source,
            number: u64::MAX
        }
        .catalog_number(),
        None
    );
}

#[test]
fn a_limit_answer_stops_every_request_for_as_long_as_it_asks() -> Checked {
    let limited = catalog(Recorded::refusing("wikidata", 429, Some("9")));
    let ask = |now| block_on(limited.film_series(&[series_id(BOND)], now));
    assert_eq!(ask(NOW), Err(Unanswered::Wait { seconds: 9 }));
    assert_eq!(ask(NOW + 8), Err(Unanswered::Wait { seconds: 1 }));
    assert_eq!(recorded::sent(&limited).len(), 1);

    // The pause outlives the catalog, in what the caller keeps.
    let kept: Paces = serde_json::from_str(&serde_json::to_string(&limited.paces())?)?;
    let later = recorded::catalog_with(Recorded::default(), kept);
    let ask = |now| block_on(later.film_series(&[series_id(BOND)], now));
    assert_eq!(ask(NOW + 8), Err(Unanswered::Wait { seconds: 1 }));
    assert_eq!(recorded::sent(&later).len(), 0);
    assert!(ask(NOW + 9).is_ok());

    // The other source is still asked meanwhile.
    assert!(block_on(limited.show(show_id(182), NOW)).is_ok());
    assert_eq!(recorded::sent(&limited).len(), 3);
    Ok(())
}

#[test]
fn the_catalog_stays_inside_each_source_s_limit() {
    let busy = catalog(Recorded::default());
    let searches = (0..30).map(|_| block_on(busy.search("casino royale", NOW)));
    let waits: Vec<Vec<Source>> = searches
        .map(|searched| {
            searched
                .unanswered
                .into_iter()
                .map(|(source, _)| source)
                .collect()
        })
        .collect();
    assert!(waits[..10].iter().all(Vec::is_empty));
    assert!(
        waits[10..20]
            .iter()
            .all(|waiting| waiting == &[Source::Wikidata])
    );
    assert!(waits[20..].iter().all(|waiting| waiting.len() == 2));
    assert_eq!(recorded::sent(&busy).len(), 30);
}

#[test]
fn an_unknown_title_an_odd_answer_and_no_answer_are_told_apart() {
    let ask = |transport| {
        let catalog = catalog(transport);
        block_on(catalog.show(show_id(182), NOW)).err()
    };
    let refused = |status| ask(Recorded::refusing("tvmaze", status, None));
    assert_eq!(refused(404), Some(Unanswered::NoSuchTitle));
    assert_eq!(refused(503), Some(Unanswered::Status(503)));
    assert!(matches!(refused(200), Some(Unanswered::Unreadable(_))));
    assert!(matches!(refused(0), Some(Unanswered::Unreachable(_))));
    let film = ShowId(on(Source::Wikidata, 182));
    let not_a_show = block_on(catalog(Recorded::default()).show(film, NOW));
    assert_eq!(not_a_show, Err(Unanswered::NoSuchTitle));
}
