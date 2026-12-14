//! What the week ahead adds to each of the guide's games (decision 0018):
//! the betting line behind the win chance and who shows the game, so the
//! schedule view can list the whole week without another file. The format
//! is in `docs/rooting-json.md`; change both together.

use bear_down_core::watch::{BROADCASTS_2026, LAST_WEEK, Outlet, Reach, SeasonFile};
use bear_down_core::{Game, GameType, Season};
use serde::{Deserialize, Serialize};

use crate::rooting::Guide;

/// Who shows one game.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Tv {
    /// The channels and streams that show it nationally or regionally, as
    /// data file codes such as `CBS` or `PRIME`, never the local simulcast.
    /// Empty when not set yet (week 18 before week 17, playoff games until
    /// they are added).
    pub outlets: Vec<String>,
    /// Whether it is a Sunday afternoon CBS or FOX game, shown only in the
    /// markets the network picks.
    pub regional: bool,
    /// Where the outlets were found, from the season file; null when the
    /// Sunday afternoon rule sets them or nobody knows them yet.
    pub source: Option<String>,
    /// When `source` was last checked, `YYYY-MM-DD`; null with it.
    pub checked: Option<String>,
}

/// Adds the line and the broadcast to each of `guide`'s games that
/// `season` has. Games are left as they are when no broadcast file covers
/// the season, so an old season's guide still ships (decision 0018 rule 2).
///
/// # Errors
///
/// When the committed broadcast file doesn't parse.
pub fn fill(guide: &mut Guide, season: &Season) -> anyhow::Result<()> {
    let file = SeasonFile::parse(BROADCASTS_2026).map_err(anyhow::Error::msg)?;
    for entry in &mut guide.games {
        let Some(game) = season.games().iter().find(|game| game.id == entry.id) else {
            continue;
        };
        entry.spread_line = game.spread_line;
        if file.season == season.year {
            entry.tv = Some(tv(&file, game));
        }
    }
    Ok(())
}

/// Who shows `game`, from the season file or the Sunday afternoon rule.
fn tv(file: &SeasonFile, game: &Game) -> Tv {
    let listed = file.entry(&game.id);
    // Week 18's slots and the playoffs' networks are set late; until the
    // file lists them the rule would only guess.
    let guessed = game.game_type != GameType::Regular || game.week >= LAST_WEEK;
    let broadcasts = if listed.is_none() && guessed {
        Vec::new()
    } else {
        file.broadcasts(game)
    };
    Tv {
        outlets: broadcasts
            .iter()
            .filter(|broadcast| broadcast.outlet != Outlet::Local)
            .map(|broadcast| broadcast.outlet.code().to_owned())
            .collect(),
        regional: broadcasts
            .iter()
            .any(|broadcast| broadcast.reach == Reach::Regional),
        source: listed.map(|entry| entry.source.clone()),
        checked: listed.map(|entry| entry.checked.clone()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bear_down_core::Schedule;

    // Week 16 of 2026: a Sunday afternoon game (the rule), Christmas night
    // (the season file) and a week 18 game nobody has set yet.
    const CSV: &str = "game_id,season,game_type,week,gameday,gametime,away_team,away_score,home_team,home_score,location,result,spread_line,div_game
2026_16_KC_CHI,2026,REG,16,2026-12-20,13:00,KC,,CHI,,Home,,-3.5,0
2026_16_GB_CHI,2026,REG,16,2026-12-25,20:15,GB,,CHI,,Home,,1.5,1
2026_18_CHI_DET,2026,REG,18,2027-01-10,13:00,CHI,,DET,,Home,,,1
";

    fn game<'a>(season: &Season<'a>, id: &str) -> anyhow::Result<&'a Game> {
        season
            .games()
            .iter()
            .find(|game| game.id == id)
            .ok_or_else(|| anyhow::anyhow!("no {id}"))
    }

    #[test]
    fn sunday_afternoon_games_follow_the_rule_and_are_regional() -> anyhow::Result<()> {
        let schedule = Schedule::parse(CSV)?;
        let season = schedule
            .latest_season()
            .ok_or_else(|| anyhow::anyhow!("no season"))?;
        let file = SeasonFile::parse(BROADCASTS_2026).map_err(anyhow::Error::msg)?;
        let tv = tv(&file, game(&season, "2026_16_KC_CHI")?);
        // The road team is in the AFC, so CBS.
        assert_eq!(tv.outlets, ["CBS"]);
        assert!(tv.regional);
        assert_eq!((tv.source, tv.checked), (None, None));
        Ok(())
    }

    #[test]
    fn listed_games_carry_their_source_and_no_local_simulcast() -> anyhow::Result<()> {
        let schedule = Schedule::parse(CSV)?;
        let season = schedule
            .latest_season()
            .ok_or_else(|| anyhow::anyhow!("no season"))?;
        let file = SeasonFile::parse(BROADCASTS_2026).map_err(anyhow::Error::msg)?;
        let tv = tv(&file, game(&season, "2026_16_GB_CHI")?);
        assert!(!tv.outlets.is_empty());
        assert!(!tv.outlets.iter().any(|outlet| outlet == "LOCAL"));
        assert!(!tv.regional);
        assert!(tv.source.is_some_and(|source| source.contains("https://")));
        assert!(tv.checked.is_some());
        Ok(())
    }

    #[test]
    fn week_18_is_not_guessed() -> anyhow::Result<()> {
        let schedule = Schedule::parse(CSV)?;
        let season = schedule
            .latest_season()
            .ok_or_else(|| anyhow::anyhow!("no season"))?;
        let file = SeasonFile::parse(BROADCASTS_2026).map_err(anyhow::Error::msg)?;
        let tv = tv(&file, game(&season, "2026_18_CHI_DET")?);
        assert!(tv.outlets.is_empty());
        assert!(!tv.regional);
        Ok(())
    }
}
