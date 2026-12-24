//! The per-season broadcast file, `data/broadcasts/<season>.toml`: every
//! game the Sunday afternoon rule doesn't decide, with its source.

use std::collections::HashMap;

use serde::Deserialize;

use super::outlet::{Broadcast, Outlet, Reach, sunday_afternoon_network, with_local_simulcast};
use super::slots::Moved;
use crate::games::{Date, Game, Kickoff};

/// One game's entry in the season file.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GameEntry {
    /// The nflverse game id, for example `2026_16_GB_CHI`.
    pub id: String,
    /// The channels and streams that show it.
    pub outlets: Vec<Outlet>,
    /// True for a Sunday afternoon game moved between CBS and FOX (a cross
    /// flex): still regional, but not on the network the rule gives.
    #[serde(default)]
    pub regional: bool,
    /// The day and US Eastern kickoff the league moved the game to, when
    /// nflverse still had the old slot (`moved_from`, `YYYY-MM-DD HH:MM`).
    /// All three or none ([`super::slots`]).
    #[serde(default)]
    pub gameday: Option<String>,
    #[serde(default)]
    pub gametime: Option<String>,
    #[serde(default)]
    pub moved_from: Option<String>,
    /// Where the outlets were found.
    pub source: String,
    /// When they were last checked, `YYYY-MM-DD`.
    pub checked: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct File {
    season: u16,
    #[serde(default)]
    game: Vec<GameEntry>,
}

/// A parsed season file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SeasonFile {
    /// The season it covers.
    pub season: u16,
    entries: HashMap<String, GameEntry>,
    moved: HashMap<String, Moved>,
}

impl GameEntry {
    /// The move the entry records, if any.
    fn moved(&self) -> Result<Option<Moved>, String> {
        match (&self.gameday, &self.gametime, &self.moved_from) {
            (None, None, None) => Ok(None),
            (Some(day), Some(time), Some(from)) => {
                let (from_day, from_time) = from
                    .split_once(' ')
                    .ok_or("moved_from: expected YYYY-MM-DD HH:MM")?;
                let slot = |day: &str, time: &str| -> Result<(Date, Kickoff), String> {
                    Ok((day.parse()?, time.parse()?))
                };
                Ok(Some(Moved {
                    to: slot(day, time)?,
                    from: slot(from_day, from_time)?,
                }))
            }
            _ => Err("gameday, gametime and moved_from go together".to_owned()),
        }
    }
}

impl SeasonFile {
    /// Parses and checks a season file: known outlets, at least one per
    /// game, a dated source, and each game listed once.
    ///
    /// # Errors
    ///
    /// The first problem found, as a message naming the game.
    pub fn parse(text: &str) -> Result<SeasonFile, String> {
        let file: File = toml::from_str(text).map_err(|error| error.to_string())?;
        let mut entries = HashMap::new();
        let mut moves = HashMap::new();
        for entry in file.game {
            if entry.outlets.is_empty() {
                return Err(format!("{}: no outlets", entry.id));
            }
            if entry.source.trim().is_empty() {
                return Err(format!("{}: no source", entry.id));
            }
            entry
                .checked
                .parse::<Date>()
                .map_err(|error| format!("{}: checked: {error}", entry.id))?;
            if !entry.id.starts_with(&format!("{}_", file.season)) {
                return Err(format!("{}: not a {} game", entry.id, file.season));
            }
            if let Some(moved) = entry
                .moved()
                .map_err(|error| format!("{}: {error}", entry.id))?
            {
                moves.insert(entry.id.clone(), moved);
            }
            if let Some(old) = entries.insert(entry.id.clone(), entry) {
                return Err(format!("{}: listed twice", old.id));
            }
        }
        Ok(SeasonFile {
            season: file.season,
            entries,
            moved: moves,
        })
    }

    /// The entry for a game, if the file lists it.
    #[must_use]
    pub fn entry(&self, game_id: &str) -> Option<&GameEntry> {
        self.entries.get(game_id)
    }

    /// The move the file records for a game, if any.
    #[must_use]
    pub fn moved(&self, game_id: &str) -> Option<Moved> {
        self.moved.get(game_id).copied()
    }

    /// Every entry, in no particular order.
    pub fn entries(&self) -> impl Iterator<Item = &GameEntry> {
        self.entries.values()
    }

    /// How `game` is shown: from the file when it lists the game, else by
    /// the Sunday afternoon rule. Empty when neither knows, which the
    /// freshness eval reports.
    #[must_use]
    pub fn broadcasts(&self, game: &Game) -> Vec<Broadcast> {
        if let Some(entry) = self.entry(&game.id) {
            let reach = if entry.regional {
                Reach::Regional
            } else {
                Reach::National
            };
            return with_local_simulcast(&entry.outlets, reach);
        }
        sunday_afternoon_network(game)
            .map(|outlet| {
                vec![Broadcast {
                    outlet,
                    reach: Reach::Regional,
                }]
            })
            .unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::games::Schedule;

    const SAMPLE: &str = r#"
season = 2026

[[game]]
id = "2026_16_GB_CHI"
outlets = ["NETFLIX"]
source = "https://example.com/christmas"
checked = "2026-12-05"

[[game]]
id = "2026_15_NE_KC"
outlets = ["ESPN", "ABC"]
source = "https://example.com/mnf"
checked = "2026-12-05"
"#;

    #[test]
    fn parses_entries() -> Result<(), String> {
        let file = SeasonFile::parse(SAMPLE)?;
        assert_eq!(file.season, 2026);
        assert_eq!(file.entries().count(), 2);
        assert_eq!(
            file.entry("2026_15_NE_KC")
                .map(|entry| entry.outlets.clone()),
            Some(vec![Outlet::Espn, Outlet::Abc])
        );
        Ok(())
    }

    #[test]
    fn rejects_bad_files() {
        let bad = [
            SAMPLE.replace("\"NETFLIX\"", "\"HBO\""),
            SAMPLE.replace("[\"NETFLIX\"]", "[]"),
            SAMPLE.replace("2026-12-05\"\n\n[[game]]", "Dec 5\"\n\n[[game]]"),
            SAMPLE.replace("2026_15_NE_KC", "2026_16_GB_CHI"),
            SAMPLE.replace("2026_15_NE_KC", "2025_15_NE_KC"),
            SAMPLE.replace("https://example.com/mnf", " "),
            // Half a move, and one from nowhere.
            format!("{SAMPLE}gametime = \"16:30\"\n"),
            format!(
                "{SAMPLE}gameday = \"2026-12-19\"\ngametime = \"16:30\"\nmoved_from = \"Sunday\"\n"
            ),
        ];
        for text in bad {
            assert!(SeasonFile::parse(&text).is_err(), "{text}");
        }
    }

    #[test]
    fn the_file_wins_over_the_rule() -> Result<(), String> {
        let file = SeasonFile::parse(SAMPLE)?;
        let csv = "game_id,season,game_type,week,gameday,gametime,away_team,away_score,home_team,home_score,location,result,spread_line,div_game\n\
            2026_16_GB_CHI,2026,REG,16,2026-12-25,13:00,GB,,CHI,,Home,,,1\n\
            2026_14_KC_CHI,2026,REG,14,2026-12-13,13:00,KC,,CHI,,Home,,,0\n\
            2026_14_KC_DEN,2026,REG,14,2026-12-14,20:15,KC,,DEN,,Home,,,1\n";
        let schedule = Schedule::parse(csv).map_err(|error| error.to_string())?;
        let game = |id: &str| {
            schedule
                .games()
                .iter()
                .find(|game| game.id == id)
                .ok_or_else(|| format!("{id} not in the schedule"))
        };
        let (christmas, sunday, monday) = (
            game("2026_16_GB_CHI")?,
            game("2026_14_KC_CHI")?,
            game("2026_14_KC_DEN")?,
        );
        assert_eq!(
            file.broadcasts(christmas),
            vec![
                Broadcast {
                    outlet: Outlet::Netflix,
                    reach: Reach::National
                },
                Broadcast {
                    outlet: Outlet::Local,
                    reach: Reach::HomeMarkets
                },
            ]
        );
        assert_eq!(
            file.broadcasts(sunday),
            vec![Broadcast {
                outlet: Outlet::Cbs,
                reach: Reach::Regional
            }]
        );
        assert!(file.broadcasts(monday).is_empty());
        Ok(())
    }
}
