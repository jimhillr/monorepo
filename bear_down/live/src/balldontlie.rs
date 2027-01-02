//! The BALLDONTLIE seat: its NFL Games endpoint, on the free plan
//! (5 requests a minute). Jim signed it off on 2026-12-12 after its own
//! [terms](https://www.balldontlie.io/terms) were read: any lawful use,
//! display included, with no approval or credit, but never offered on as a
//! substitute sports-data API ([decision 0015](../../docs/decisions/0015-live-data-apart-from-the-simulation.md)).
//!
//! One call asks for every game from yesterday to six days ahead, so the
//! week's kickoffs come with the scores and the Durable Object knows when
//! to wake. The free plan's Games endpoint has the score by quarter and a
//! status, but no field for the game clock or possession: the clock is only in
//! the status text ("6:21 - 3rd"), read by [`StatusText`].

use serde::Deserialize;

use crate::format::{FinalCheck, Game, GameState};
use crate::reply_check::Reading;
use crate::source::{Source, SourceError};
use crate::time;

/// The API's base, from its docs.
pub const GAMES_URL: &str = "https://api.balldontlie.io/nfl/v1/games";
/// 4 requests a minute: under the free plan's 5, with room for a retry.
pub const POLL_SECONDS: u64 = 15;
/// Days asked for: yesterday (late games cross midnight UTC) to six ahead.
const DAYS: std::ops::RangeInclusive<i64> = -1..=6;

/// The seat, holding its key (a Worker secret, never logged).
pub struct BallDontLie {
    pub key: String,
}

#[derive(Deserialize)]
struct Reply {
    data: Vec<BdlGame>,
}

#[derive(Deserialize)]
struct Team {
    abbreviation: String,
}

#[derive(Deserialize)]
#[allow(clippy::struct_field_names)]
struct BdlGame {
    visitor_team: Team,
    home_team: Team,
    week: u8,
    date: String,
    season: u16,
    #[serde(default)]
    postseason: bool,
    #[serde(default)]
    status: String,
    #[serde(default)]
    status_state: String,
    #[serde(default)]
    updated_at: Option<String>,
    home_team_score: Option<u16>,
    visitor_team_score: Option<u16>,
    home_team_q1: Option<u16>,
    home_team_q2: Option<u16>,
    home_team_q3: Option<u16>,
    home_team_q4: Option<u16>,
    home_team_ot: Option<u16>,
    visitor_team_q1: Option<u16>,
    visitor_team_q2: Option<u16>,
    visitor_team_q3: Option<u16>,
    visitor_team_q4: Option<u16>,
    visitor_team_ot: Option<u16>,
}

/// Every `status_state` [`BdlGame::state`] was written for, for
/// [`Source::readings`].
const STATES: [&str; 8] = [
    "scheduled",
    "in_progress",
    "final",
    "delayed",
    "postponed",
    "cancelled",
    "suspended",
    "abandoned",
];

/// nflverse's abbreviation for a team, so ids join the guide's. Variants
/// other feeds use map to nflverse's; anything else passes through.
#[must_use]
pub fn nflverse_team(abbreviation: &str) -> String {
    match abbreviation.to_ascii_uppercase().as_str() {
        "LAR" | "STL" => "LA".into(),
        "WSH" => "WAS".into(),
        "JAC" => "JAX".into(),
        "LVR" | "OAK" => "LV".into(),
        "SD" => "LAC".into(),
        "GNB" => "GB".into(),
        "KAN" => "KC".into(),
        "NOR" => "NO".into(),
        "NWE" => "NE".into(),
        "SFO" => "SF".into(),
        "TAM" => "TB".into(),
        other => other.into(),
    }
}

/// nflverse's week: postseason weeks continue after the 18-week regular
/// season (wild card is week 19), where a feed may count them from 1.
fn nflverse_week(week: u8, postseason: bool) -> u8 {
    if postseason && week <= 4 {
        week + 18
    } else {
        week
    }
}

/// What the status text says of a game being played. A text of any other
/// shape, such as overtime's (no real game has shown one yet), says nothing,
/// so the page shows the period with the latest score and no clock.
#[derive(Debug, Default, PartialEq, Eq)]
struct StatusText {
    /// `6:21` in "6:21 - 3rd", empty when the text has none.
    clock: String,
    /// 3 in "6:21 - 3rd" and "End of 3rd".
    period: Option<u8>,
}

impl StatusText {
    fn read(text: &str) -> Self {
        if let Some(quarter) = text.strip_prefix("End of ") {
            return Self {
                clock: String::new(),
                period: quarter_named(quarter),
            };
        }
        let split = text.split_once(" - ");
        let read = split.and_then(|(clock, quarter)| {
            let period = quarter_named(quarter)?;
            is_clock(clock).then(|| Self {
                clock: clock.to_owned(),
                period: Some(period),
            })
        });
        read.unwrap_or_default()
    }
}

fn quarter_named(text: &str) -> Option<u8> {
    match text {
        "1st" => Some(1),
        "2nd" => Some(2),
        "3rd" => Some(3),
        "4th" => Some(4),
        _ => None,
    }
}

/// Whether `text` is time left in a quarter: `15:00` down to `0:00`.
fn is_clock(text: &str) -> bool {
    let digits = |part: &str| part.bytes().all(|b| b.is_ascii_digit());
    text.split_once(':').is_some_and(|(minutes, seconds)| {
        let whole = (1..=2).contains(&minutes.len()) && seconds.len() == 2;
        let (m, s) = (minutes.parse::<u16>(), seconds.parse::<u16>());
        whole
            && digits(minutes)
            && digits(seconds)
            && matches!((m, s), (Ok(m), Ok(s)) if s < 60 && m * 60 + s <= 900)
    })
}

impl BdlGame {
    fn state(&self) -> GameState {
        let started = self.period() > 0;
        match self.status_state.as_str() {
            "final" => GameState::Final,
            "in_progress" if self.status.to_ascii_lowercase().contains("half") => {
                GameState::Halftime
            }
            "in_progress" => GameState::InProgress,
            // A delay before kickoff is still scheduled; one mid-game is on.
            "delayed" if started => GameState::InProgress,
            "scheduled" | "delayed" => GameState::Scheduled,
            // Postponed, cancelled, suspended, abandoned and unknown: no
            // score we can stand behind.
            _ => GameState::Off,
        }
    }

    /// The period: the one the status text names while the game is being
    /// played, else the latest with a score.
    fn period(&self) -> u8 {
        let named = StatusText::read(&self.status).period;
        match named.filter(|_| self.status_state == "in_progress") {
            Some(period) => period,
            None => self.scored_period(),
        }
    }

    /// The latest period with a score: 1 to 4, 5 for overtime, 0 before.
    fn scored_period(&self) -> u8 {
        let periods = [
            (self.home_team_q1, self.visitor_team_q1),
            (self.home_team_q2, self.visitor_team_q2),
            (self.home_team_q3, self.visitor_team_q3),
            (self.home_team_q4, self.visitor_team_q4),
            (self.home_team_ot, self.visitor_team_ot),
        ];
        let mut latest = 0;
        for (n, (home, away)) in (1u8..).zip(periods) {
            if home.is_some() || away.is_some() {
                latest = n;
            }
        }
        latest
    }

    /// Whether each team's quarters sum to its score.
    fn adds_up(&self) -> bool {
        let sum = |quarters: [Option<u16>; 5]| -> u32 {
            quarters.into_iter().flatten().map(u32::from).sum()
        };
        let home = [
            self.home_team_q1,
            self.home_team_q2,
            self.home_team_q3,
            self.home_team_q4,
            self.home_team_ot,
        ];
        let away = [
            self.visitor_team_q1,
            self.visitor_team_q2,
            self.visitor_team_q3,
            self.visitor_team_q4,
            self.visitor_team_ot,
        ];
        sum(home) == u32::from(self.home_team_score.unwrap_or(0))
            && sum(away) == u32::from(self.visitor_team_score.unwrap_or(0))
    }

    fn game(&self) -> Result<Game, SourceError> {
        let kickoff = time::parse(&self.date)
            .ok_or_else(|| SourceError(format!("balldontlie: bad date {:?}", self.date)))?;
        let away = nflverse_team(&self.visitor_team.abbreviation);
        let home = nflverse_team(&self.home_team.abbreviation);
        let changed = self
            .updated_at
            .as_deref()
            .and_then(time::parse)
            .unwrap_or(kickoff);
        let state = self.state();
        let scored = !matches!(state, GameState::Scheduled | GameState::Off);
        Ok(Game {
            id: format!(
                "{}_{:02}_{away}_{home}",
                self.season,
                nflverse_week(self.week, self.postseason)
            ),
            state,
            kickoff: time::format(kickoff),
            away,
            home,
            away_score: if scored {
                self.visitor_team_score.unwrap_or(0)
            } else {
                0
            },
            home_score: if scored {
                self.home_team_score.unwrap_or(0)
            } else {
                0
            },
            period: self.period(),
            clock: if state == GameState::InProgress {
                StatusText::read(&self.status).clock
            } else {
                String::new()
            },
            possession: String::new(),
            changed_at: time::format(changed),
            final_check: FinalCheck::Unchecked,
        })
    }
}

fn games(body: &str) -> Result<Vec<BdlGame>, SourceError> {
    serde_json::from_str::<Reply>(body)
        .map(|reply| reply.data)
        .map_err(|e| SourceError(format!("balldontlie: {e}")))
}

/// The days to ask for at `now`, as `YYYY-MM-DD`.
fn dates(now: u64) -> Vec<String> {
    DAYS.filter_map(|offset| now.checked_add_signed(offset * 86_400))
        .map(|t| time::format(t)[..10].to_owned())
        .collect()
}

impl Source for BallDontLie {
    fn seat(&self) -> &'static str {
        "BALLDONTLIE"
    }

    fn url(&self, now: u64) -> Option<String> {
        let mut url = format!("{GAMES_URL}?per_page=100");
        for day in dates(now) {
            url.push_str("&dates%5B%5D=");
            url.push_str(&day);
        }
        Some(url)
    }

    fn headers(&self) -> Vec<(&'static str, String)> {
        vec![("Authorization", self.key.clone())]
    }

    fn poll_seconds(&self) -> u64 {
        POLL_SECONDS
    }

    fn parse(&self, body: &str) -> Result<Vec<Game>, SourceError> {
        games(body)?.iter().map(BdlGame::game).collect()
    }

    fn readings(&self, body: &str) -> Result<Vec<Reading>, SourceError> {
        games(body)?
            .iter()
            .map(|g| {
                Ok(Reading {
                    game: g.game()?,
                    word: g.status_state.clone(),
                    known: STATES.contains(&g.status_state.as_str()),
                    text: g.status.clone(),
                    adds_up: g.adds_up(),
                    scored_period: g.scored_period(),
                })
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::reply_check::ReplyCheck;

    fn seat() -> BallDontLie {
        BallDontLie { key: "k".into() }
    }

    fn games() -> Vec<Game> {
        seat()
            .parse(include_str!("../fixtures/balldontlie-games.json"))
            .unwrap_or_else(|e| panic!("{e}"))
    }

    fn find(id: &str) -> Game {
        games()
            .into_iter()
            .find(|g| g.id == id)
            .unwrap_or_else(|| panic!("no {id}"))
    }

    #[test]
    fn a_final_keeps_its_score_and_quarters() {
        let g = find("2026_15_JAX_HOU");
        assert_eq!(g.state, GameState::Final);
        assert_eq!((g.away_score, g.home_score), (24, 20));
        assert_eq!(g.period, 4);
        assert_eq!(g.kickoff, "2026-12-13T14:30:00Z");
        assert_eq!(g.changed_at, "2026-12-13T17:41:20Z");
    }

    /// Every shape the status text had in BALLDONTLIE's real replies on
    /// Friday 2026-12-25 (four games, one read only once final), as
    /// `/infoz` listed them at 05:10 UTC the next day.
    const RECORDED: [&str; 10] = [
        "Final",
        "#/# - #:# PM EST",
        "#:# - #st",
        "#:# - #nd",
        "End of #nd",
        "Halftime",
        "#:# - #rd",
        "#:# - #th",
        "End of #st",
        "End of #rd",
    ];

    #[test]
    fn the_fixture_has_every_recorded_status_and_each_is_understood() {
        let readings = seat()
            .readings(include_str!("../fixtures/balldontlie-games.json"))
            .unwrap_or_else(|e| panic!("{e}"));
        let mut check = ReplyCheck::default();
        check.read(&readings, 0);
        assert_eq!(check.tally.contradictions, 0);
        assert_eq!(check.tally.unknown, Vec::<String>::new());
        assert!(readings.iter().all(|r| r.adds_up));
        // The one text no real reply has shown yet is a postponed game's.
        let mut shapes = check.tally.shapes;
        shapes.retain(|s| s != "Postponed");
        shapes.sort();
        let mut recorded = RECORDED.map(str::to_owned);
        recorded.sort();
        assert_eq!(shapes, recorded);
    }

    #[test]
    fn a_scheduled_game_has_no_score() {
        let g = find("2026_15_LA_WAS");
        assert_eq!(g.state, GameState::Scheduled);
        assert_eq!((g.away_score, g.home_score, g.period), (0, 0, 0));
        assert_eq!(g.kickoff, "2026-12-13T21:25:00Z");
    }

    #[test]
    fn a_game_on_has_its_score_and_quarter() {
        for (id, away, home, period) in [
            ("2026_15_CLE_PIT", 0, 3, 1),
            ("2026_15_MIA_NYJ", 10, 7, 2),
            ("2026_15_DET_MIN", 17, 14, 3),
            ("2026_15_NYG_PHI", 13, 24, 4),
        ] {
            let g = find(id);
            assert_eq!(g.state, GameState::InProgress, "{id}");
            assert_eq!(
                (g.away_score, g.home_score, g.period),
                (away, home, period),
                "{id}"
            );
        }
    }

    #[test]
    fn a_game_between_quarters_is_still_on() {
        // "End of 2nd" comes before "Halftime", and is not halftime yet.
        for (id, period) in [
            ("2026_15_IND_TEN", 1),
            ("2026_15_CAR_NO", 2),
            ("2026_15_SEA_SF", 3),
        ] {
            let g = find(id);
            assert_eq!((g.state, g.period), (GameState::InProgress, period), "{id}");
        }
    }

    #[test]
    fn a_game_on_has_its_clock_and_a_stopped_one_none() {
        for (id, clock) in [
            ("2026_15_CLE_PIT", "9:48"),
            ("2026_15_MIA_NYJ", "2:04"),
            ("2026_15_DET_MIN", "6:21"),
            ("2026_15_NYG_PHI", "1:52"),
            // Between quarters, at the half, final and not started.
            ("2026_15_IND_TEN", ""),
            ("2026_15_CAR_NO", ""),
            ("2026_15_SEA_SF", ""),
            ("2026_15_TB_ATL", ""),
            ("2026_15_JAX_HOU", ""),
            ("2026_15_LA_WAS", ""),
        ] {
            assert_eq!(find(id).clock, clock, "{id}");
        }
    }

    #[test]
    fn only_a_text_of_a_known_shape_is_read() {
        let read = |text: &str| {
            let read = StatusText::read(text);
            (read.clock, read.period)
        };
        assert_eq!(read("15:00 - 1st"), ("15:00".into(), Some(1)));
        assert_eq!(read("0:00 - 4th"), ("0:00".into(), Some(4)));
        assert_eq!(read("End of 3rd"), (String::new(), Some(3)));
        for text in [
            "",
            "Halftime",
            "Final",
            "Final/OT",
            "6:21 - OT",
            "End of OT",
            "12/13 - 4:25 PM EST",
            "6:75 - 3rd",
            "15:01 - 3rd",
            "99:00 - 3rd",
            "+6:21 - 3rd",
            "6:2 - 3rd",
            "6:21 - 3rd quarter",
        ] {
            assert_eq!(read(text), (String::new(), None), "{text}");
        }
    }

    #[test]
    fn halftime_is_its_own_state() {
        let g = find("2026_15_TB_ATL");
        assert_eq!(g.state, GameState::Halftime);
        assert_eq!((g.away_score, g.home_score, g.period), (10, 3, 2));
    }

    #[test]
    fn abbreviations_and_ids_follow_nflverse() {
        // The feed's LAR and WSH are nflverse's LA and WAS.
        let g = find("2026_15_LA_WAS");
        assert_eq!((g.away.as_str(), g.home.as_str()), ("LA", "WAS"));
    }

    #[test]
    fn postponed_and_unknown_show_no_score() {
        let g = find("2026_15_BUF_NE");
        assert_eq!(g.state, GameState::Off);
        assert_eq!((g.away_score, g.home_score), (0, 0));
    }

    #[test]
    fn postseason_weeks_continue_after_week_18() {
        assert_eq!(nflverse_week(1, true), 19);
        assert_eq!(nflverse_week(4, true), 22);
        assert_eq!(nflverse_week(19, true), 19);
        assert_eq!(nflverse_week(15, false), 15);
    }

    #[test]
    fn asks_for_yesterday_to_six_days_ahead_in_one_call() {
        let now = time::parse("2026-12-13T19:42:10Z").unwrap_or_default();
        let url = seat().url(now).unwrap_or_default();
        assert!(url.starts_with("https://api.balldontlie.io/nfl/v1/games?per_page=100"));
        assert!(url.contains("dates%5B%5D=2026-12-12"));
        assert!(url.contains("dates%5B%5D=2026-12-19"));
        assert_eq!(url.matches("dates%5B%5D=").count(), 8);
    }

    #[test]
    fn polls_within_the_free_plan() {
        assert!(60 / seat().poll_seconds() < 5);
        assert_eq!(seat().headers(), vec![("Authorization", "k".to_string())]);
    }

    #[test]
    fn an_error_page_is_an_error() {
        assert!(seat().parse("{\"error\":\"Unauthorized\"}").is_err());
        assert!(seat().parse("<html>").is_err());
    }
}
