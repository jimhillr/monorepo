//! `archive/published.json`: what the site published for each past
//! regular-season week, from the record (BEAR-016, decision 0016), so a
//! past week's rebuilt guide can show "We said then" beside it
//! (BEAR-016). The format is in
//! `docs/rooting-json.md`, "The archive"; change both together.

use std::collections::{BTreeMap, HashMap};

use bear_down_core::record::{Entry, SeasonOdds};
use serde::{Deserialize, Serialize};

/// The whole file.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Published {
    /// Every recorded regular-season week, oldest first. Weeks from before
    /// the record started aren't here.
    pub weeks: Vec<Week>,
}

/// What the site published for one week.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Week {
    pub season: u16,
    pub week: u8,
    /// When the week's first recorded build was published: the season
    /// odds below are that build's, as the record scores them.
    pub published_at: String,
    /// The model version that build names, or `None` if it named none.
    pub model: Option<String>,
    /// Every team's season odds in that build.
    pub teams: BTreeMap<String, SeasonOdds>,
    /// The week's games, each with the last win chance published before it
    /// was played, in the order the guides first listed them.
    pub games: Vec<Game>,
}

/// One game's last published win chance.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Game {
    pub id: String,
    pub away: String,
    pub home: String,
    pub home_win_probability: f64,
    pub odds_source: Option<String>,
    /// When the build that published this chance was published.
    pub published_at: String,
    /// The model version of that build.
    pub model: Option<String>,
}

/// The published odds of every recorded regular-season week. `entries`
/// may come in any order; playoff rounds are left out, as the archive
/// leaves them out.
pub fn weeks(entries: &[Entry]) -> Published {
    let mut sorted: Vec<&Entry> = entries.iter().filter(|e| e.round.is_none()).collect();
    sorted.sort_by(|a, b| a.published_at.cmp(&b.published_at));
    let mut weeks: Vec<Week> = Vec::new();
    let mut index: HashMap<(u16, u8), usize> = HashMap::new();
    for entry in sorted {
        let at = *index.entry((entry.season, entry.week)).or_insert_with(|| {
            weeks.push(Week {
                season: entry.season,
                week: entry.week,
                published_at: entry.published_at.clone(),
                model: entry.model.clone(),
                teams: entry.teams.clone(),
                games: Vec::new(),
            });
            weeks.len() - 1
        });
        let games = &mut weeks[at].games;
        // A game is in a build only while it is still to be played, so a
        // later build's chance is the later one before kickoff.
        for chance in &entry.games {
            let game = Game {
                id: chance.id.clone(),
                away: chance.away.clone(),
                home: chance.home.clone(),
                home_win_probability: chance.home_win_probability,
                odds_source: chance.odds_source.clone(),
                published_at: entry.published_at.clone(),
                model: entry.model.clone(),
            };
            match games.iter_mut().find(|g| g.id == game.id) {
                Some(kept) => *kept = game,
                None => games.push(game),
            }
        }
    }
    weeks.sort_by_key(|week| (week.season, week.week));
    Published { weeks }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bear_down_core::record::GameChance;

    fn entry(at: &str, week: u8, model: &str, playoffs: f64, games: &[(&str, f64)]) -> Entry {
        Entry {
            published_at: at.to_string(),
            commit: None,
            model: Some(model.to_string()),
            inputs: None,
            simulator: None,
            simulations: None,
            season: 2026,
            week,
            round: None,
            teams: BTreeMap::from([(
                "CHI".to_string(),
                SeasonOdds {
                    playoffs,
                    champion: 0.03,
                },
            )]),
            games: games
                .iter()
                .map(|(id, chance)| GameChance {
                    id: (*id).to_string(),
                    away: "GB".to_string(),
                    home: "CHI".to_string(),
                    home_win_probability: *chance,
                    odds_source: Some("line".to_string()),
                })
                .collect(),
        }
    }

    #[test]
    fn season_odds_come_from_the_weeks_first_build_and_games_from_their_last() {
        let entries = [
            entry(
                "2026-12-10T06:00:00Z",
                15,
                "2026-12-09",
                0.6,
                &[("b", 0.55)],
            ),
            entry(
                "2026-12-08T06:00:00Z",
                15,
                "2026-12-05",
                0.41,
                &[("a", 0.7), ("b", 0.5)],
            ),
            entry("2026-12-02T06:00:00Z", 14, "2026-12-05", 0.3, &[("c", 0.2)]),
        ];
        let published = weeks(&entries);
        let found: Vec<(u16, u8)> = published.weeks.iter().map(|w| (w.season, w.week)).collect();
        assert_eq!(found, [(2026, 14), (2026, 15)], "oldest first");
        let week = &published.weeks[1];
        assert_eq!(week.published_at, "2026-12-08T06:00:00Z");
        assert_eq!(week.model.as_deref(), Some("2026-12-05"));
        assert_eq!(
            week.teams["CHI"].playoffs, 0.41,
            "the first build's, not 0.6"
        );
        let games: Vec<(&str, f64, Option<&str>)> = week
            .games
            .iter()
            .map(|g| (g.id.as_str(), g.home_win_probability, g.model.as_deref()))
            .collect();
        assert_eq!(
            games,
            [
                ("a", 0.7, Some("2026-12-05")),
                ("b", 0.55, Some("2026-12-09"))
            ],
            "each game's last chance, with the model that made it"
        );
    }

    #[test]
    fn playoff_rounds_and_an_empty_record_give_no_weeks() {
        let mut playoff = entry("2027-01-10T06:00:00Z", 19, "2026-12-05", 0.5, &[]);
        playoff.round = Some("wild_card".to_string());
        assert_eq!(weeks(&[playoff]).weeks, []);
        assert_eq!(weeks(&[]).weeks, []);
    }
}
