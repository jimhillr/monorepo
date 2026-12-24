//! When each game kicks off, where nflverse's `games.csv` trails the
//! league (BEAR-013). Two cases, both fixed on the schedule itself so the
//! guide, the watch plan and every page read the same day and time:
//!
//! - **a moved game**: the season file gives its new slot and the old one
//!   (`gameday`, `gametime`, `moved_from`). The new slot is used only while
//!   nflverse still has the old one, so a correction retires itself once
//!   nflverse catches up and never hides a later move;
//! - **the last week before it is set**: nflverse lists every game at one
//!   placeholder slot until the league sets the week. Those games lose
//!   their kickoff time, which every page says as "time not set".

use super::outlet::{Outlet, Weekday, is_sunday_afternoon, weekday};
use super::season_file::SeasonFile;
use super::team_games::LAST_WEEK;
use crate::games::{Date, Game, GameType, Kickoff, Schedule, Season};

/// A moved game's new slot, and the one nflverse had when it moved.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Moved {
    /// The slot the league moved it to.
    pub to: (Date, Kickoff),
    /// The slot it had before.
    pub from: (Date, Kickoff),
}

/// `schedule` with the moved games of `file` in their new slots and
/// without the last week's placeholder times.
#[must_use]
pub fn with_league_slots(schedule: &Schedule, file: &SeasonFile) -> Schedule {
    let placeholder = schedule
        .season(file.season)
        .is_some_and(|season| last_week_is_placeholder(&season));
    let games = schedule
        .games()
        .iter()
        .map(|game| {
            let mut game = game.clone();
            if game.season != file.season || game.is_played() {
                return game;
            }
            let slot = game.gametime.map(|time| (game.gameday, time));
            match file.moved(&game.id) {
                Some(moved) if slot == Some(moved.from) => {
                    game.gameday = moved.to.0;
                    game.gametime = Some(moved.to.1);
                }
                _ if placeholder && is_last_week(&game) => game.gametime = None,
                _ => {}
            }
            game
        })
        .collect();
    Schedule::from_games(games)
}

fn is_last_week(game: &Game) -> bool {
    game.game_type == GameType::Regular && game.week == LAST_WEEK
}

/// Whether the last week still has nflverse's placeholder: none of it
/// played and every game in one slot. The league never sets it that way.
fn last_week_is_placeholder(season: &Season) -> bool {
    let mut games = season.games().iter().filter(|game| is_last_week(game));
    games.next().is_some_and(|first| {
        !first.is_played()
            && games.all(|game| {
                !game.is_played()
                    && (game.gameday, game.gametime) == (first.gameday, first.gametime)
            })
    })
}

/// The regular-season games still to be played whose kickoff needs a
/// person to look at it, in schedule order: the channel can't show a game
/// in that slot (one of the two is out of date, as when a game moved and
/// nflverse hasn't caught up), or there is no time once the week before
/// the last is played.
pub(super) fn kickoffs_to_check(season: &Season, file: &SeasonFile) -> Vec<String> {
    let last_week_is_set = season
        .week(LAST_WEEK - 1)
        .is_none_or(|week| week.remaining().next().is_none());
    season
        .remaining()
        .filter(|game| game.game_type == GameType::Regular)
        .filter(|game| match game.gametime {
            None => game.week < LAST_WEEK || last_week_is_set,
            Some(time) => !channel_fits(file, game, time),
        })
        .map(|game| game.id.clone())
        .collect()
}

/// Whether the season file's channel for `game` shows games at its slot:
/// Sunday afternoons are CBS and FOX's, Sunday nights NBC's (or a stream
/// it sells the night to, never CBS or FOX), and a regional game is on a
/// Sunday afternoon. A game the file doesn't list has nothing to disagree
/// with.
fn channel_fits(file: &SeasonFile, game: &Game, time: Kickoff) -> bool {
    let Some(entry) = file.entry(&game.id) else {
        return true;
    };
    let cbs_or_fox = entry
        .outlets
        .iter()
        .any(|outlet| matches!(outlet, Outlet::Cbs | Outlet::Fox));
    if is_sunday_afternoon(game) {
        cbs_or_fox
    } else {
        let sunday_night = weekday(game.gameday) == Weekday::Sunday && time.hour >= 18;
        !entry.regional && !(sunday_night && cbs_or_fox)
    }
}

#[cfg(test)]
#[path = "slots_tests.rs"]
mod tests;
