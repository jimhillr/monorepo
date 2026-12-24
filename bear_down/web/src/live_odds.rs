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

use crate::data::{Game, Goal, Rooting, Swing};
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
    let chances = chances(rooting, feed, now_ms);
    if chances.is_empty() {
        return None;
    }
    let age = live::ago(feed.age_seconds(now_ms)?);
    let note = match chances.len() {
        1 => format!("Estimate from 1 live game, updated {age}."),
        n => format!("Estimate from {n} live games, updated {age}."),
    };
    Some(odds_with(rooting, &chances, note))
}

/// One game on now: the home team's chance the simulation used, and its
/// chance now from the live score.
#[derive(Clone, Debug, PartialEq)]
pub struct Chance {
    /// The game's nflverse id.
    pub id: String,
    /// The home team's chance before kickoff, as the guide has it.
    pub pregame: f64,
    /// The home team's chance now (`bear_down_core::live_chance`).
    pub now: f64,
}

/// Each game in the guide the page shows a fresh live score for, with its
/// chance now; empty when none is on. Only a game being played counts
/// (the plan's trust rules): never a final, which the next simulation
/// counts.
pub fn chances(rooting: &Rooting, feed: &Feed, now_ms: f64) -> Vec<Chance> {
    let params = LiveParams::default();
    rooting
        .games
        .iter()
        .filter(|game| feed.score(&game.id, now_ms).is_some_and(|s| s.on))
        .filter_map(|game| {
            let live = feed.games.iter().find(|g| g.id == game.id)?;
            let pregame = game.home_win_probability;
            let spread = game
                .spread_line
                .unwrap_or_else(|| spread_for(pregame, params));
            let now = home_win_chance(&live_state(live, spread), params);
            Some(Chance {
                id: game.id.clone(),
                pregame,
                now,
            })
        })
        .collect()
}

/// The published odds moved along each of `chances`.
fn odds_with(rooting: &Rooting, chances: &[Chance], note: String) -> Estimate {
    let base = &rooting.focus.odds;
    let mut champion = base.champion;
    let mut playoffs = base.playoffs;
    let mut nfc_north = rooting.nfc_north_divisional;
    for chance in chances {
        let Some(game) = rooting.games.iter().find(|g| g.id == chance.id) else {
            continue;
        };
        champion += shift(&game.champion, chance.pregame, chance.now);
        playoffs += shift(&game.playoffs, chance.pregame, chance.now);
        nfc_north += shift(&game.nfc_north, chance.pregame, chance.now);
    }
    Estimate {
        champion: within(base.champion, champion),
        playoffs: within(base.playoffs, playoffs),
        nfc_north_divisional: within(rooting.nfc_north_divisional, nfc_north),
        games: chances.len(),
        note,
    }
}

/// `moved` kept a probability. Adding up swings can overshoot, but an
/// estimate never makes certain what the simulation left open, so it stops
/// just short of 0 and 1 (the page then says "<0.001%" or ">99.9%"); odds
/// the simulation found certain stay as published.
fn within(published: f64, moved: f64) -> f64 {
    const SHORT_OF_CERTAIN: f64 = 1e-6;
    if published <= 0.0 || published >= 1.0 {
        published
    } else {
        moved.clamp(SHORT_OF_CERTAIN, 1.0 - SHORT_OF_CERTAIN)
    }
}

/// What is still at stake in a game on now for one goal: how far the
/// team's odds are expected to move between now and the final whistle.
/// The home team wins with chance `now` and moves the odds by
/// `(1 - now) * swing`, or loses and moves them by `now * swing`, so the
/// expected move is `2 * now * (1 - now) * |swing|`: the published swing
/// times how uncertain the game still is. A blowout sinks toward 0, a
/// one-score fourth quarter keeps most of the swing.
pub fn stake(swing: &Swing, now: f64) -> f64 {
    let now = now.clamp(0.0, 1.0);
    2.0 * now * (1.0 - now) * swing.swing.abs()
}

/// Ranks the games by what is still at stake for `goal`: a game not on
/// now by its published swing, as the guide ranks it, and a game on now
/// by its swing times how much more (or less) uncertain it is now than at
/// kickoff, `now * (1 - now) / (pregame * (1 - pregame))`. A blowout sinks
/// down the list; a game that has turned into a toss-up rises. A stable
/// sort, so games that tie keep the guide's order. True when a game on
/// now still has something at stake (the page then says so above the
/// list).
pub fn by_stake(games: &mut [&Game], chances: &[Chance], goal: Goal) -> bool {
    let key = |game: &Game| {
        let swing = goal.swing(game).swing.abs();
        match chances.iter().find(|c| c.id == game.id) {
            Some(c) => swing * uncertainty(c),
            None => swing,
        }
    };
    games.sort_by(|a, b| key(b).total_cmp(&key(a)));
    games.iter().any(|game| {
        chances
            .iter()
            .any(|c| c.id == game.id && stake(goal.swing(game), c.now) > 0.0)
    })
}

/// How uncertain a game on now is against how uncertain it was at
/// kickoff: 1 when nothing has changed, toward 0 as it is decided, above
/// 1 when a favorite's game has become close.
fn uncertainty(chance: &Chance) -> f64 {
    let spread = |p: f64| {
        let p = p.clamp(0.0, 1.0);
        p * (1.0 - p)
    };
    // A guide never publishes a certain game, but keep the ratio finite.
    spread(chance.now) / spread(chance.pregame).max(1e-6)
}

/// The "what if" for one game on now: its result flipped, so the team
/// now behind (or, level, the one less likely to win) wins.
#[derive(Clone, Debug, PartialEq)]
pub struct WhatIf {
    /// The game's nflverse id.
    pub id: String,
    /// The team that wins in the what if.
    pub winner: String,
    /// The team's odds with that result and every other game on now as
    /// the live scores say.
    pub estimate: Estimate,
}

/// The team's odds if `id`, a game on now, goes the other way to how it
/// is heading; `None` when that game isn't on now.
pub fn what_if(rooting: &Rooting, feed: &Feed, now_ms: f64, id: &str) -> Option<WhatIf> {
    let mut chances = chances(rooting, feed, now_ms);
    let game = rooting.games.iter().find(|g| g.id == id)?;
    let flipped = chances.iter_mut().find(|c| c.id == id)?;
    let home_wins = flipped.now < 0.5;
    flipped.now = if home_wins { 1.0 } else { 0.0 };
    let winner = if home_wins { &game.home } else { &game.away }.clone();
    let others = chances.len() - 1;
    let note = match others {
        0 => format!("If the {} win.", crate::teams::nickname(&winner)),
        1 => format!(
            "If the {} win, with the other live game as it stands.",
            crate::teams::nickname(&winner)
        ),
        n => format!(
            "If the {} win, with the other {n} live games as they stand.",
            crate::teams::nickname(&winner)
        ),
    };
    Some(WhatIf {
        id: id.to_string(),
        winner,
        estimate: odds_with(rooting, &chances, note),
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
        assert!(estimate.playoffs < 1.0, "{}", estimate.playoffs);
        assert_eq!(crate::data::percent(estimate.playoffs), ">99.9%");
    }

    #[test]
    fn only_the_simulation_makes_odds_certain() {
        assert_eq!(crate::data::percent(within(0.004, -0.2)), "<0.001%");
        assert_eq!(within(0.4, 0.5), 0.5);
        assert_eq!(within(1.0, 0.98), 1.0);
        assert_eq!(within(0.0, 0.0), 0.0);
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

    #[test]
    fn a_close_game_has_more_at_stake_than_a_blowout() {
        let s: Swing = serde_json::from_value(swing(0.6, 0.4)).unwrap();
        // Even: the whole expected move is half the swing.
        assert!((stake(&s, 0.5) - 0.1).abs() < 1e-12);
        assert!(stake(&s, 0.97) < stake(&s, 0.6));
        assert_eq!(stake(&s, 1.0), 0.0);
        assert_eq!(stake(&s, 0.0), 0.0);
    }

    #[test]
    fn a_blowout_sinks_and_a_close_finish_rises() {
        let mut rooting = rooting();
        let mut feed = feed();
        // Lions at Vikings swings playoff odds most (0.9), but the Lions
        // lead by 35 with two minutes left.
        rooting.games[1].playoffs = serde_json::from_value(swing(0.95, 0.05)).unwrap();
        let det = &mut feed.games[1];
        (det.away_score, det.home_score, det.period, det.clock) = (38, 3, 4, "2:00".into());
        // Bucs at Falcons swings it less (0.5), but the Falcons, 85%
        // before kickoff, are level in the fourth.
        rooting.games[2].home_win_probability = 0.85;
        rooting.games[2].playoffs = serde_json::from_value(swing(0.25, 0.75)).unwrap();
        let tb = &mut feed.games[2];
        (tb.state, tb.away_score, tb.home_score, tb.period, tb.clock) =
            ("in_progress".into(), 17, 17, 4, "3:00".into());
        let chances = chances(&rooting, &feed, now_plus(8.0));
        assert_eq!(chances.len(), 2);
        let mut games = rooting.ranked(Goal::Playoffs);
        let order = |games: &[&Game]| games.iter().map(|g| g.id.clone()).collect::<Vec<_>>();
        assert_eq!(order(&games)[0], "2026_15_DET_MIN");
        assert!(by_stake(&mut games, &chances, Goal::Playoffs));
        assert_eq!(
            order(&games),
            [
                "2026_15_TB_ATL",
                "2026_15_JAX_HOU",
                "2026_15_SEA_SF",
                "2026_15_DET_MIN"
            ]
        );
    }

    #[test]
    fn games_not_on_keep_the_guides_order() {
        let rooting = rooting();
        let mut games = rooting.ranked(Goal::SuperBowl);
        let before: Vec<_> = games.iter().map(|g| g.id.clone()).collect();
        assert!(!by_stake(&mut games, &[], Goal::SuperBowl));
        let after: Vec<_> = games.iter().map(|g| g.id.clone()).collect();
        assert_eq!(before, after);
    }

    #[test]
    fn nothing_at_stake_when_the_live_games_dont_matter() {
        let rooting = rooting();
        let chances = chances(&rooting, &feed(), now_plus(8.0));
        let mut games = rooting.ranked(Goal::NfcNorth);
        assert!(!by_stake(&mut games, &chances, Goal::NfcNorth));
    }

    #[test]
    fn what_if_flips_the_game_to_the_team_behind() {
        let rooting = rooting();
        let feed = feed();
        let now = now_plus(8.0);
        // The Lions lead the Vikings, so the what if is a Vikings win:
        // playoff odds go to 60% (the published 50% plus 0.5 * 0.2), and
        // the halftime game has no playoff swing.
        let flip = what_if(&rooting, &feed, now, "2026_15_DET_MIN").unwrap();
        assert_eq!(flip.winner, "MIN");
        assert!(
            (flip.estimate.playoffs - 0.6).abs() < 1e-12,
            "{}",
            flip.estimate.playoffs
        );
        assert_eq!(flip.estimate.games, 2);
        assert_eq!(
            flip.estimate.note,
            "If the Vikings win, with the other live game as it stands."
        );
        // The Bucs lead at the half, so the what if is a Falcons win.
        let flip = what_if(&rooting, &feed, now, "2026_15_TB_ATL").unwrap();
        assert_eq!(flip.winner, "ATL");
        // A final or a game not started has no what if.
        assert_eq!(what_if(&rooting, &feed, now, "2026_15_JAX_HOU"), None);
        assert_eq!(what_if(&rooting, &feed, now, "2026_15_SEA_SF"), None);
    }
}
