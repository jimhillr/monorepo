//! Each team's season so far, its rank against the league and its last
//! game.

use std::collections::{BTreeMap, HashMap};

use super::{Line, TeamGame};

/// A team's regular season so far: its own line and its opponents'.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct TeamSeason {
    pub team: String,
    pub games: u32,
    /// What the team did.
    pub own: Line,
    /// What its opponents did against it.
    pub allowed: Line,
    /// Points scored and allowed, when the schedule's scores were given.
    pub points: Option<(f64, f64)>,
}

/// Every team's regular season in `season`, by team. `scores` maps a game
/// id to its (away, home) final score, from `games.csv`; a game it lacks
/// leaves that team's points out.
pub fn team_seasons(
    games: &[TeamGame],
    season: u16,
    scores: &HashMap<String, (String, u16, u16)>,
) -> BTreeMap<String, TeamSeason> {
    let regular: Vec<&TeamGame> = games
        .iter()
        .filter(|game| game.season == season && game.season_type == "REG")
        .collect();
    let mut seasons: BTreeMap<String, TeamSeason> = BTreeMap::new();
    for game in &regular {
        let entry = seasons
            .entry(game.team.clone())
            .or_insert_with(|| TeamSeason {
                team: game.team.clone(),
                points: Some((0.0, 0.0)),
                ..TeamSeason::default()
            });
        entry.games += 1;
        entry.own += game.line;
        if let Some(opponent) = regular
            .iter()
            .find(|other| other.game_id == game.game_id && other.team != game.team)
        {
            entry.allowed += opponent.line;
        }
        entry.points = match (entry.points, scores.get(&game.game_id)) {
            (Some((scored, allowed)), Some((away_team, away, home))) => {
                let (us, them) = if *away_team == game.team {
                    (*away, *home)
                } else {
                    (*home, *away)
                };
                Some((scored + f64::from(us), allowed + f64::from(them)))
            }
            _ => None,
        };
    }
    seasons
}

/// A team stat a fan compares across the league.
pub struct Measure {
    /// "Points a game".
    pub label: &'static str,
    /// Whether more is better, which decides who ranks first.
    pub more_is_better: bool,
    /// The value, or `None` when it can't be known (points without scores).
    pub value: fn(&TeamSeason) -> Option<f64>,
}

fn per_game(season: &TeamSeason, total: f64) -> Option<f64> {
    (season.games > 0).then(|| total / f64::from(season.games))
}

/// The stats on each team's page, in order.
pub const MEASURES: [Measure; 12] = [
    Measure {
        label: "Points a game",
        more_is_better: true,
        value: |s| s.points.and_then(|(scored, _)| per_game(s, scored)),
    },
    Measure {
        label: "Points allowed a game",
        more_is_better: false,
        value: |s| s.points.and_then(|(_, allowed)| per_game(s, allowed)),
    },
    Measure {
        label: "Yards a game",
        more_is_better: true,
        value: |s| per_game(s, s.own.yards()),
    },
    Measure {
        label: "Yards allowed a game",
        more_is_better: false,
        value: |s| per_game(s, s.allowed.yards()),
    },
    Measure {
        label: "Passing yards a game",
        more_is_better: true,
        value: |s| per_game(s, s.own.passing_yards),
    },
    Measure {
        label: "Rushing yards a game",
        more_is_better: true,
        value: |s| per_game(s, s.own.rushing_yards),
    },
    Measure {
        label: "Passing yards allowed a game",
        more_is_better: false,
        value: |s| per_game(s, s.allowed.passing_yards),
    },
    Measure {
        label: "Rushing yards allowed a game",
        more_is_better: false,
        value: |s| per_game(s, s.allowed.rushing_yards),
    },
    Measure {
        label: "Turnover margin",
        more_is_better: true,
        value: |s| Some(s.own.takeaways() - s.own.giveaways()),
    },
    Measure {
        label: "Sacks",
        more_is_better: true,
        value: |s| Some(s.own.sacks),
    },
    Measure {
        label: "Sacks allowed",
        more_is_better: false,
        value: |s| Some(s.own.sacks_allowed),
    },
    Measure {
        label: "Penalty yards a game",
        more_is_better: false,
        value: |s| per_game(s, s.own.penalty_yards),
    },
];

/// `team`'s value for `measure` and its rank in the league (1 is best;
/// teams level share the better rank), or `None` when it has no value.
pub fn rank(
    seasons: &BTreeMap<String, TeamSeason>,
    team: &str,
    measure: &Measure,
) -> Option<(f64, usize)> {
    let value = (measure.value)(seasons.get(team)?)?;
    let better = seasons
        .values()
        .filter_map(measure.value)
        .filter(|other| {
            if measure.more_is_better {
                *other > value + 1e-9
            } else {
                *other < value - 1e-9
            }
        })
        .count();
    Some((value, better + 1))
}

/// `team`'s latest game in the file (playoffs included), with its
/// opponent's line from the same game when the file has it.
pub fn last_game<'g>(
    games: &'g [TeamGame],
    team: &str,
) -> Option<(&'g TeamGame, Option<&'g TeamGame>)> {
    let game = games
        .iter()
        .filter(|game| game.team == team)
        .max_by_key(|game| (game.season, game.week))?;
    let opponent = games
        .iter()
        .find(|other| other.game_id == game.game_id && other.team != team);
    Some((game, opponent))
}
