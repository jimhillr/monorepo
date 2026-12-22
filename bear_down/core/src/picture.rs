//! The playoff picture if the scores hold (phase 4 of
//! `docs/plans/2026-12-real-time.md`):
//! this season's finals from the build's `results.json`, plus every game on
//! now counted as won by the team leading it (a tie as a tie), through the
//! same standings and tiebreakers as the simulator ([`Standings::seeds`]).
//! No I/O; the page runs it in the browser while games are on.

use serde::{Deserialize, Serialize};

use crate::games::{Outcome, Season};
use crate::standings::{Conference, Record, Standings, Team, wild_cards};

/// The value of [`Results::format`]; a page never reads another.
pub const FORMAT: &str = "bear-down-results/1";

/// `results.json`: one season's regular-season finals, written by
/// `bear_down standings --results` at build time.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub struct Results {
    /// Always [`FORMAT`].
    pub format: String,
    /// When the build read the results, RFC 3339 UTC.
    pub generated_at: String,
    /// The season.
    pub season: u16,
    /// Every regular-season game with a final score, in schedule order.
    pub games: Vec<Final>,
}

/// One final in [`Results`].
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub struct Final {
    /// The nflverse game id, the one the live scores use.
    pub id: String,
    /// The away team's nflverse abbreviation.
    pub away: String,
    /// The home team's nflverse abbreviation.
    pub home: String,
    /// Who won.
    pub winner: Winner,
}

/// Who won a game.
#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Winner {
    /// The home team.
    Home,
    /// The away team.
    Away,
    /// Nobody: a tie.
    Tie,
}

impl Winner {
    /// The winner of a game with this score.
    pub fn from_score(away: u16, home: u16) -> Winner {
        match home.cmp(&away) {
            std::cmp::Ordering::Greater => Winner::Home,
            std::cmp::Ordering::Less => Winner::Away,
            std::cmp::Ordering::Equal => Winner::Tie,
        }
    }

    fn outcome(self) -> Outcome {
        match self {
            Winner::Home => Outcome::HomeWin,
            Winner::Away => Outcome::AwayWin,
            Winner::Tie => Outcome::Tie,
        }
    }
}

impl Results {
    /// `season`'s regular-season finals, generated at `generated_at`.
    pub fn from_season(season: &Season<'_>, generated_at: &str) -> Results {
        let games = season
            .regular_season()
            .filter_map(|g| {
                let score = g.score?;
                Some(Final {
                    id: g.id.clone(),
                    away: g.away_team.clone(),
                    home: g.home_team.clone(),
                    winner: Winner::from_score(score.away, score.home),
                })
            })
            .collect();
        Results {
            format: FORMAT.to_string(),
            generated_at: generated_at.to_string(),
            season: season.year,
            games,
        }
    }

    /// Reads `results.json`; another format is an error, so the page never
    /// guesses at a shape it doesn't know.
    pub fn parse(text: &str) -> Result<Results, String> {
        let results: Results =
            serde_json::from_str(text).map_err(|e| format!("results unreadable: {e}"))?;
        if results.format == FORMAT {
            Ok(results)
        } else {
            Err(format!("results in an unknown format: {}", results.format))
        }
    }
}

/// A game's score as the live scores show it now: being played or just
/// final.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Now<'a> {
    /// The nflverse game id.
    pub id: &'a str,
    /// The away team's nflverse abbreviation.
    pub away: &'a str,
    /// The home team's nflverse abbreviation.
    pub home: &'a str,
    /// The away team's points.
    pub away_score: u16,
    /// The home team's points.
    pub home_score: u16,
}

/// The playoff picture if the scores hold, for one team's conference.
#[derive(Clone, Debug, PartialEq)]
pub struct Picture {
    /// The team's conference.
    pub conference: Conference,
    /// The seeds, 1 first, each with its record if the scores hold.
    pub seeds: Vec<(Team, Record)>,
    /// The team's seed, from 1, or `None` if it would miss the playoffs.
    pub seed: Option<usize>,
    /// The team's record if the scores hold.
    pub record: Record,
    /// How many live games were counted (games on now, and finals the build
    /// hadn't seen yet).
    pub counted: usize,
}

/// `team`'s conference seeding with `results`' finals and `now`'s scores
/// counted as finals. A game in both counts once, as `results` has it (the
/// build's finals are checked; live finals are not yet). Games with a team
/// we don't know are skipped. `None` for an unknown `team`.
pub fn picture<'a>(
    results: &Results,
    now: impl IntoIterator<Item = Now<'a>>,
    team: &str,
) -> Option<Picture> {
    let team = Team::from_abbr(team)?;
    let mut standings = Standings::new();
    let mut add = |away: &str, home: &str, winner: Winner| -> bool {
        match (Team::from_abbr(home), Team::from_abbr(away)) {
            (Some(home), Some(away)) => {
                standings.add_result(home, away, winner.outcome());
                true
            }
            _ => false,
        }
    };
    for game in &results.games {
        add(&game.away, &game.home, game.winner);
    }
    let mut counted = 0;
    for game in now {
        if results.games.iter().any(|f| f.id == game.id) {
            continue;
        }
        if add(
            game.away,
            game.home,
            Winner::from_score(game.away_score, game.home_score),
        ) {
            counted += 1;
        }
    }
    let conference = team.conference();
    // A tie left after every step the page knows goes to the team listed
    // first, so the picture doesn't flicker between polls.
    let order = standings.seeds(conference, wild_cards(results.season), &mut |_| 0);
    let seed = order.iter().position(|&t| t == team).map(|i| i + 1);
    Some(Picture {
        conference,
        seeds: order
            .into_iter()
            .map(|t| (t, standings.record(t)))
            .collect(),
        seed,
        record: standings.record(team),
        counted,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fin(id: &str, away: &str, home: &str, winner: Winner) -> Final {
        Final {
            id: id.to_string(),
            away: away.to_string(),
            home: home.to_string(),
            winner,
        }
    }

    fn results(games: Vec<Final>) -> Results {
        Results {
            format: FORMAT.to_string(),
            generated_at: "2026-12-21T12:00:00Z".to_string(),
            season: 2026,
            games,
        }
    }

    fn now<'a>(id: &'a str, away: &'a str, home: &'a str, a: u16, h: u16) -> Now<'a> {
        Now {
            id,
            away,
            home,
            away_score: a,
            home_score: h,
        }
    }

    #[test]
    fn the_leader_of_a_game_on_counts_as_its_winner() {
        // Only the Bears and Lions have played: the Lions won.
        let r = results(vec![fin("2026_01_CHI_DET", "CHI", "DET", Winner::Home)]);
        let before = picture(&r, [], "CHI").unwrap();
        assert_eq!(before.seeds[0].0, Team::from_abbr("DET").unwrap());
        assert_eq!(
            before.record,
            Record {
                wins: 0,
                losses: 1,
                ties: 0
            }
        );
        // The Bears lead the Lions by three in the rematch: if it holds,
        // the two split and both are 1-1.
        let after = picture(&r, [now("2026_09_DET_CHI", "DET", "CHI", 14, 17)], "CHI").unwrap();
        assert_eq!(
            after.record,
            Record {
                wins: 1,
                losses: 1,
                ties: 0
            }
        );
        assert_eq!(after.counted, 1);
        assert_eq!(after.seeds.len(), 7);
        assert!(after.seed.is_some());
    }

    #[test]
    fn a_team_ahead_now_is_the_one_seed() {
        let r = results(vec![
            fin("2026_01_GB_CHI", "GB", "CHI", Winner::Home),
            fin("2026_02_CHI_MIN", "CHI", "MIN", Winner::Away),
        ]);
        let p = picture(&r, [now("2026_03_CHI_DET", "CHI", "DET", 21, 3)], "CHI").unwrap();
        assert_eq!(p.seed, Some(1));
        assert_eq!(
            p.record,
            Record {
                wins: 3,
                losses: 0,
                ties: 0
            }
        );
        assert_eq!(p.conference, Conference::Nfc);
    }

    #[test]
    fn a_tied_game_counts_as_a_tie() {
        let p = picture(
            &results(vec![]),
            [now("2026_03_CHI_DET", "CHI", "DET", 7, 7)],
            "CHI",
        )
        .unwrap();
        assert_eq!(
            p.record,
            Record {
                wins: 0,
                losses: 0,
                ties: 1
            }
        );
    }

    #[test]
    fn a_final_the_build_has_counts_once_as_the_build_has_it() {
        let r = results(vec![fin("2026_03_CHI_DET", "CHI", "DET", Winner::Away)]);
        // The live feed's final disagrees (a correction not yet checked):
        // the build's checked final wins, and nothing is double counted.
        let p = picture(&r, [now("2026_03_CHI_DET", "CHI", "DET", 0, 3)], "CHI").unwrap();
        assert_eq!(
            p.record,
            Record {
                wins: 1,
                losses: 0,
                ties: 0
            }
        );
        assert_eq!(p.counted, 0);
    }

    #[test]
    fn a_team_outside_the_seeds_misses_the_playoffs() {
        // Seven NFC teams win, the Bears lose.
        let wins = [
            ("2026_01_CHI_DET", "CHI", "DET"),
            ("2026_01_ARI_SF", "ARI", "SF"),
            ("2026_01_ATL_NO", "ATL", "NO"),
            ("2026_01_CAR_TB", "CAR", "TB"),
            ("2026_01_DAL_PHI", "DAL", "PHI"),
            ("2026_01_NYG_WAS", "NYG", "WAS"),
            ("2026_01_LA_SEA", "LA", "SEA"),
            ("2026_01_MIN_GB", "MIN", "GB"),
        ];
        let r = results(
            wins.iter()
                .map(|(id, a, h)| fin(id, a, h, Winner::Home))
                .collect(),
        );
        let p = picture(&r, [], "CHI").unwrap();
        assert_eq!(p.seed, None);
        assert!(p.seeds.iter().all(|(_, rec)| rec.wins == 1));
    }

    #[test]
    fn unknown_teams_are_skipped_and_an_unknown_team_has_no_picture() {
        let r = results(vec![fin("x", "XXX", "CHI", Winner::Home)]);
        assert_eq!(picture(&r, [], "CHI").unwrap().record, Record::default());
        assert!(picture(&r, [], "XXX").is_none());
    }

    #[test]
    fn results_round_trip_and_refuse_another_format() {
        let r = results(vec![fin("2026_01_CHI_DET", "CHI", "DET", Winner::Tie)]);
        let text = serde_json::to_string(&r).unwrap();
        assert!(text.contains("\"winner\":\"tie\""));
        assert_eq!(Results::parse(&text).unwrap(), r);
        let other = text.replace(FORMAT, "bear-down-results/2");
        assert!(
            Results::parse(&other)
                .unwrap_err()
                .contains("unknown format")
        );
    }

    /// Every 2002 to 2025 game; see `core/fixtures/README.md`.
    const SEASONS: &str = include_str!("../fixtures/seasons.csv");

    /// `year`'s regular season with weeks from `week` on unplayed.
    fn season_through(year: u16, week: u8) -> crate::Schedule {
        let full = crate::Schedule::parse(SEASONS).unwrap();
        let games = full
            .games()
            .iter()
            .filter(|g| g.season == year)
            .cloned()
            .map(|mut g| {
                if g.week >= week {
                    g.score = None;
                }
                g
            })
            .collect();
        crate::Schedule::from_games(games)
    }

    #[test]
    fn a_whole_season_gives_the_real_seeds() {
        let schedule = season_through(2024, 19);
        let r = Results::from_season(&schedule.season(2024).unwrap(), "2025-01-06T00:00:00Z");
        assert_eq!(r.games.len(), 272);
        // 2024: the Lions were the NFC's 1 seed, the Packers the 7.
        let lions = picture(&r, [], "DET").unwrap();
        assert_eq!(lions.seed, Some(1));
        assert_eq!(
            lions.record,
            Record {
                wins: 15,
                losses: 2,
                ties: 0
            }
        );
        assert_eq!(lions.seeds[6].0, Team::from_abbr("GB").unwrap());
        assert_eq!(picture(&r, [], "CHI").unwrap().seed, None);
        assert_eq!(picture(&r, [], "KC").unwrap().seed, Some(1));
    }

    #[test]
    fn live_scores_that_hold_match_the_finals() {
        // 2024 week 10 counted from its final scores as if they were live
        // gives the same picture as the build after week 10.
        let before = season_through(2024, 10);
        let after = season_through(2024, 11);
        let r = Results::from_season(&before.season(2024).unwrap(), "x");
        let done = Results::from_season(&after.season(2024).unwrap(), "x");
        let week10: Vec<_> = after
            .games()
            .iter()
            .filter(|g| g.week == 10)
            .map(|g| {
                let s = g.score.unwrap();
                now(&g.id, &g.away_team, &g.home_team, s.away, s.home)
            })
            .collect();
        for team in ["CHI", "DET", "KC", "BUF"] {
            let live = picture(&r, week10.iter().copied(), team).unwrap();
            let built = picture(&done, [], team).unwrap();
            assert_eq!(live.seeds, built.seeds, "{team}");
            assert_eq!(live.counted, week10.len());
        }
    }

    #[test]
    fn winner_from_score() {
        assert_eq!(Winner::from_score(3, 7), Winner::Home);
        assert_eq!(Winner::from_score(10, 7), Winner::Away);
        assert_eq!(Winner::from_score(7, 7), Winner::Tie);
    }
}
