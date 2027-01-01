//! The whole API on `SQLite`, the engine D1 runs, with the title sources'
//! recorded answers. A test whose name starts with a requirement checks it.
#![allow(clippy::unwrap_used)]

mod rights;
mod sharing;
mod world;

use cued_core::{EpisodeId, FilmId, ShowId};
use cued_wire::{
    Detail, Listed, Mark, Next, Search, Standing, TitleId, TitlePage, WatchedTitle, What, Why,
};
use serde_json::json;

use world::{ADA, BOB, World};

/// Black Sails: four seasons, all out.
const BLACK_SAILS: ShowId = ShowId(182 * 16 + 1);
/// Sherlock: it has specials.
const SHERLOCK: ShowId = ShowId(335 * 16 + 1);
/// One Piece: its second season came out on 2026-03-10.
const ONE_PIECE: ShowId = ShowId(46065 * 16 + 1);

const fn film(number: u64) -> FilmId {
    FilmId(number * 16 + 2)
}

/// Casino Royale (2006), in two James Bond series.
const CASINO_ROYALE: FilmId = film(151_904);
const BACK_TO_THE_FUTURE: [FilmId; 3] = [film(91540), film(109_331), film(230_552)];

fn show_id(show: ShowId) -> TitleId {
    TitleId::Show(show)
}

fn watched(what: What) -> Mark {
    Mark {
        what,
        watched: true,
        go_ahead: false,
    }
}

fn season(show: ShowId, season: u32) -> What {
    What::Season { show, season }
}

impl World {
    fn add(&self, account: &str, id: TitleId) -> u16 {
        self.post(account, "/api/watchlist", &json!({ "id": id }))
    }

    fn mark(&self, account: &str, what: What) {
        assert_eq!(self.post(account, "/api/watched", &watched(what)), 200);
    }

    fn undo(&self, account: &str, what: What) {
        let mark = Mark {
            what,
            watched: false,
            go_ahead: false,
        };
        assert_eq!(self.post(account, "/api/watched", &mark), 200);
    }

    fn list(&self, account: &str) -> Vec<TitleId> {
        let listed: Vec<Listed> = self.get(account, "/api/watchlist");
        listed.iter().map(|listed| listed.card.id).collect()
    }

    fn next(&self, account: &str) -> Vec<Next> {
        self.get(account, "/api/up-next")
    }

    fn seen(&self, account: &str) -> Vec<WatchedTitle> {
        self.get(account, "/api/watched")
    }

    fn page(&self, account: &str, id: TitleId) -> TitlePage {
        self.get(account, &format!("/api/titles/{id}"))
    }

    fn episodes(&self, show: ShowId) -> Vec<EpisodeId> {
        let Detail::Show { seasons, .. } = self.page(ADA, show_id(show)).detail else {
            panic!("a show");
        };
        let episodes = seasons.iter().flat_map(|season| &season.episodes);
        episodes.map(|episode| episode.id).collect()
    }
}

#[test]
fn cued_001_a_list_is_kept_and_only_its_owner_changes_it() {
    let mut world = World::new();
    assert_eq!(world.add(ADA, show_id(BLACK_SAILS)), 200);
    world.later(1);
    assert_eq!(world.add(ADA, TitleId::Film(CASINO_ROYALE)), 200);
    let both = [TitleId::Film(CASINO_ROYALE), show_id(BLACK_SAILS)];
    // The latest added first, and adding again moves nothing.
    assert_eq!(world.list(ADA), both);
    world.later(1);
    assert_eq!(world.add(ADA, show_id(BLACK_SAILS)), 200);
    assert_eq!(world.list(ADA), both);

    // Bob's list is his own, and nothing he does reaches hers.
    assert_eq!(world.list(BOB), []);
    let path = format!("/api/watchlist/{}", show_id(BLACK_SAILS));
    assert_eq!(world.delete(BOB, &path), 200);
    world.mark(BOB, What::Show { show: BLACK_SAILS });
    assert_eq!(world.list(ADA), both);

    assert_eq!(world.delete(ADA, &path), 200);
    assert_eq!(world.list(ADA), [TitleId::Film(CASINO_ROYALE)]);
}

#[test]
fn cued_001_what_you_finish_leaves_the_list_and_undoing_brings_it_back() {
    let world = World::new();
    world.add(ADA, show_id(BLACK_SAILS));
    world.add(ADA, TitleId::Film(CASINO_ROYALE));
    let all = What::Show { show: BLACK_SAILS };
    let film = What::Film {
        film: CASINO_ROYALE,
    };
    for season_number in 1..=3 {
        world.mark(ADA, season(BLACK_SAILS, season_number));
    }
    assert_eq!(world.list(ADA).len(), 2, "a season is left");
    world.mark(ADA, all);
    world.mark(ADA, film);
    assert_eq!(world.list(ADA), []);
    assert_eq!(world.seen(ADA).len(), 2);
    // What is watched can't be added.
    assert_eq!(world.add(ADA, show_id(BLACK_SAILS)), 409);
    assert_eq!(world.add(ADA, TitleId::Film(CASINO_ROYALE)), 409);

    world.undo(ADA, film);
    world.undo(ADA, season(BLACK_SAILS, 4));
    assert_eq!(world.list(ADA).len(), 2);
}

#[test]
fn cued_002_a_search_finds_shows_and_films_and_says_which_are_yours() {
    let world = World::new();
    let found: Search = world.get(ADA, "/api/search?q=one piece");
    let first = &found.found[0];
    assert_eq!(first.card.id, show_id(ONE_PIECE));
    assert_eq!(first.card.year, Some(2023));
    assert_eq!(first.standing, Standing::Neither);
    assert_eq!(found.unanswered, Vec::<String>::new());

    world.add(ADA, show_id(ONE_PIECE));
    let found: Search = world.get(ADA, "/api/search?q=one piece");
    assert_eq!(found.found[0].standing, Standing::Listed);
    let bobs: Search = world.get(BOB, "/api/search?q=One  Piece ");
    assert_eq!(bobs.found[0].standing, Standing::Neither);
    // The same words are asked once, however they were typed.
    let searches = world
        .asked()
        .into_iter()
        .filter(|url| url.contains("/search/"));
    assert_eq!(searches.count(), 1);

    world.mark(
        ADA,
        What::Film {
            film: CASINO_ROYALE,
        },
    );
    let films: Search = world.get(ADA, "/api/search?q=casino royale");
    let bond = films
        .found
        .iter()
        .find(|found| found.card.id == TitleId::Film(CASINO_ROYALE));
    assert_eq!(bond.unwrap().standing, Standing::Watched);
}

#[test]
fn cued_002_a_source_that_does_not_answer_is_named() {
    let world = World::new();
    world.break_source("wikidata");
    let found: Search = world.get(ADA, "/api/search?q=one piece");
    assert_eq!(found.unanswered, ["Wikidata"]);
    assert_eq!(found.found[0].card.id, show_id(ONE_PIECE));
    // An answer with a hole in it isn't kept.
    world.mend_sources();
    let found: Search = world.get(ADA, "/api/search?q=one piece");
    assert_eq!(found.unanswered, Vec::<String>::new());
}

#[test]
fn cued_003_one_tap_marks_an_episode_a_season_or_a_show_and_each_can_be_undone() {
    let world = World::new();
    let episodes = world.episodes(BLACK_SAILS);
    let progress = |world: &World| {
        let Detail::Show {
            progress, seasons, ..
        } = world.page(ADA, show_id(BLACK_SAILS)).detail
        else {
            panic!("a show");
        };
        let full = seasons.iter().filter(|season| season.watched);
        (progress.watched, full.map(|s| s.number).collect::<Vec<_>>())
    };
    let one = What::Episode {
        show: BLACK_SAILS,
        episode: episodes[0],
    };
    world.mark(ADA, one);
    world.mark(ADA, one);
    assert_eq!(progress(&world), (1, vec![]));
    world.mark(ADA, season(BLACK_SAILS, 1));
    assert_eq!(progress(&world), (8, vec![1]));
    world.mark(ADA, What::Show { show: BLACK_SAILS });
    assert_eq!(progress(&world), (38, vec![1, 2, 3, 4]));

    world.undo(ADA, one);
    assert_eq!(progress(&world), (37, vec![2, 3, 4]));
    world.undo(ADA, season(BLACK_SAILS, 2));
    assert_eq!(progress(&world), (27, vec![3, 4]));
    world.undo(ADA, What::Show { show: BLACK_SAILS });
    assert_eq!(progress(&world), (0, vec![]));
    assert_eq!(world.seen(ADA), []);
}

#[test]
fn cued_003_only_what_is_out_is_marked() {
    let mut world = World::new();
    // The day before the second season came out.
    world.on("2026-03-09");
    world.mark(ADA, What::Show { show: ONE_PIECE });
    let seen = world.seen(ADA);
    assert_eq!(seen[0].progress.unwrap().watched, 8);
    let second = *world.episodes(ONE_PIECE).last().unwrap();
    let tomorrow = watched(What::Episode {
        show: ONE_PIECE,
        episode: second,
    });
    assert_eq!(world.post(ADA, "/api/watched", &tomorrow), 409);

    // The Hunt for Gollum comes out in December 2027.
    let not_out = watched(What::Film {
        film: film(125_858_982),
    });
    assert_eq!(world.post(ADA, "/api/watched", &not_out), 409);
    let no_such = watched(What::Episode {
        show: ONE_PIECE,
        episode: EpisodeId(7),
    });
    assert_eq!(world.post(ADA, "/api/watched", &no_such), 404);
}

#[test]
fn cued_003_everything_you_watched_is_listed_newest_first() {
    let mut world = World::new();
    world.mark(ADA, season(BLACK_SAILS, 1));
    world.later(1);
    // Neither was ever on her list.
    world.mark(
        ADA,
        What::Film {
            film: CASINO_ROYALE,
        },
    );
    let titles = |world: &World| {
        let seen = world.seen(ADA);
        seen.iter()
            .map(|t| t.card.title.clone())
            .collect::<Vec<_>>()
    };
    assert_eq!(titles(&world), ["Casino Royale", "Black Sails"]);
    world.later(24);
    world.mark(ADA, season(BLACK_SAILS, 2));
    assert_eq!(titles(&world), ["Black Sails", "Casino Royale"]);
}

#[test]
fn a_day_counts_only_when_it_is_today_somewhere() {
    let mut world = World::new();
    let film = What::Film {
        film: CASINO_ROYALE,
    };
    // World starts on 2026-12-31 at 06:13 UTC.
    for (said, kept) in [
        (Some("2026-12-30"), "2026-12-30"),
        (Some("2027-01-01"), "2027-01-01"),
        (Some("2020-01-01"), "2026-12-31"),
        (Some("yesterday"), "2026-12-31"),
        (None, "2026-12-31"),
    ] {
        world.says_today_is(said);
        world.mark(ADA, film);
        assert_eq!(world.seen(ADA)[0].on.to_string(), kept, "{said:?}");
        world.undo(ADA, film);
    }
}

#[test]
fn cued_004_up_next_comes_only_from_your_own_records() {
    let world = World::new();
    assert_eq!(world.next(ADA), []);
    world.mark(ADA, season(BLACK_SAILS, 1));
    let hers = world.next(ADA);
    assert_eq!(hers.len(), 1);

    // Bob's records and lists, and her own list, change nothing.
    world.mark(BOB, What::Show { show: ONE_PIECE });
    world.mark(
        BOB,
        What::Film {
            film: BACK_TO_THE_FUTURE[0],
        },
    );
    world.add(BOB, show_id(SHERLOCK));
    world.add(ADA, show_id(SHERLOCK));
    assert_eq!(world.next(ADA), hers);
}

#[test]
fn cued_005_up_next_is_the_rest_of_the_show() {
    let world = World::new();
    for number in 1..=2 {
        world.mark(ADA, season(BLACK_SAILS, number));
    }
    let next = world.next(ADA);
    assert_eq!(next.len(), 1);
    let Why::Show {
        next: episode,
        season: number,
        seasons_left,
    } = &next[0].why
    else {
        panic!("a show");
    };
    assert_eq!((*number, episode.number), (3, Some(1)));
    assert_eq!(seasons_left, &[3, 4]);

    world.mark(ADA, What::Show { show: BLACK_SAILS });
    assert_eq!(world.next(ADA), []);
}

#[test]
fn cued_005_up_next_is_the_last_film_of_a_trilogy() {
    let world = World::new();
    for film in &BACK_TO_THE_FUTURE[..2] {
        world.mark(ADA, What::Film { film: *film });
    }
    let next = world.next(ADA);
    let left: Vec<TitleId> = next.iter().map(|next| next.card.id).collect();
    assert!(
        left.contains(&TitleId::Film(BACK_TO_THE_FUTURE[2])),
        "{next:?}"
    );
    assert!(!left.contains(&TitleId::Film(BACK_TO_THE_FUTURE[0])));
    for next in &next {
        assert!(matches!(&next.why, Why::Series { series } if series == "Back to the Future"));
    }
}

#[test]
fn cued_005_a_film_in_two_series_brings_each_bond_film_once() {
    let world = World::new();
    world.mark(
        ADA,
        What::Film {
            film: CASINO_ROYALE,
        },
    );
    let mut left: Vec<TitleId> = world.next(ADA).iter().map(|next| next.card.id).collect();
    assert!(left.len() > 20, "{}", left.len());
    let all = left.len();
    left.sort();
    left.dedup();
    assert_eq!(left.len(), all);
}

#[test]
fn cued_005_a_finished_show_comes_back_with_its_new_season() {
    let mut world = World::new();
    world.on("2026-03-09");
    world.add(ADA, show_id(ONE_PIECE));
    world.mark(ADA, What::Show { show: ONE_PIECE });
    assert_eq!(world.next(ADA), []);
    assert_eq!(world.list(ADA), []);
    world.on("2026-03-10");
    let next = world.next(ADA);
    assert!(matches!(&next[0].why, Why::Show { season: 2, .. }));
    assert_eq!(world.list(ADA), [show_id(ONE_PIECE)]);
}

#[test]
fn cued_006_a_suggestion_says_if_it_is_listed_and_never_lists_itself() {
    let world = World::new();
    for film in &BACK_TO_THE_FUTURE[..2] {
        world.mark(ADA, What::Film { film: *film });
    }
    let third = TitleId::Film(BACK_TO_THE_FUTURE[2]);
    let listed = |world: &World| {
        let next = world.next(ADA);
        next.iter()
            .find(|next| next.card.id == third)
            .unwrap()
            .listed
    };
    assert!(!listed(&world));
    assert_eq!(world.list(ADA), []);
    assert_eq!(world.add(ADA, third), 200);
    assert!(listed(&world));
}

#[test]
fn a_special_is_ticked_by_itself_and_counts_nowhere() {
    let world = World::new();
    let page = world.page(ADA, show_id(SHERLOCK));
    let Detail::Show {
        specials, progress, ..
    } = page.detail
    else {
        panic!("a show");
    };
    let special = What::Episode {
        show: SHERLOCK,
        episode: specials[0].id,
    };
    world.mark(ADA, special);
    let seen = world.seen(ADA);
    assert_eq!(seen[0].progress.unwrap().watched, 0);
    assert_eq!(seen[0].progress.unwrap().released, progress.released);
    // Clearing every season leaves it ticked.
    for number in 0..=4 {
        world.undo(ADA, season(SHERLOCK, number));
    }
    assert_eq!(world.seen(ADA).len(), 1);
}

#[test]
fn cued_016_a_title_page_names_and_links_its_source() {
    let world = World::new();
    for (id, name, url) in [
        (
            show_id(BLACK_SAILS),
            "TVmaze",
            "https://www.tvmaze.com/shows/182",
        ),
        (
            TitleId::Film(CASINO_ROYALE),
            "Wikidata",
            "https://www.wikidata.org/wiki/Q151904",
        ),
    ] {
        let credit = world.page(ADA, id).credit;
        assert_eq!((credit.source.as_str(), credit.url.as_str()), (name, url));
    }
}

#[test]
fn a_title_is_read_once_and_then_the_pages_need_no_source() {
    let world = World::new();
    world.mark(ADA, season(BLACK_SAILS, 1));
    world.mark(
        ADA,
        What::Film {
            film: CASINO_ROYALE,
        },
    );
    let asked = world.asked().len();
    world.break_source("");
    world.page(BOB, show_id(BLACK_SAILS));
    world.page(BOB, TitleId::Film(CASINO_ROYALE));
    world.add(BOB, show_id(BLACK_SAILS));
    world.next(ADA);
    world.seen(ADA);
    world.list(BOB);
    assert_eq!(world.asked().len(), asked);
}

#[test]
fn nothing_that_names_a_person_reaches_a_source() {
    let world = World::new();
    world.page(ADA, show_id(BLACK_SAILS));
    world.page(ADA, TitleId::Film(CASINO_ROYALE));
    let _: Search = world.get(ADA, "/api/search?q=one piece");
    for url in world.asked() {
        assert!(!url.contains("ada") && !url.contains("auth0"), "{url}");
    }
    // Nor do the shared tables keep who asked.
    for table in ["shows", "films", "film_series", "searches", "paces"] {
        assert!(!world.dump(table).contains(ADA), "{table}");
    }
}

#[test]
fn what_cannot_be_done_says_why_in_plain_words() {
    let world = World::new();
    let status = |method, path, body| world.ask(ADA, method, path, body).status;
    assert_eq!(status("GET", "/api/titles/show-7", ""), 404);
    assert_eq!(status("GET", "/api/titles/book-7", ""), 404);
    assert_eq!(status("GET", "/api/nothing", ""), 404);
    assert_eq!(status("PUT", "/api/watchlist", ""), 404);
    assert_eq!(status("POST", "/api/watchlist", "{"), 400);
    assert_eq!(status("POST", "/api/watched", r#"{"what":"book"}"#), 400);
    // TVmaze has no show 9.
    assert_eq!(status("GET", "/api/titles/show-145", ""), 404);

    world.break_source("tvmaze");
    let answer = world.ask(ADA, "GET", "/api/titles/show-2913", "");
    assert_eq!(answer.status, 503);
    assert!(answer.body.contains("TVmaze isn't answering"), "{answer:?}");
}

#[test]
fn past_the_days_budget_it_says_to_come_back_tomorrow() {
    let world = World::with_budget(20);
    let all = watched(What::Show { show: BLACK_SAILS });
    let body = serde_json::to_string(&all).unwrap();
    let answer = world.ask(ADA, "POST", "/api/watched", &body);
    assert_eq!(answer.status, 503);
    assert!(answer.body.contains("tomorrow"), "{answer:?}");
    // Nothing of it was kept, and reading still works.
    assert_eq!(world.seen(ADA), []);
}

#[test]
fn the_refresh_reads_what_is_due_and_forgets_old_searches() {
    let mut world = World::new();
    world.page(ADA, show_id(BLACK_SAILS));
    world.page(ADA, show_id(ONE_PIECE));
    world.page(ADA, TitleId::Film(CASINO_ROYALE));
    let _: Search = world.get(ADA, "/api/search?q=one piece");
    let nothing = super::Refreshed::default();
    assert_eq!(world.refresh().unwrap(), nothing);
    world.later(25);
    // One Piece still runs; Black Sails has ended and isn't due.
    let done = world.refresh().unwrap();
    assert_eq!((done.shows, done.films, done.series), (1, 0, 0));
    assert_eq!(world.dump("searches"), "");
    assert_eq!(world.refresh().unwrap(), nothing);
    world.later(8 * 24);
    let done = world.refresh().unwrap();
    assert_eq!((done.shows, done.films, done.series), (1, 0, 2));
}

#[test]
fn a_title_its_source_dropped_keeps_its_copy_and_waits_a_month() {
    let mut world = World::new();
    world.page(ADA, show_id(ONE_PIECE));
    world.later(25);
    world.drop_shows();
    assert_eq!(world.refresh().unwrap().shows, 1);
    assert_eq!(world.refresh().unwrap().shows, 0);
    world.page(ADA, show_id(ONE_PIECE));
}

#[test]
fn a_refresh_stops_at_a_source_that_does_not_answer() {
    let mut world = World::new();
    world.page(ADA, show_id(ONE_PIECE));
    world.later(25);
    world.break_source("tvmaze");
    assert!(world.refresh().is_err());
    world.mend_sources();
    world.later(1);
    assert_eq!(world.refresh().unwrap().shows, 1);
}
