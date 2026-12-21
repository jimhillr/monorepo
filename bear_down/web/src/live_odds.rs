//! Live odds (the real-time plan's estimate loop,
//! `docs/plans/2026-12-real-time.md`): while games are on, move the team's
//! published odds along each live game's published swing, by that game's
//! in-game win chance (`bear_down_core::live_chance`, scored in
//! `docs/model-scorecard.md`). Always an estimate: it is shown beside the
//! published odds with its age, never changes a pick, and the next full
//! simulation replaces it. Pure logic, tested natively.

use bear_down_core::live_chance::{
    Ball, LiveParams, LiveState, OVERTIME_SECONDS, REGULATION_SECONDS, home_win_chance,
};

use crate::data::{Rooting, Swing};
use crate::live::{self, Feed, LiveGame};

/// Seconds in a quarter.
const QUARTER_SECONDS: u32 = 900;

/// The team's odds if the games on now go as the live scores say.
#[derive(Clone, Debug, PartialEq)]
pub struct Estimate {
    /// Win the Super Bowl.
    pub champion: f64,
    /// Make the playoffs.
    pub playoffs: f64,
    /// All four NFC North teams in the divisional round.
    pub nfc_north_divisional: f64,
    /// How many live games moved it.
    pub games: usize,
    /// "Estimate from 2 live games, updated 8 seconds ago."
    pub note: String,
}

/// The estimate for this guide at `now_ms`, or `None` when no game in the
/// guide is being played with a fresh score (the page then shows only the
/// published odds).
pub fn estimate(rooting: &Rooting, feed: &Feed, now_ms: f64) -> Option<Estimate> {
    let params = LiveParams::default();
    let base = &rooting.focus.odds;
    let mut champion = base.champion;
    let mut playoffs = base.playoffs;
    let mut nfc_north = rooting.nfc_north_divisional;
    let mut games = 0;
    for game in &rooting.games {
        // Only a game the page shows a fresh live score for (the plan's
        // trust rules): never a final, which the next simulation counts.
        if !feed.score(&game.id, now_ms).is_some_and(|s| s.on) {
            continue;
        }
        let Some(live) = feed.games.iter().find(|g| g.id == game.id) else {
            continue;
        };
        let pregame = game.home_win_probability;
        let spread = game
            .spread_line
            .unwrap_or_else(|| spread_for(pregame, params));
        let state = live_state(live, spread);
        let now = home_win_chance(&state, params);
        champion += shift(&game.champion, pregame, now);
        playoffs += shift(&game.playoffs, pregame, now);
        nfc_north += shift(&game.nfc_north, pregame, now);
        games += 1;
    }
    if games == 0 {
        return None;
    }
    let age = live::ago(feed.age_seconds(now_ms)?);
    let note = match games {
        1 => format!("Estimate from 1 live game, updated {age}."),
        n => format!("Estimate from {n} live games, updated {age}."),
    };
    Some(Estimate {
        champion: champion.clamp(0.0, 1.0),
        playoffs: playoffs.clamp(0.0, 1.0),
        nfc_north_divisional: nfc_north.clamp(0.0, 1.0),
        games,
        note,
    })
}

/// How far a goal's odds move when the home team's chance goes from
/// `pregame` (what the simulation used) to `now`: the published odds
/// average the two results by `pregame`, the estimate by `now`.
fn shift(swing: &Swing, pregame: f64, now: f64) -> f64 {
    (now - pregame) * (swing.if_home_wins - swing.if_away_wins)
}

/// The game, from the home team's side, for the model.
fn live_state(game: &LiveGame, home_spread: f64) -> LiveState {
    let clock = clock_seconds(&game.clock);
    let (seconds_left, overtime) = match (game.state.as_str(), game.period) {
        ("halftime", _) => (REGULATION_SECONDS / 2, false),
        (_, 0) => (REGULATION_SECONDS, false),
        (_, period @ 1..=4) => (
            u32::from(4 - period) * QUARTER_SECONDS + clock.unwrap_or(QUARTER_SECONDS),
            false,
        ),
        (_, 5..) => (clock.unwrap_or(OVERTIME_SECONDS), true),
    };
    let ball = if game.possession == game.home {
        Ball::Home
    } else if game.possession == game.away {
        Ball::Away
    } else {
        Ball::Unknown
    };
    LiveState {
        home_margin: i32::from(game.home_score) - i32::from(game.away_score),
        seconds_left,
        overtime,
        ball,
        home_spread,
    }
}

/// "4:12" as 252 seconds; `None` for an empty or unreadable clock, which
/// counts as the whole period left (the wider, more careful guess).
fn clock_seconds(clock: &str) -> Option<u32> {
    let (minutes, seconds) = clock.split_once(':')?;
    let minutes: u32 = minutes.trim().parse().ok()?;
    let seconds: u32 = seconds.trim().parse().ok()?;
    (seconds < 60).then_some(minutes * 60 + seconds)
}

/// The home team's expected margin that gives the simulation's pregame
/// chance at kickoff, for a game with no betting line (Elo only), so the
/// model starts where the guide did.
fn spread_for(pregame: f64, params: LiveParams) -> f64 {
    let at_kickoff = |spread: f64| {
        home_win_chance(
            &LiveState {
                home_margin: 0,
                seconds_left: REGULATION_SECONDS,
                overtime: false,
                ball: Ball::Unknown,
                home_spread: spread,
            },
            params,
        )
    };
    // The chance rises with the spread, so halve the interval: 60 steps
    // is far below a hundredth of a point.
    let (mut low, mut high) = (-50.0_f64, 50.0_f64);
    for _ in 0..60 {
        let mid = f64::midpoint(low, high);
        if at_kickoff(mid) < pregame {
            low = mid;
        } else {
            high = mid;
        }
    }
    f64::midpoint(low, high)
}

#[cfg(test)]
mod tests {
    use super::*;

    const FETCHED: &str = "2026-12-13T19:42:10Z";

    fn now_plus(seconds: f64) -> f64 {
        live::rfc3339_ms(FETCHED).unwrap() + seconds * 1000.0
    }

    fn feed() -> Feed {
        Feed::parse(include_str!("../../live/fixtures/sunday-in-progress.json")).unwrap()
    }

    fn swing(if_home_wins: f64, if_away_wins: f64) -> serde_json::Value {
        serde_json::json!({
            "if_home_wins": if_home_wins,
            "if_away_wins": if_away_wins,
            "swing": if_home_wins - if_away_wins,
            "root_for": null,
        })
    }

    /// A guide with the fixture's four games, where only Lions at Vikings
    /// matters: the team's playoff odds are 60% if the Vikings win and 40%
    /// if the Lions do, 50% published with the Vikings at 50%.
    fn rooting() -> Rooting {
        let game = |id: &str, away: &str, home: &str, playoffs: serde_json::Value| {
            serde_json::json!({
                "id": id, "gameday": "2026-12-13", "away": away, "home": home,
                "home_win_probability": 0.5, "spread_line": 0.0,
                "champion": swing(0.06, 0.04), "playoffs": playoffs,
                "nfc_north": swing(0.0, 0.0),
            })
        };
        serde_json::from_value(serde_json::json!({
            "generated_at": "2026-12-13T12:00:00Z", "season": 2026, "week": 15,
            "simulations": 1000, "team": "CHI",
            "focus": {
                "record": { "wins": 9, "losses": 5, "ties": 0 },
                "odds": { "playoffs": 0.5, "divisional_round": 0.2,
                          "conference_game": 0.1, "super_bowl": 0.07, "champion": 0.05 },
            },
            "nfc_north_divisional": 0.01,
            "games": [
                game("2026_15_JAX_HOU", "JAX", "HOU", swing(0.9, 0.1)),
                game("2026_15_DET_MIN", "DET", "MIN", swing(0.6, 0.4)),
                game("2026_15_TB_ATL", "TB", "ATL", swing(0.5, 0.5)),
                game("2026_15_SEA_SF", "SEA", "SF", swing(0.9, 0.1)),
            ],
        }))
        .unwrap()
    }

    #[test]
    fn reads_quarter_clock_and_ball() {
        let feed = feed();
        let det = feed
            .games
            .iter()
            .find(|g| g.id == "2026_15_DET_MIN")
            .unwrap();
        let state = live_state(det, -1.5);
        assert_eq!(state.home_margin, -3);
        assert_eq!(state.seconds_left, 900 + 252);
        assert!(!state.overtime);
        assert_eq!(state.ball, Ball::Home);
        assert!((state.home_spread + 1.5).abs() < 1e-12);
        let tb = feed
            .games
            .iter()
            .find(|g| g.id == "2026_15_TB_ATL")
            .unwrap();
        let half = live_state(tb, 0.0);
        assert_eq!(half.seconds_left, 1800);
        assert_eq!(half.ball, Ball::Unknown);
    }

    #[test]
    fn overtime_and_a_missing_clock() {
        let mut game = feed().games[1].clone();
        game.period = 5;
        game.clock = "6:30".to_string();
        let state = live_state(&game, 0.0);
        assert!(state.overtime);
        assert_eq!(state.seconds_left, 390);
        game.period = 2;
        game.clock = String::new();
        assert_eq!(live_state(&game, 0.0).seconds_left, 1800 + 900);
        assert_eq!(clock_seconds("4:75"), None);
    }

    #[test]
    fn moves_the_odds_along_the_live_games_swing() {
        let estimate = estimate(&rooting(), &feed(), now_plus(8.0)).unwrap();
        // Two games are on: Lions at Vikings (Lions up 3 in the 3rd, which
        // moves playoff odds toward 40%) and Bucs at Falcons at halftime
        // (no swing). The final and the game not yet started don't count.
        assert_eq!(estimate.games, 2);
        assert!(
            estimate.playoffs < 0.5 && estimate.playoffs > 0.4,
            "{}",
            estimate.playoffs
        );
        assert!(
            estimate.champion < 0.05 && estimate.champion > 0.04,
            "{}",
            estimate.champion
        );
        assert!((estimate.nfc_north_divisional - 0.01).abs() < 1e-12);
        assert_eq!(
            estimate.note,
            "Estimate from 2 live games, updated 8 seconds ago."
        );
    }

    #[test]
    fn none_without_a_fresh_live_game() {
        // Past 2 minutes the live scores come down, and so does the estimate.
        assert_eq!(estimate(&rooting(), &feed(), now_plus(121.0)), None);
        let mut paused = feed();
        paused.state = "paused".to_string();
        assert_eq!(estimate(&rooting(), &paused, now_plus(5.0)), None);
    }

    #[test]
    fn stays_a_probability() {
        let mut rooting = rooting();
        rooting.focus.odds.playoffs = 0.999;
        rooting.games[1].playoffs = serde_json::from_value(swing(0.0, 1.0)).unwrap();
        let estimate = estimate(&rooting, &feed(), now_plus(8.0)).unwrap();
        assert!(estimate.playoffs <= 1.0, "{}", estimate.playoffs);
    }

    #[test]
    fn a_game_with_no_line_starts_at_the_guides_chance() {
        let params = LiveParams::default();
        for pregame in [0.2, 0.5, 0.73] {
            let spread = spread_for(pregame, params);
            let state = LiveState {
                home_margin: 0,
                seconds_left: REGULATION_SECONDS,
                overtime: false,
                ball: Ball::Unknown,
                home_spread: spread,
            };
            assert!(
                (home_win_chance(&state, params) - pregame).abs() < 1e-6,
                "{pregame}"
            );
        }
    }
}
