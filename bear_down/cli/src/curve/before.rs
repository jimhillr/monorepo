//! Each game with the two teams' records as they stood before its week.

use std::collections::BTreeMap;

use bear_down_clinch::curve::Form;
use bear_down_core::{GameType, Outcome, Record, Team};

use super::games::Played;

/// A regular-season game and what both teams had done before that week.
#[derive(Debug, Clone, Copy)]
pub struct Before<'a> {
    pub game: &'a Played,
    pub home: Form,
    pub away: Form,
}

type Records = BTreeMap<&'static str, Record>;

/// Every regular-season game but those of the first season, which only
/// gives the second one its last records. `games` is in order of season
/// and week.
pub fn each(games: &[Played]) -> Vec<Before<'_>> {
    let mut last = Records::new();
    let mut all = Vec::new();
    for (index, season) in games.chunk_by(|a, b| a.season == b.season).enumerate() {
        let mut now = Records::new();
        for week in season.chunk_by(|a, b| a.week == b.week) {
            let regular = || week.iter().filter(|game| game.kind == GameType::Regular);
            if index > 0 {
                let form = |team: Team| Form {
                    now: now.get(team.abbr()).copied().unwrap_or_default(),
                    last: last.get(team.abbr()).copied(),
                };
                all.extend(regular().map(|game| Before {
                    game,
                    home: form(game.home),
                    away: form(game.away),
                }));
            }
            regular().for_each(|game| add(&mut now, game));
        }
        last = now;
    }
    all
}

/// Adds a game's result to both teams' records.
fn add(records: &mut Records, game: &Played) {
    let outcome = game.outcome();
    for (team, won) in [
        (game.home, outcome == Outcome::HomeWin),
        (game.away, outcome == Outcome::AwayWin),
    ] {
        let record = records.entry(team.abbr()).or_default();
        if outcome == Outcome::Tie {
            record.ties += 1;
        } else if won {
            record.wins += 1;
        } else {
            record.losses += 1;
        }
    }
}
