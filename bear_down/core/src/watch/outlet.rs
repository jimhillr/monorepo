//! Who shows a game: outlets, their reach, and the Sunday afternoon rule.

use std::fmt;
use std::str::FromStr;

use serde::Deserialize;

use crate::games::{Date, Game};
use crate::standings::{Conference, Team};

/// A channel or stream that shows NFL games.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Deserialize)]
#[serde(try_from = "String")]
pub enum Outlet {
    /// CBS, over the air.
    Cbs,
    /// FOX, over the air.
    Fox,
    /// NBC, over the air.
    Nbc,
    /// ABC, over the air.
    Abc,
    /// ESPN, on cable or ESPN's own streaming service.
    Espn,
    /// NFL Network.
    Nfln,
    /// Prime Video.
    Prime,
    /// Netflix.
    Netflix,
    /// `YouTube`, free to watch.
    Youtube,
    /// Peacock, for a game no NBC station shows outside the home markets.
    Peacock,
    /// A local over-the-air station showing a cable or streaming game in
    /// the two teams' home markets (the league's local-market rule).
    Local,
}

impl Outlet {
    /// Every outlet, in the order above.
    pub const ALL: [Outlet; 11] = [
        Outlet::Cbs,
        Outlet::Fox,
        Outlet::Nbc,
        Outlet::Abc,
        Outlet::Espn,
        Outlet::Nfln,
        Outlet::Prime,
        Outlet::Netflix,
        Outlet::Youtube,
        Outlet::Peacock,
        Outlet::Local,
    ];

    /// The name used in the data files, for example `CBS`.
    #[must_use]
    pub fn code(self) -> &'static str {
        match self {
            Outlet::Cbs => "CBS",
            Outlet::Fox => "FOX",
            Outlet::Nbc => "NBC",
            Outlet::Abc => "ABC",
            Outlet::Espn => "ESPN",
            Outlet::Nfln => "NFLN",
            Outlet::Prime => "PRIME",
            Outlet::Netflix => "NETFLIX",
            Outlet::Youtube => "YOUTUBE",
            Outlet::Peacock => "PEACOCK",
            Outlet::Local => "LOCAL",
        }
    }

    /// Whether an antenna picks it up.
    #[must_use]
    pub fn is_over_the_air(self) -> bool {
        matches!(
            self,
            Outlet::Cbs | Outlet::Fox | Outlet::Nbc | Outlet::Abc | Outlet::Local
        )
    }
}

impl FromStr for Outlet {
    type Err = String;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        Outlet::ALL
            .into_iter()
            .find(|outlet| outlet.code() == text)
            .ok_or_else(|| format!("unknown outlet {text:?}"))
    }
}

impl TryFrom<String> for Outlet {
    type Error = String;

    fn try_from(text: String) -> Result<Self, Self::Error> {
        text.parse()
    }
}

impl fmt::Display for Outlet {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.code())
    }
}

/// Where a broadcast can be seen.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Reach {
    /// Everywhere in the US.
    National,
    /// Only in the markets the network picks: always the two teams' home
    /// markets, elsewhere week by week (Sunday afternoon CBS and FOX).
    Regional,
    /// Only in the two teams' home markets.
    HomeMarkets,
}

/// One way a game is shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Broadcast {
    /// The channel or stream.
    pub outlet: Outlet,
    /// Where it can be seen.
    pub reach: Reach,
}

/// The day of the week, Monday first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Weekday {
    /// Monday.
    Monday,
    /// Tuesday.
    Tuesday,
    /// Wednesday.
    Wednesday,
    /// Thursday.
    Thursday,
    /// Friday.
    Friday,
    /// Saturday.
    Saturday,
    /// Sunday.
    Sunday,
}

/// The day of the week `date` falls on (Gregorian calendar).
#[must_use]
pub fn weekday(date: Date) -> Weekday {
    // 0000-03-01 was a Wednesday.
    const FROM_WEDNESDAY: [Weekday; 7] = [
        Weekday::Wednesday,
        Weekday::Thursday,
        Weekday::Friday,
        Weekday::Saturday,
        Weekday::Sunday,
        Weekday::Monday,
        Weekday::Tuesday,
    ];
    // Days since 0000-03-01, counting March as the first month so the leap
    // day falls at the end of the year.
    let month = i64::from(date.month);
    let year = i64::from(date.year) - i64::from(month <= 2);
    let shifted_month = (month + 9) % 12;
    let days = 365 * year + year / 4 - year / 100
        + year / 400
        + (153 * shifted_month + 2) / 5
        + i64::from(date.day)
        - 1;
    FROM_WEDNESDAY[usize::try_from(days.rem_euclid(7)).unwrap_or(0)]
}

/// Whether `game` is in a Sunday afternoon window (kickoff from noon to
/// 5:59 PM Eastern), the CBS and FOX regional games.
#[must_use]
pub fn is_sunday_afternoon(game: &Game) -> bool {
    weekday(game.gameday) == Weekday::Sunday
        && game
            .gametime
            .is_some_and(|kickoff| (12..18).contains(&kickoff.hour))
}

/// The network a Sunday afternoon game goes to by the league's rule: CBS
/// when the road team is in the AFC, FOX when it is in the NFC. `None` for
/// any other game, or a team the data doesn't know.
#[must_use]
pub fn sunday_afternoon_network(game: &Game) -> Option<Outlet> {
    if !is_sunday_afternoon(game) {
        return None;
    }
    Some(match Team::from_abbr(&game.away_team)?.conference() {
        Conference::Afc => Outlet::Cbs,
        Conference::Nfc => Outlet::Fox,
    })
}

/// The broadcasts for a game whose national outlets are `outlets`, adding
/// the local simulcast in the home markets when none of them is over the
/// air.
#[must_use]
pub fn with_local_simulcast(outlets: &[Outlet], reach: Reach) -> Vec<Broadcast> {
    let mut broadcasts: Vec<Broadcast> = outlets
        .iter()
        .map(|&outlet| Broadcast { outlet, reach })
        .collect();
    if !outlets.iter().any(|outlet| outlet.is_over_the_air()) {
        broadcasts.push(Broadcast {
            outlet: Outlet::Local,
            reach: Reach::HomeMarkets,
        });
    }
    broadcasts
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::games::Kickoff;

    fn date(year: u16, month: u8, day: u8) -> Date {
        Date { year, month, day }
    }

    fn game(away: &str, home: &str, gameday: Date, hour: u8) -> Game {
        Game {
            id: format!("test_{away}_{home}"),
            season: 2026,
            game_type: crate::games::GameType::Regular,
            week: 14,
            gameday,
            gametime: Some(Kickoff { hour, minute: 0 }),
            away_team: away.to_owned(),
            home_team: home.to_owned(),
            neutral_site: false,
            division_game: false,
            score: None,
            spread_line: None,
        }
    }

    #[test]
    fn weekdays_match_the_calendar() {
        assert_eq!(weekday(date(2026, 12, 5)), Weekday::Saturday);
        assert_eq!(weekday(date(2026, 12, 25)), Weekday::Friday);
        assert_eq!(weekday(date(2027, 1, 4)), Weekday::Monday);
        assert_eq!(weekday(date(2024, 2, 29)), Weekday::Thursday);
        assert_eq!(weekday(date(2000, 1, 1)), Weekday::Saturday);
        assert_eq!(weekday(date(2026, 9, 13)), Weekday::Sunday);
    }

    #[test]
    fn sunday_afternoon_goes_by_the_road_team() {
        let sunday = date(2026, 12, 13);
        assert_eq!(
            sunday_afternoon_network(&game("KC", "CHI", sunday, 13)),
            Some(Outlet::Cbs)
        );
        assert_eq!(
            sunday_afternoon_network(&game("CHI", "KC", sunday, 16)),
            Some(Outlet::Fox)
        );
    }

    #[test]
    fn other_windows_have_no_rule() {
        let sunday = date(2026, 12, 13);
        assert_eq!(
            sunday_afternoon_network(&game("KC", "CHI", sunday, 20)),
            None
        );
        assert_eq!(
            sunday_afternoon_network(&game("KC", "CHI", sunday, 9)),
            None
        );
        let monday = date(2026, 12, 14);
        assert_eq!(
            sunday_afternoon_network(&game("KC", "CHI", monday, 13)),
            None
        );
        let mut no_time = game("KC", "CHI", sunday, 13);
        no_time.gametime = None;
        assert_eq!(sunday_afternoon_network(&no_time), None);
    }

    #[test]
    fn streaming_games_get_a_local_simulcast() {
        let netflix = with_local_simulcast(&[Outlet::Netflix], Reach::National);
        assert!(netflix.contains(&Broadcast {
            outlet: Outlet::Local,
            reach: Reach::HomeMarkets
        }));
        let abc = with_local_simulcast(&[Outlet::Espn, Outlet::Abc], Reach::National);
        assert_eq!(abc.len(), 2);
    }

    #[test]
    fn outlet_codes_round_trip() {
        for outlet in Outlet::ALL {
            assert_eq!(outlet.code().parse::<Outlet>(), Ok(outlet));
        }
        assert!("HBO".parse::<Outlet>().is_err());
    }
}
