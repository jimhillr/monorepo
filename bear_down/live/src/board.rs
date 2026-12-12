//! The scoreboard file from one fetch to the next: what the Durable Object
//! stores after each poll ([`refresh`]) and what each request gets
//! ([`serve`]).

use crate::budget::Allowance;
use crate::crosscheck;
use crate::format::{FeedState, Game, Scoreboard};
use crate::schedule;
use crate::source::SourceError;
use crate::time;

/// Past this age a file still marked live is served as `stale`: the page
/// takes live scores down after 2 minutes (decision 0015, point 6).
pub const STALE_AFTER: u64 = 2 * 60;
/// The longest a page waits between asks when nothing is on.
pub const IDLE_PAGE_POLL: u64 = 3600;

/// The file after one poll of `seat` at `now`. A failed fetch keeps the
/// last scores and marks them `stale`, so the page shows their age rather
/// than a guess.
#[must_use]
pub fn refresh(
    previous: Option<&Scoreboard>,
    seat: &str,
    fetched: Result<Vec<Game>, SourceError>,
    now: u64,
) -> Scoreboard {
    let mut board = previous
        .cloned()
        .unwrap_or_else(|| Scoreboard::empty(FeedState::Idle, seat));
    board.source = seat.into();
    match fetched {
        Ok(mut games) => {
            crosscheck::carry_over(&mut games, &board.games);
            board.state = if schedule::live(&games, now) {
                FeedState::Live
            } else {
                FeedState::Idle
            };
            board.games = games;
            board.fetched_at = time::format(now);
        }
        Err(_) => board.state = FeedState::Stale,
    }
    board
}

/// What one request at `now` gets: the stored file with its poll hint, or
/// "paused" with no scores once the day's cap is spent.
#[must_use]
pub fn serve(stored: &Scoreboard, allowance: Allowance, now: u64) -> Scoreboard {
    match allowance {
        Allowance::Paused { until_midnight } => Scoreboard {
            next_poll_seconds: until_midnight,
            ..Scoreboard::empty(FeedState::Paused, &stored.source)
        },
        Allowance::Serve { page_poll } => {
            let mut board = stored.clone();
            let age = time::parse(&board.fetched_at).map(|t| now.saturating_sub(t));
            if board.state == FeedState::Live && age.is_none_or(|a| a > STALE_AFTER) {
                board.state = FeedState::Stale;
            }
            board.next_poll_seconds = match board.state {
                FeedState::Live | FeedState::Stale => page_poll,
                FeedState::Idle | FeedState::NoSource | FeedState::Paused => {
                    schedule::next_alarm(&board.games, now, schedule::POLL_SECONDS)
                        .clamp(page_poll, IDLE_PAGE_POLL)
                }
            };
            board
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::format::{FinalCheck, GameState};
    use crate::source::{Fixture, Source};

    fn at(text: &str) -> u64 {
        time::parse(text).unwrap_or_default()
    }

    fn fixture() -> Vec<Game> {
        Fixture
            .parse(Fixture.built_in())
            .unwrap_or_else(|e| panic!("{e}"))
    }

    const DURING: &str = "2026-12-13T19:42:10Z";

    #[test]
    fn a_poll_during_games_is_live_and_dated() {
        let board = refresh(None, "fixture", Ok(fixture()), at(DURING));
        assert_eq!(board.state, FeedState::Live);
        assert_eq!(board.fetched_at, DURING);
        assert_eq!(board.source, "fixture");
    }

    #[test]
    fn a_failed_poll_keeps_the_scores_and_says_stale() {
        let good = refresh(None, "fixture", Ok(fixture()), at(DURING));
        let bad = refresh(
            Some(&good),
            "fixture",
            Err(SourceError("timeout".into())),
            at("2026-12-13T19:42:20Z"),
        );
        assert_eq!(bad.state, FeedState::Stale);
        assert_eq!(bad.games, good.games);
        assert_eq!(bad.fetched_at, DURING);
    }

    #[test]
    fn a_confirmed_final_survives_the_next_poll() {
        let mut first = refresh(None, "fixture", Ok(fixture()), at(DURING));
        for g in first
            .games
            .iter_mut()
            .filter(|g| g.state == GameState::Final)
        {
            g.final_check = FinalCheck::Confirmed;
        }
        let next = refresh(Some(&first), "fixture", Ok(fixture()), at(DURING) + 10);
        let jax = next.games.iter().find(|g| g.id == "2026_15_JAX_HOU");
        assert_eq!(jax.map(|g| g.final_check), Some(FinalCheck::Confirmed));
    }

    #[test]
    fn serving_sets_the_poll_hint() {
        let board = refresh(None, "fixture", Ok(fixture()), at(DURING));
        let out = serve(&board, Allowance::Serve { page_poll: 15 }, at(DURING) + 5);
        assert_eq!(out.state, FeedState::Live);
        assert_eq!(out.next_poll_seconds, 15);
    }

    #[test]
    fn an_old_live_file_is_served_as_stale() {
        let board = refresh(None, "fixture", Ok(fixture()), at(DURING));
        let out = serve(
            &board,
            Allowance::Serve { page_poll: 15 },
            at(DURING) + STALE_AFTER + 1,
        );
        assert_eq!(out.state, FeedState::Stale);
    }

    #[test]
    fn paused_has_no_scores_and_waits_for_midnight() {
        let board = refresh(None, "fixture", Ok(fixture()), at(DURING));
        let out = serve(
            &board,
            Allowance::Paused {
                until_midnight: 15_470,
            },
            at(DURING),
        );
        assert_eq!(out.state, FeedState::Paused);
        assert_eq!(out.games, vec![]);
        assert_eq!(out.next_poll_seconds, 15_470);
    }

    #[test]
    fn no_source_asks_rarely() {
        let board = Scoreboard::empty(FeedState::NoSource, "none");
        let out = serve(&board, Allowance::Serve { page_poll: 15 }, at(DURING));
        assert_eq!(out.next_poll_seconds, IDLE_PAGE_POLL);
    }
}
