use super::*;
use crate::Film;

pub(crate) fn day(text: &str) -> Day {
    match text.parse() {
        Ok(day) => day,
        Err(error) => panic!("{text}: {error}"),
    }
}

/// A show whose seasons have these many episodes, all released in 2010.
/// Its episodes are numbered from the show's own number times 100.
pub(crate) fn show(id: u64, title: &str, seasons: &[u32]) -> Show {
    let places = (1..)
        .zip(seasons)
        .flat_map(|(season, count)| (1..=*count).map(move |number| (season, number)));
    let episodes = (id * 100..)
        .zip(places)
        .map(|(id, (season, number))| Episode {
            id: EpisodeId(id),
            season,
            number: Some(number),
            name: format!("{season}x{number}"),
            released: Some(day("2010-01-01")),
        });
    Show {
        id: ShowId(id),
        title: title.into(),
        episodes: episodes.collect(),
    }
}

/// A record of the episodes at these places in the show.
pub(crate) fn watched_episodes(show: &Show, places: &[usize]) -> Watched {
    let ids = places.iter().map(|at| show.episodes[*at].id);
    Watched {
        episodes: ids.map(|id| (id, day("2025-06-01"))).collect(),
        ..Watched::default()
    }
}

fn series(id: u64, title: &str, films: &[u64]) -> FilmSeries {
    let films = films.iter().map(|id| Film {
        id: FilmId(*id),
        title: format!("Film {id}"),
        released: Some(day("2010-01-01")),
    });
    FilmSeries {
        id: SeriesId(id),
        title: title.into(),
        films: films.collect(),
    }
}

fn watched_films(films: &[(u64, &str)]) -> Watched {
    let films = films.iter().map(|(id, on)| (FilmId(*id), day(on)));
    Watched {
        films: films.collect(),
        ..Watched::default()
    }
}

fn film(film: u64, series: u64) -> Suggested {
    Suggested::Film {
        film: FilmId(film),
        series: SeriesId(series),
    }
}

const TODAY: &str = "2026-01-01";

#[test]
fn cued_005_three_of_five_seasons_watched_leaves_seasons_four_and_five() {
    let started = show(1, "Five seasons", &[2, 2, 2, 2, 2]);
    let other = show(2, "Never started", &[2]);
    let watched = watched_episodes(&started, &[0, 1, 2, 3, 4, 5]);
    assert_eq!(
        up_next(&watched, &[other, started.clone()], &[], day(TODAY)),
        [Suggested::Show {
            show: started.id,
            next: started.episodes[6].id,
            seasons_left: vec![4, 5],
        }]
    );
}

#[test]
fn cued_005_two_films_of_a_trilogy_watched_leaves_the_third() {
    let all = [
        series(1, "Trilogy", &[1, 2, 3]),
        series(2, "Other", &[8, 9]),
    ];
    let watched = watched_films(&[(1, "2025-01-01"), (2, "2025-01-02")]);
    assert_eq!(up_next(&watched, &[], &all, day(TODAY)), [film(3, 1)]);
}

#[test]
fn cued_005_a_series_keeps_its_own_order_and_offers_each_film_left() {
    // Watched the middle film first.
    let all = [series(1, "Trilogy", &[7, 2, 5])];
    let watched = watched_films(&[(2, "2025-01-01")]);
    assert_eq!(
        up_next(&watched, &[], &all, day(TODAY)),
        [film(7, 1), film(5, 1)]
    );
}

#[test]
fn cued_005_a_skipped_episode_is_next_and_its_season_is_left() {
    let show = show(1, "Skipped one", &[3, 1]);
    let watched = watched_episodes(&show, &[0, 2, 3]);
    assert_eq!(
        up_next(&watched, std::slice::from_ref(&show), &[], day(TODAY)),
        [Suggested::Show {
            show: show.id,
            next: show.episodes[1].id,
            seasons_left: vec![1],
        }]
    );
}

#[test]
fn cued_005_episodes_are_taken_in_order_however_they_arrive() {
    let show_in_order = show(1, "Shuffled", &[2, 2]);
    let watched = watched_episodes(&show_in_order, &[0]);
    let mut shuffled = show_in_order.clone();
    shuffled.episodes.reverse();
    assert_eq!(
        up_next(&watched, &[shuffled], &[], day(TODAY)),
        up_next(&watched, &[show_in_order], &[], day(TODAY))
    );
}

#[test]
fn cued_005_what_is_not_released_or_a_special_is_left_out() {
    let mut show = show(1, "Running", &[1, 3]);
    show.episodes[1].released = Some(day("2026-01-02"));
    show.episodes[2].released = None;
    show.episodes[3].number = None;
    let watched = watched_episodes(&show, &[0]);
    let shows = [show];
    assert_eq!(up_next(&watched, &shows, &[], day(TODAY)), []);
    // On its release day the show comes back.
    assert_eq!(
        up_next(&watched, &shows, &[], day("2026-01-02")),
        [Suggested::Show {
            show: shows[0].id,
            next: shows[0].episodes[1].id,
            seasons_left: vec![2],
        }]
    );

    let mut coming = series(1, "Coming", &[1, 2, 3]);
    coming.films[1].released = Some(day("2026-01-02"));
    coming.films[2].released = None;
    let watched = watched_films(&[(1, "2025-01-01")]);
    assert_eq!(up_next(&watched, &[], &[coming], day(TODAY)), []);
}

#[test]
fn cued_005_a_finished_show_and_a_film_in_no_series_suggest_nothing() {
    let show = show(1, "Finished", &[2]);
    let mut watched = watched_episodes(&show, &[0, 1]);
    watched.films.insert(FilmId(50), day("2025-01-01"));
    let all = [series(1, "Not started", &[1, 2])];
    assert_eq!(up_next(&watched, &[show], &all, day(TODAY)), []);
}

#[test]
fn cued_005_a_film_in_two_series_is_suggested_once() {
    let all = [
        series(1, "B, the wider series", &[1, 2, 3]),
        series(2, "A, the trilogy", &[2, 3]),
    ];
    let watched = watched_films(&[(2, "2025-01-01")]);
    assert_eq!(
        up_next(&watched, &[], &all, day(TODAY)),
        [film(3, 2), film(1, 1)]
    );
}

#[test]
fn cued_004_nothing_watched_suggests_nothing() {
    let shows = [show(1, "A show", &[2])];
    let all = [series(1, "A series", &[1, 2])];
    assert_eq!(up_next(&Watched::default(), &shows, &all, day(TODAY)), []);
}

#[test]
fn cued_004_the_latest_watched_comes_first_then_title_then_id() {
    let all = [
        series(9, "Same day, later title", &[1, 2]),
        series(8, "Same day", &[3, 4]),
        series(7, "Same day", &[5, 6]),
        series(6, "Watched last", &[7, 8]),
    ];
    let mut backward = all.clone();
    backward.reverse();
    let on = "2025-01-01";
    let watched = watched_films(&[(1, on), (3, on), (5, on), (7, "2025-01-02")]);
    let expected = [film(8, 6), film(6, 7), film(4, 8), film(2, 9)];
    assert_eq!(up_next(&watched, &[], &all, day(TODAY)), expected);
    assert_eq!(up_next(&watched, &[], &backward, day(TODAY)), expected);
}

#[test]
fn cued_004_a_show_and_a_series_that_tie_keep_one_order() {
    let show = show(1, "Pirates", &[2]);
    let mut watched = watched_episodes(&show, &[0]);
    watched.films.insert(FilmId(1), day("2025-06-01"));
    let all = [series(1, "Pirates", &[1, 2])];
    let suggested = up_next(&watched, &[show], &all, day(TODAY));
    assert!(matches!(
        suggested.as_slice(),
        [Suggested::Show { .. }, Suggested::Film { .. }]
    ));
}
