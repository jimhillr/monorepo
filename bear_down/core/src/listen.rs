//! The best free, legal way to hear a game (BEAR-029): the team's own
//! station near home, Westwood One for national games, or a team stream
//! the league leaves open outside its home area. Where each team's station
//! and stream stand is [`TEAMS`]; the words are `words::listen`.
//!
//! The rules, checked 2026-12-29:
//! - Every team's local station carries all its games, free over the air.
//! - Westwood One carries every national game (nights, holidays, late
//!   Saturdays, games abroad and the playoffs) and streams them free across
//!   the US, but has no Sunday afternoon games.
//! - On a Sunday afternoon the league keeps phones to the home area, and
//!   some teams open their stream to everyone on a computer.

use crate::games::{Date, Kickoff};
use crate::watch::{Weekday, weekday};

/// The day the stations, pages and rules here were last checked.
pub const CHECKED: &str = "2026-12-29";
/// Westwood One's page, with its free player.
pub const WESTWOOD_ONE: &str = "https://www.westwoodonesports.com/";
/// The league's paid service, which has every game's radio call.
pub const NFL_PLUS: &str = "https://www.nfl.com/plus/learn-more";
/// What NFL+ costs a month, in US cents, before tax, on [`CHECKED`].
/// `bear_down freshness` flags it with the other prices once it is old.
pub const NFL_PLUS_CENTS: u32 = 699;
/// Where that price was found.
pub const NFL_PLUS_SOURCE: &str =
    "https://support.nfl.com/hc/en-us/articles/35869739723028-How-much-does-NFL-cost";

/// Who can use a team's own stream.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stream {
    /// Everyone in the US on a computer; phones only in the home area.
    Computers,
    /// Only the home area, or nobody says otherwise.
    HomeArea,
}

/// One team's radio home.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Station {
    /// The nflverse abbreviation, as in [`crate::names::ALL`].
    pub team: &'static str,
    /// The flagship and its place on the dial.
    pub name: &'static str,
    /// The page that plays it or says how to hear it, also the source.
    pub url: &'static str,
    /// Who can use the stream.
    pub stream: Stream,
}

const fn open(team: &'static str, name: &'static str, url: &'static str) -> Station {
    Station {
        team,
        name,
        url,
        stream: Stream::Computers,
    }
}

const fn local(team: &'static str, name: &'static str, url: &'static str) -> Station {
    Station {
        team,
        name,
        url,
        stream: Stream::HomeArea,
    }
}

/// Every team's station, in the order of [`crate::names::ALL`].
pub const TEAMS: [Station; 32] = [
    local(
        "ARI",
        "Arizona Sports 98.7 FM",
        "https://www.azcardinals.com/gameday/how-to-listen",
    ),
    local(
        "ATL",
        "92.9 The Game",
        "https://www.atlantafalcons.com/news/how-to-listen-to-falcons-games-on-the-radio",
    ),
    local(
        "BAL",
        "98 Rock 97.9 FM",
        "https://www.baltimoreravens.com/audio/live-game-broadcast",
    ),
    local(
        "BUF",
        "97 Rock 96.9 FM",
        "https://www.buffalobills.com/watch-live-games/how-to-watch",
    ),
    open(
        "CAR",
        "99.7 The Fox",
        "https://www.panthers.com/audio/panthers-radio-24-hours",
    ),
    local(
        "CHI",
        "ESPN Chicago 1000 AM",
        "https://www.chicagobears.com/watch-live-games/ways-to-watch",
    ),
    open(
        "CIN",
        "700 WLW",
        "https://www.bengals.com/audio/live-game-day-audio",
    ),
    local(
        "CLE",
        "92.3 The Fan",
        "https://www.clevelandbrowns.com/watch-live-games/ways-to-watch",
    ),
    local(
        "DAL",
        "105.3 The Fan",
        "https://www.audacy.com/1053thefan/how-to-listen-to-dallas-cowboys-games",
    ),
    local(
        "DEN",
        "KOA 850 AM",
        "https://www.denverbroncos.com/podcasts/koa-broadcast",
    ),
    local(
        "DET",
        "97.1 The Ticket",
        "https://www.detroitlions.com/watch-live-games/ways-to-watch",
    ),
    open(
        "GB",
        "95.7 BIG FM",
        "https://www.packers.com/audio/live-game-day-audio",
    ),
    local(
        "HOU",
        "SportsRadio 610 AM",
        "https://www.houstontexans.com/podcasts/live-texans-radio-sportsradio-610",
    ),
    open(
        "IND",
        "93.5 and 107.5 The Fan",
        "https://www.colts.com/watch-live-games/ways-to-watch",
    ),
    local(
        "JAX",
        "1010 XL",
        "https://www.jaguars.com/broadcast/live-game-radio",
    ),
    local("KC", "96.5 The Fan", "https://www.chiefs.com/listen/"),
    open(
        "LV",
        "Raider Nation Radio 920 AM",
        "https://www.raiders.com/multimedia/game-radio-broadcast-information",
    ),
    open(
        "LAC",
        "KFI AM 640",
        "https://www.chargers.com/live-audio/live-game-audio",
    ),
    local(
        "LA",
        "ESPN LA 710 AM",
        "https://www.therams.com/game-day/media-partners",
    ),
    local(
        "MIA",
        "BIG 105.9 FM",
        "https://www.miamidolphins.com/news/how-to-watch",
    ),
    local(
        "MIN",
        "KFAN 100.3 FM",
        "https://www.vikings.com/audio/live-radio",
    ),
    open(
        "NE",
        "98.5 The Sports Hub",
        "https://www.patriots.com/video/live-98-5-fm-in-game-radio-broadcast",
    ),
    open(
        "NO",
        "WWL 870 AM",
        "https://www.audacy.com/wwl/how-to-listen-to-new-orleans-saints-games",
    ),
    local(
        "NYG",
        "WFAN 660 AM and 101.9 FM",
        "https://www.giants.com/podcasts/radio",
    ),
    local("NYJ", "Q104.3", "https://www.newyorkjets.com/tune-in/"),
    open(
        "PHI",
        "SportsRadio 94WIP",
        "https://www.philadelphiaeagles.com/liveradio/",
    ),
    local(
        "PIT",
        "102.5 WDVE",
        "https://www.steelers.com/audio/steelers-audio-network/gameday",
    ),
    local(
        "SF",
        "KNBR 680 AM and 104.5 FM",
        "https://www.49ers.com/watch-live-games/ways-to-watch",
    ),
    local(
        "SEA",
        "Seattle Sports 710 AM",
        "https://www.seahawks.com/watch-live-games/ways-to-watch",
    ),
    // This page still says "in-market fans only", but the club's own guide to
    // each 2026 game says "available to all markets on desktop".
    open(
        "TB",
        "98Rock 97.9 FM",
        "https://www.buccaneers.com/fans/ways-to-tune-in",
    ),
    open(
        "TEN",
        "104.5 The Zone",
        "https://www.tennesseetitans.com/broadcast/titans-radio/live-game-day-audio",
    ),
    local(
        "WAS",
        "BIG 100.3 FM",
        "https://www.commanders.com/watch-live-games/ways-to-watch",
    ),
];

/// The station of `team`, or `None` for a team the table doesn't know.
#[must_use]
pub fn station(team: &str) -> Option<&'static Station> {
    TEAMS.iter().find(|station| station.team == team)
}

/// How a fan can hear one game for free, best first.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Way {
    /// The fan's own team's station, on any radio near home.
    Radio(&'static Station),
    /// Westwood One, on a phone or a computer anywhere in the US.
    National,
    /// A team's stream open to everyone on a computer.
    Computer(&'static Station),
    /// Free only in this team's home area.
    HomeArea(&'static Station),
    /// The league hasn't set the game's time, so not known yet.
    NotSet,
}

impl Way {
    /// Whether the fan can hear it free wherever they are now.
    #[must_use]
    pub fn is_free(self) -> bool {
        matches!(self, Way::Radio(_) | Way::National | Way::Computer(_))
    }

    /// The page to listen on, or `None` when nothing is known yet.
    #[must_use]
    pub fn url(self) -> Option<&'static str> {
        match self {
            Way::Radio(station) | Way::Computer(station) | Way::HomeArea(station) => {
                Some(station.url)
            }
            Way::National => Some(WESTWOOD_ONE),
            Way::NotSet => None,
        }
    }
}

/// The best free way for a fan of `fan` to hear `away` at `home`.
/// `in_market` is whether they live in their team's home market. `None` for
/// a day that isn't a date or a team the table doesn't know.
#[must_use]
pub fn best(
    gameday: &str,
    gametime: Option<&str>,
    away: &str,
    home: &str,
    fan: &str,
    in_market: bool,
) -> Option<Way> {
    let (away_station, home_station) = (station(away)?, station(home)?);
    let own = [away_station, home_station]
        .into_iter()
        .find(|station| station.team == fan);
    if let (Some(own), true) = (own, in_market) {
        return Some(Way::Radio(own));
    }
    let day: Date = gameday.parse().ok()?;
    let Some(kickoff) = gametime.and_then(|time| time.parse::<Kickoff>().ok()) else {
        return Some(Way::NotSet);
    };
    if weekday(day) != Weekday::Sunday || !(12..18).contains(&kickoff.hour) {
        return Some(Way::National);
    }
    let open = own
        .into_iter()
        .chain([home_station, away_station])
        .find(|station| station.stream == Stream::Computers);
    Some(open.map_or(Way::HomeArea(own.unwrap_or(home_station)), Way::Computer))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn way(day: &str, time: Option<&str>, away: &str, home: &str, inside: bool) -> Option<Way> {
        best(day, time, away, home, "CHI", inside)
    }

    fn team(abbr: &str) -> &'static Station {
        station(abbr).unwrap_or_else(|| panic!("no station for {abbr}"))
    }

    #[test]
    fn every_team_has_a_station_and_a_secure_page() {
        assert_eq!(TEAMS.map(|station| station.team), crate::names::ALL);
        for station in TEAMS {
            assert!(!station.name.is_empty(), "{}", station.team);
            assert!(station.url.starts_with("https://"), "{}", station.url);
        }
    }

    #[test]
    fn listening_near_home_is_the_teams_own_station_for_every_game() {
        let own = Some(Way::Radio(team("CHI")));
        assert_eq!(way("2027-01-03", Some("13:00"), "DET", "CHI", true), own);
        assert_eq!(way("2026-12-28", Some("20:15"), "CHI", "SF", true), own);
        // Even before the league sets the time.
        assert_eq!(way("2027-01-10", None, "CHI", "MIN", true), own);
    }

    #[test]
    fn listening_to_a_national_game_is_free_anywhere() {
        for (day, time) in [
            ("2026-12-27", "20:20"), // Sunday night
            ("2026-12-28", "20:15"), // Monday night
            ("2026-12-26", "16:30"), // Saturday
            ("2026-10-11", "09:30"), // Sunday morning, abroad
        ] {
            let found = way(day, Some(time), "CHI", "SF", false);
            assert_eq!(found, Some(Way::National), "{day} {time}");
        }
    }

    #[test]
    fn listening_on_a_sunday_afternoon_takes_a_stream_open_to_all() {
        let sunday = "2027-01-03";
        let one = Some("13:00");
        assert_eq!(
            way(sunday, one, "CHI", "GB", false),
            Some(Way::Computer(team("GB")))
        );
        // The fan's own team comes before the home team.
        assert_eq!(
            best(sunday, one, "PHI", "GB", "PHI", false),
            Some(Way::Computer(team("PHI")))
        );
        // With neither open, free only near home; another team's game goes
        // by the home team.
        assert_eq!(
            way(sunday, one, "DET", "CHI", false),
            Some(Way::HomeArea(team("CHI")))
        );
        assert_eq!(
            way(sunday, one, "DEN", "KC", true),
            Some(Way::HomeArea(team("KC")))
        );
        assert_eq!(way(sunday, None, "DEN", "KC", true), Some(Way::NotSet));
        assert_eq!(way("soon", one, "DEN", "KC", true), None);
        assert_eq!(way(sunday, one, "XXX", "KC", true), None);
    }
}
