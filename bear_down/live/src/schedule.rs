//! When the Durable Object wakes (decision 0015, point 2): about every 10
//! seconds while a game is on, and otherwise once, ten minutes before the
//! next kickoff. Alarms, never a Cron Trigger.

use crate::format::{Game, GameState};
use crate::time;

/// Seconds between polls while a game is on.
pub const POLL_SECONDS: u64 = 10;
/// How long before kickoff polling starts.
pub const WAKE_BEFORE_KICKOFF: u64 = 10 * 60;
/// A game that kicked off this long ago and isn't final is still polled:
/// long games, weather delays.
pub const LONGEST_GAME: u64 = 5 * 3600;
/// The longest sleep, so a flexed or added game is seen within hours.
pub const LONGEST_SLEEP: u64 = 6 * 3600;

/// A game is in its window: on, or about to start, or past kickoff and not
/// yet final.
fn in_window(game: &Game, now: u64) -> bool {
    if game.state.is_on() {
        return true;
    }
    if game.state != GameState::Scheduled {
        return false;
    }
    time::parse(&game.kickoff)
        .is_some_and(|kickoff| now + WAKE_BEFORE_KICKOFF >= kickoff && now < kickoff + LONGEST_GAME)
}

/// Any game in `games` is in its window at `now`.
#[must_use]
pub fn live(games: &[Game], now: u64) -> bool {
    games.iter().any(|g| in_window(g, now))
}

/// Seconds from `now` until the next alarm, polling every `poll` seconds
/// while a game is on (the source's own pace, [`POLL_SECONDS`] at the
/// least).
#[must_use]
pub fn next_alarm(games: &[Game], now: u64, poll: u64) -> u64 {
    let poll = poll.max(POLL_SECONDS);
    if live(games, now) {
        return poll;
    }
    games
        .iter()
        .filter(|g| g.state == GameState::Scheduled)
        .filter_map(|g| time::parse(&g.kickoff))
        .filter(|&kickoff| kickoff > now)
        .map(|kickoff| kickoff.saturating_sub(WAKE_BEFORE_KICKOFF + now))
        .min()
        .map_or(LONGEST_SLEEP, |wait| wait.clamp(poll, LONGEST_SLEEP))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::format::FinalCheck;

    fn game(state: GameState, kickoff: &str) -> Game {
        Game {
            id: "2026_15_CHI_GB".into(),
            state,
            kickoff: kickoff.into(),
            away: "CHI".into(),
            home: "GB".into(),
            away_score: 0,
            home_score: 0,
            period: 0,
            clock: String::new(),
            possession: String::new(),
            changed_at: kickoff.into(),
            final_check: FinalCheck::Unchecked,
        }
    }

    fn at(text: &str) -> u64 {
        time::parse(text).unwrap_or_default()
    }

    const KICKOFF: &str = "2026-12-13T18:00:00Z";

    #[test]
    fn polls_every_ten_seconds_while_a_game_is_on() {
        let games = [game(GameState::InProgress, KICKOFF)];
        assert_eq!(
            next_alarm(&games, at("2026-12-13T19:00:00Z"), POLL_SECONDS),
            10
        );
        let games = [game(GameState::Halftime, KICKOFF)];
        assert_eq!(
            next_alarm(&games, at("2026-12-13T19:30:00Z"), POLL_SECONDS),
            10
        );
    }

    #[test]
    fn a_source_can_ask_less_often() {
        let games = [game(GameState::InProgress, KICKOFF)];
        assert_eq!(next_alarm(&games, at("2026-12-13T19:00:00Z"), 15), 15);
        // Never faster than the floor.
        assert_eq!(
            next_alarm(&games, at("2026-12-13T19:00:00Z"), 1),
            POLL_SECONDS
        );
    }

    #[test]
    fn starts_ten_minutes_before_kickoff() {
        let games = [game(GameState::Scheduled, KICKOFF)];
        assert_eq!(
            next_alarm(&games, at("2026-12-13T17:30:00Z"), POLL_SECONDS),
            20 * 60
        );
        assert_eq!(
            next_alarm(&games, at("2026-12-13T17:50:00Z"), POLL_SECONDS),
            10
        );
        // Kickoff passed but the source still says scheduled: keep asking.
        assert_eq!(
            next_alarm(&games, at("2026-12-13T18:05:00Z"), POLL_SECONDS),
            10
        );
    }

    #[test]
    fn sleeps_at_most_six_hours() {
        let games = [game(GameState::Scheduled, "2026-12-20T18:00:00Z")];
        assert_eq!(
            next_alarm(&games, at("2026-12-14T05:00:00Z"), POLL_SECONDS),
            LONGEST_SLEEP
        );
        assert_eq!(
            next_alarm(&[], at("2026-12-14T05:00:00Z"), POLL_SECONDS),
            LONGEST_SLEEP
        );
    }

    #[test]
    fn finals_and_postponed_games_need_no_polling() {
        let games = [
            game(GameState::Final, KICKOFF),
            game(GameState::Off, KICKOFF),
        ];
        assert_eq!(
            next_alarm(&games, at("2026-12-13T19:00:00Z"), POLL_SECONDS),
            LONGEST_SLEEP
        );
    }

    #[test]
    fn a_game_stuck_on_scheduled_stops_after_five_hours() {
        let games = [game(GameState::Scheduled, KICKOFF)];
        assert!(!live(&games, at("2026-12-13T23:00:00Z")));
    }
}
