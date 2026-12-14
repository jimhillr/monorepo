//! `record.json`, the page's "How accurate is this?" section: the published
//! record scored against what happened, beside the 2005 to 2025 backtest.
//! The format is in `docs/rooting-json.md`; change both together.

use std::collections::{HashMap, HashSet};

use bear_down_core::backtest::Forecasts;
use bear_down_core::{GameType, Outcome, Schedule};
use serde::{Deserialize, Serialize};

use bear_down_core::record::Entry;

/// The whole file.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Report {
    /// When it was scored, RFC 3339 UTC.
    pub generated_at: String,
    /// The model version this build's guides use.
    pub model: String,
    /// When the first recorded build was published, or `None` with no
    /// record yet.
    pub started: Option<String>,
    /// How many builds the record holds.
    pub builds: usize,
    /// Every model version the record's predictions came from, oldest
    /// first (`unknown` for guides that didn't name one).
    pub models: Vec<String>,
    /// Why the record couldn't be read for this build, or `None` when it
    /// was. The page then says so rather than show an empty record.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    /// Each game's last published win chance before it was played, from
    /// the favorite's side.
    pub games: Goal,
    /// Every team's chance to make the playoffs at the start of each
    /// regular-season week.
    pub playoffs: Goal,
    /// Every team's chance to win the Super Bowl at the start of each week.
    pub champion: Goal,
    /// The same scores for 2005 to 2025 (`docs/model-scorecard.json`), or
    /// `None` if it couldn't be read.
    pub backtest: Option<Backtest>,
}

/// The backtest's scores in the same shape, written by `bear_down backtest`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Backtest {
    pub from: u16,
    pub to: u16,
    /// The betting line, the source of every win chance that has one.
    pub games: Goal,
    pub playoffs: Goal,
    pub champion: Goal,
}

/// One kind of prediction, scored.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Goal {
    /// Predictions whose outcome is known.
    pub scored: usize,
    /// Predictions still waiting for theirs.
    pub pending: usize,
    /// The Brier score of the scored ones (lower is better).
    pub brier: Option<f64>,
    /// The Brier score of always saying how often it happened, the bar a
    /// model has to clear.
    pub base_rate_brier: Option<f64>,
    /// What was said against what happened, by range.
    pub bins: Vec<Bin>,
}

/// One range of predictions.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Bin {
    pub low: f64,
    pub high: f64,
    pub count: usize,
    /// Their average chance.
    pub said: f64,
    /// The share that happened.
    pub happened: f64,
}

/// Ranges for a favorite's win chance.
pub const GAME_EDGES: [f64; 6] = [0.5, 0.6, 0.7, 0.8, 0.9, 1.0];
/// Ranges for a chance to make the playoffs.
pub const PLAYOFF_EDGES: [f64; 7] = [0.0, 0.1, 0.3, 0.5, 0.7, 0.9, 1.0];
/// Ranges for a chance to win the Super Bowl.
pub const CHAMPION_EDGES: [f64; 6] = [0.0, 0.02, 0.05, 0.1, 0.2, 1.0];

impl Goal {
    /// Scores `forecasts` into `edges`' ranges.
    pub fn new(forecasts: &Forecasts, pending: usize, edges: &[f64]) -> Self {
        let scores = forecasts.scores();
        Goal {
            scored: forecasts.len(),
            pending,
            brier: scores.map(|scores| round(scores.brier, 4)),
            base_rate_brier: scores.map(|scores| round(scores.base_rate_brier, 4)),
            bins: forecasts
                .bins(edges)
                .into_iter()
                .map(|bin| Bin {
                    low: bin.low,
                    high: bin.high,
                    count: bin.count,
                    said: round(bin.predicted, 4),
                    happened: round(bin.actual, 4),
                })
                .collect(),
        }
    }
}

fn round(value: f64, places: i32) -> f64 {
    let scale = 10_f64.powi(places);
    (value * scale).round() / scale
}

/// 1 if the home team won, 0 if it lost, 0.5 for a tie.
fn home_result(outcome: Outcome) -> f64 {
    match outcome {
        Outcome::HomeWin => 1.0,
        Outcome::AwayWin => 0.0,
        Outcome::Tie => 0.5,
    }
}

/// A finished part of a season: who made the playoffs once the field is
/// set, and the champion once the Super Bowl is played.
struct Known {
    playoff_teams: Option<HashSet<String>>,
    champion: Option<String>,
}

/// Seven teams a conference since 2020, six before.
fn field_size(season: u16) -> usize {
    if season >= 2020 { 14 } else { 12 }
}

fn known(schedule: &Schedule, season: u16) -> Known {
    let Some(games) = schedule.season(season) else {
        return Known {
            playoff_teams: None,
            champion: None,
        };
    };
    let teams: HashSet<String> = games
        .playoffs()
        .flat_map(|game| [game.home_team.clone(), game.away_team.clone()])
        .collect();
    let champion = games
        .playoffs()
        .find(|game| game.game_type == GameType::SuperBowl)
        .and_then(|game| game.winner())
        .map(str::to_string);
    Known {
        playoff_teams: (teams.len() >= field_size(season)).then_some(teams),
        champion,
    }
}

/// The report for a build that couldn't read the record: no scores, a
/// reason, and the backtest.
pub fn unavailable(backtest: Option<Backtest>, generated_at: String) -> Report {
    let none = |edges: &[f64]| Goal::new(&Forecasts::new(), 0, edges);
    Report {
        generated_at,
        model: bear_down_core::MODEL_VERSION.to_string(),
        started: None,
        builds: 0,
        models: Vec::new(),
        error: Some("the record of past predictions couldn't be read for this build".to_string()),
        games: none(&GAME_EDGES),
        playoffs: none(&PLAYOFF_EDGES),
        champion: none(&CHAMPION_EDGES),
        backtest,
    }
}

/// Scores the record in `entries` (oldest first, as the live Worker
/// serves them) against `schedule`.
pub fn score(
    entries: &[Entry],
    schedule: &Schedule,
    backtest: Option<Backtest>,
    generated_at: String,
) -> Report {
    // A game's last published chance: later entries overwrite earlier ones.
    let mut chances: HashMap<&str, f64> = HashMap::new();
    let mut order: Vec<&str> = Vec::new();
    for entry in entries {
        for game in &entry.games {
            if chances
                .insert(game.id.as_str(), game.home_win_probability)
                .is_none()
            {
                order.push(game.id.as_str());
            }
        }
    }
    let results: HashMap<&str, Outcome> = schedule
        .games()
        .iter()
        .filter_map(|game| Some((game.id.as_str(), game.outcome()?)))
        .collect();
    let mut games = Forecasts::new();
    let mut games_pending = 0;
    for id in order {
        match results.get(id) {
            Some(&outcome) => games.push(chances[id], home_result(outcome)),
            None => games_pending += 1,
        }
    }

    // Season odds: each week's first build, what a fan saw going into it.
    let mut seen_weeks = HashSet::new();
    let mut known_seasons: HashMap<u16, Known> = HashMap::new();
    let (mut playoffs, mut champion) = (Forecasts::new(), Forecasts::new());
    let (mut playoffs_pending, mut champion_pending) = (0, 0);
    let hit = |yes: bool| if yes { 1.0 } else { 0.0 };
    for entry in entries {
        if !seen_weeks.insert((entry.season, entry.week)) {
            continue;
        }
        let known = known_seasons
            .entry(entry.season)
            .or_insert_with(|| known(schedule, entry.season));
        for (team, odds) in &entry.teams {
            if entry.round.is_none() {
                match &known.playoff_teams {
                    Some(field) => playoffs.push(odds.playoffs, hit(field.contains(team))),
                    None => playoffs_pending += 1,
                }
            }
            match &known.champion {
                Some(winner) => champion.push(odds.champion, hit(winner == team)),
                None => champion_pending += 1,
            }
        }
    }

    let mut models: Vec<String> = Vec::new();
    for entry in entries {
        let model = entry.model.clone().unwrap_or_else(|| "unknown".to_string());
        if !models.contains(&model) {
            models.push(model);
        }
    }
    Report {
        generated_at,
        model: bear_down_core::MODEL_VERSION.to_string(),
        started: entries.iter().map(|entry| entry.published_at.clone()).min(),
        builds: entries.len(),
        models,
        error: None,
        games: Goal::new(&games.favorites(), games_pending, &GAME_EDGES),
        playoffs: Goal::new(&playoffs, playoffs_pending, &PLAYOFF_EDGES),
        champion: Goal::new(&champion, champion_pending, &CHAMPION_EDGES),
        backtest,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bear_down_core::Team;
    use bear_down_core::record::from_guides;

    /// Every team's guide from one build, as the site publishes it.
    fn site(at: &str, week: Option<u8>) -> Vec<String> {
        Team::all()
            .map(|team| {
                serde_json::json!({
                    "generated_at": at, "season": 2026, "week": week, "model": "2026-12-05",
                    "team": team.abbr(),
                    "focus": { "odds": { "playoffs": 0.5, "champion": 0.03 } },
                    "games": [{ "id": "2026_15_CHI_GB", "away": "CHI", "home": "GB", "home_win_probability": 0.6, "odds_source": "line" }]
                })
                .to_string()
            })
            .collect()
    }

    fn schedule() -> Schedule {
        Schedule::parse(include_str!("../../../core/fixtures/seasons.csv"))
            .unwrap_or_else(|error| panic!("{error}"))
    }

    /// An entry for a 2025 week whose games and season are all known.
    fn entry_2025(at: &str, week: u8, chance: f64) -> Entry {
        let mut entry = from_guides(&site(at, Some(week)), None)
            .ok()
            .flatten()
            .unwrap_or_else(|| panic!("an entry"));
        entry.season = 2025;
        let schedule = schedule();
        let game = schedule
            .games()
            .iter()
            .find(|game| game.season == 2025 && game.week == week && game.is_played())
            .unwrap_or_else(|| panic!("a played 2025 game in week {week}"));
        entry.games[0].id = game.id.clone();
        entry.games[0].home_win_probability = chance;
        entry
    }

    #[test]
    fn the_last_chance_before_a_game_is_scored_and_each_week_once() {
        let entries = [
            entry_2025("2025-12-10T06:00:00Z", 15, 0.9),
            entry_2025("2025-12-11T06:00:00Z", 15, 0.7),
            entry_2025("2025-12-17T06:00:00Z", 16, 0.6),
        ];
        let report = score(&entries, &schedule(), None, "now".into());
        assert_eq!(report.builds, 3);
        assert_eq!(report.started.as_deref(), Some("2025-12-10T06:00:00Z"));
        assert_eq!(report.models, vec!["2026-12-05".to_string()]);
        assert_eq!((report.games.scored, report.games.pending), (2, 0));
        let said: f64 = report
            .games
            .bins
            .iter()
            .map(|bin| bin.said * bin.count as f64)
            .sum();
        assert!(
            (said - 1.3).abs() < 1e-9,
            "0.7 then 0.6 were the last chances, not 0.9"
        );
        // Two weeks, 32 teams each, the season finished.
        assert_eq!((report.playoffs.scored, report.playoffs.pending), (64, 0));
        assert_eq!((report.champion.scored, report.champion.pending), (64, 0));
        let made: usize = report
            .playoffs
            .bins
            .iter()
            .map(|bin| (bin.happened * bin.count as f64).round() as usize)
            .sum();
        assert_eq!(made, 28, "14 playoff teams in each of two weeks");
    }

    #[test]
    fn unknown_outcomes_wait() {
        let entries = [from_guides(&site("2026-12-13T06:00:00Z", Some(15)), None)
            .ok()
            .flatten()
            .unwrap_or_else(|| panic!("an entry"))];
        let report = score(&entries, &schedule(), None, "now".into());
        assert_eq!((report.games.scored, report.games.pending), (0, 1));
        assert_eq!((report.playoffs.scored, report.playoffs.pending), (0, 32));
        assert_eq!(report.champion.pending, 32);
        assert_eq!(report.games.brier, None);
    }

    #[test]
    fn an_empty_record_says_so() {
        let report = score(&[], &schedule(), None, "now".into());
        assert_eq!(report.started, None);
        assert_eq!(report.builds, 0);
        assert!(report.models.is_empty());
    }
}
