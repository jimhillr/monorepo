//! The final score of every game of a past week, in the archive's guides,
//! so the app's Schedule shows a past week's results beside what the guide
//! said before them (BEAR-018).
//!
//! A past guide is rebuilt from the results before its week, so its own
//! games have no score. Like what was certain ([`super::certain`]), scores
//! need no simulation, and go into kept and copied guides too.

use std::collections::HashMap;
use std::path::Path;

use anyhow::Context;
use bear_down_core::{Schedule, Score, Team};

use super::{Week, on_every_core};

/// Puts the final scores into the guides of `weeks` already in `dir` for
/// `teams`, whose first team's are in `dir` itself ([`Week::path`]).
pub fn fill(dir: &Path, schedule: &Schedule, weeks: &[Week], teams: &[Team]) -> anyhow::Result<()> {
    let first = *teams.first().context("the archive needs a team")?;
    let season = schedule
        .latest_season()
        .context("the schedule has no games")?;
    let finals: HashMap<&str, Score> = season
        .games()
        .iter()
        .filter_map(|game| Some((game.id.as_str(), game.score?)))
        .collect();
    let paths = weeks
        .iter()
        .flat_map(|week| teams.iter().map(|&team| dir.join(week.path(team, first))))
        .collect();
    on_every_core(paths, |path| fill_one(&path, &finals))
}

/// Gives each game of the guide at `path` its `final_score`.
fn fill_one(path: &Path, finals: &HashMap<&str, Score>) -> anyhow::Result<()> {
    let text = std::fs::read_to_string(path)
        .with_context(|| format!("couldn't read {}", path.display()))?;
    let mut guide: serde_json::Value = serde_json::from_str(&text)
        .with_context(|| format!("{} isn't valid JSON", path.display()))?;
    let mut changed = false;
    let games = guide
        .get_mut("games")
        .and_then(serde_json::Value::as_array_mut);
    for game in games.into_iter().flatten() {
        let Some(score) = game
            .get("id")
            .and_then(serde_json::Value::as_str)
            .and_then(|id| finals.get(id))
        else {
            continue;
        };
        let score = serde_json::json!({ "away": score.away, "home": score.home });
        if game.get("final_score") != Some(&score) {
            game["final_score"] = score;
            changed = true;
        }
    }
    // An unchanged guide keeps its bytes, as in `certain`.
    if !changed {
        return Ok(());
    }
    std::fs::write(path, serde_json::to_string_pretty(&guide)? + "\n")
        .with_context(|| format!("couldn't write {}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_past_guide_gains_the_final_scores_once() -> anyhow::Result<()> {
        let schedule = Schedule::parse(include_str!(
            "../../../core/fixtures/season-2026-week-15.csv"
        ))?;
        let dir = std::env::temp_dir().join(format!("bear_down_scores_{}", std::process::id()));
        std::fs::create_dir_all(&dir)?;
        let season = schedule.latest_season().context("a season")?;
        let game = season
            .games()
            .iter()
            .find(|game| game.week == 14)
            .context("a game")?;
        let score = game.score.context("a score")?;
        let week = Week {
            season: 2026,
            week: 14,
        };
        let path = dir.join(week.file_name());
        let guide = serde_json::json!({"games": [{"id": game.id}, {"id": "no such game"}]});
        std::fs::write(&path, guide.to_string())?;
        fill(&dir, &schedule, &[week], &[Team::BEARS])?;
        let once = std::fs::read_to_string(&path)?;
        let read: serde_json::Value = serde_json::from_str(&once)?;
        assert_eq!(
            read["games"][0]["final_score"],
            serde_json::json!({"away": score.away, "home": score.home})
        );
        assert_eq!(read["games"][1].get("final_score"), None);
        fill(&dir, &schedule, &[week], &[Team::BEARS])?;
        assert_eq!(std::fs::read_to_string(&path)?, once);
        std::fs::remove_dir_all(dir)?;
        Ok(())
    }
}
