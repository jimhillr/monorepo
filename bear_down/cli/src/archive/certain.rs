//! What was certain before each past week (BEAR-014, BEAR-024, decision
//! 0028 point 3), and the sides proven then (decision 0027), for the
//! archive's guides.
//!
//! Both are worked out from the results before the week alone and need no
//! simulation. What was certain goes into every past week's guide on every
//! build. So a week kept from the last release, or copied from the live
//! site, says the same as one just rebuilt, and a change to the words
//! reaches them all. The proven sides take up to a minute and a half a week
//! for all the teams, so a guide that has them from the version of the picks
//! in use keeps them: the results before a past week never change.

use std::path::Path;
use std::time::Instant;

use anyhow::Context;
use bear_down_core::{Schedule, Team};

use super::{Week, on_every_core};

/// Puts what was certain before each of `weeks` into the guides already in
/// `dir` for `teams`, whose first team's are in `dir` itself ([`Week::path`]).
pub fn fill(dir: &Path, schedule: &Schedule, weeks: &[Week], teams: &[Team]) -> anyhow::Result<()> {
    let first = *teams.first().context("the archive needs a team")?;
    let started = Instant::now();
    let before = weeks
        .iter()
        .map(|&week| Ok((week, schedule.as_of(week.season, week.week)?)))
        .collect::<anyhow::Result<Vec<_>>>()?;
    let guides: Vec<_> = before
        .iter()
        .flat_map(|(week, before)| teams.iter().map(move |&team| (*week, before, team)))
        .collect();
    let count = guides.len();
    on_every_core(guides, |(week, before, team)| {
        fill_one(&dir.join(week.path(team, first)), before, team)
    })?;
    eprintln!(
        "bear_down: what was certain in {} past guides, in {:.1} s",
        count,
        started.elapsed().as_secs_f64()
    );
    // One guide after another: each search already runs on every core.
    let started = Instant::now();
    let mut proven = 0_usize;
    for (week, before) in &before {
        for &team in teams {
            proven += usize::from(prove_one(&dir.join(week.path(team, first)), before, team)?);
        }
    }
    eprintln!(
        "bear_down: the proven sides of {proven} past guides, {} kept, in {:.1} s",
        count - proven,
        started.elapsed().as_secs_f64()
    );
    Ok(())
}

/// Puts the sides proven for `team` before the guide's week into the guide
/// at `path`, as `proven`, unless it has them from the version in use.
/// Returns whether it worked them out.
fn prove_one(path: &Path, before: &Schedule, team: Team) -> anyhow::Result<bool> {
    let text = std::fs::read_to_string(path)
        .with_context(|| format!("couldn't read {}", path.display()))?;
    let mut guide: serde_json::Value = serde_json::from_str(&text)
        .with_context(|| format!("{} isn't valid JSON", path.display()))?;
    if crate::proven::is_current(&guide) {
        return Ok(false);
    }
    let season = before
        .latest_season()
        .context("the schedule has no games")?;
    let last = before.season(season.year - 1);
    let said = guide.get("proven").cloned();
    crate::proven::refresh(&mut guide, &season, last.as_ref(), team)?;
    if guide.get("proven") != said.as_ref() {
        std::fs::write(path, serde_json::to_string_pretty(&guide)? + "\n")
            .with_context(|| format!("couldn't write {}", path.display()))?;
    }
    Ok(true)
}

/// Puts `team`'s answer into the guide at `path`. `before` is the schedule
/// as it stood before the guide's week, with no later score in it.
fn fill_one(path: &Path, before: &Schedule, team: Team) -> anyhow::Result<()> {
    let text = std::fs::read_to_string(path)
        .with_context(|| format!("couldn't read {}", path.display()))?;
    let mut guide: serde_json::Value = serde_json::from_str(&text)
        .with_context(|| format!("{} isn't valid JSON", path.display()))?;
    let season = before
        .latest_season()
        .context("the schedule has no games")?;
    let said = guide.get("clinch").cloned();
    crate::clinch::refresh(&mut guide, &season, team)?;
    // An unchanged guide keeps its bytes: parsing and writing a number again
    // can move its last digit.
    if guide.get("clinch") == said.as_ref() {
        return Ok(());
    }
    std::fs::write(path, serde_json::to_string_pretty(&guide)? + "\n")
        .with_context(|| format!("couldn't write {}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use bear_down_core::Score;

    /// The 2026 season with its first 15 weeks played.
    const WEEK_15: &str = include_str!("../../../core/fixtures/season-2026-week-15.csv");
    /// Guides that have the proven sides of the version in use, so only
    /// what was certain is worked out.
    const OLD: &str = "{\"swing\": 1.1041000000000001, \"clinch\": {\"goals\": []}, \"proven\": {\"version\": \"4.0\", \"sides\": []}}\n";
    const BARE: &str =
        "{\"swing\": 1.1041000000000001, \"proven\": {\"version\": \"4.0\", \"sides\": []}}\n";
    /// A guide from before past weeks had proven sides.
    const UNPROVEN: &str = "{\"swing\": 1.1041000000000001}\n";

    fn schedule() -> Schedule {
        Schedule::parse(WEEK_15).unwrap_or_else(|error| panic!("the fixture: {error}"))
    }

    fn week(week: u8) -> Week {
        Week { season: 2026, week }
    }

    fn team(abbr: &str) -> Team {
        Team::from_abbr(abbr).unwrap_or_else(|| panic!("{abbr} is no team"))
    }

    /// The guides of `weeks` for `teams`, each `text` until [`fill`] has run.
    fn filled(
        name: &str,
        schedule: &Schedule,
        weeks: &[Week],
        teams: &[Team],
        text: &str,
    ) -> Vec<String> {
        let dir = std::env::temp_dir().join(format!(
            "bear_down_archive_certain_{name}_{}",
            std::process::id()
        ));
        let paths: Vec<_> = weeks
            .iter()
            .flat_map(|week| {
                teams
                    .iter()
                    .map(|&team| dir.join(week.path(team, teams[0])))
            })
            .collect();
        for path in &paths {
            let folder = path.parent().unwrap_or(&dir);
            std::fs::create_dir_all(folder)
                .and_then(|()| std::fs::write(path, text))
                .unwrap_or_else(|error| panic!("{}: {error}", path.display()));
        }
        fill(&dir, schedule, weeks, teams).unwrap_or_else(|error| panic!("{error:#}"));
        let guides = paths
            .iter()
            .map(|path| std::fs::read_to_string(path).unwrap_or_default())
            .collect();
        let _ = std::fs::remove_dir_all(&dir);
        guides
    }

    #[test]
    fn a_past_guide_gains_what_was_certain_before_its_week() {
        let teams = [Team::BEARS, team("MIA")];
        let guides = filled("gains", &schedule(), &[week(14)], &teams, BARE);
        // Before week 14 nothing was certain or close for the Bears, so their
        // guide keeps its bytes; the Dolphins were out.
        assert_eq!(guides[0], BARE);
        let dolphins: serde_json::Value = serde_json::from_str(&guides[1]).unwrap_or_default();
        assert_eq!(dolphins["clinch"]["goals"][0]["value"], "Out of reach");
        // An older build's words go, where there is nothing to say too.
        let guides = filled("older", &schedule(), &[week(14)], &teams, OLD);
        assert!(!guides[0].contains("clinch"), "{}", guides[0]);
        assert!(guides[1].contains("Out of reach"), "{}", guides[1]);
    }

    #[test]
    fn a_past_guide_gains_the_sides_proven_before_its_week_once() {
        assert_eq!(
            bear_down_clinch::version::PROVEN.to_string(),
            "4.0",
            "the fixtures' version"
        );
        let teams = [Team::BEARS];
        let guides = filled("proves", &schedule(), &[week(15)], &teams, UNPROVEN);
        let guide: serde_json::Value = serde_json::from_str(&guides[0]).unwrap_or_default();
        assert_eq!(guide["proven"]["version"], "4.0");
        // Every one of the week's 15 other games is in one of the four lists.
        let lists = ["cannot_matter", "not_proven", "out_of_time"];
        let listed = guide["proven"]["sides"].as_array().map_or(0, Vec::len)
            + lists
                .iter()
                .map(|list| guide["proven"][list].as_array().map_or(0, Vec::len))
                .sum::<usize>();
        assert_eq!(listed, 15, "{}", guides[0]);
        // The version in use is kept as it is, whatever it says; an older one
        // is worked out again.
        let kept = "{\"proven\": {\"version\": \"4.0\", \"sides\": [], \"kept\": true}}\n";
        let same = filled("kept", &schedule(), &[week(15)], &teams, kept);
        assert!(same[0].contains("\"kept\": true"), "{}", same[0]);
        let older = kept.replace("4.0", "3.1");
        let again = filled("again", &schedule(), &[week(15)], &teams, &older);
        assert!(!again[0].contains("kept"), "{}", again[0]);
        assert!(again[0].contains("\"version\": \"4.0\""), "{}", again[0]);
    }

    /// The same answers whatever happened from the week on.
    #[test]
    fn no_later_score_leaks_into_a_past_week() {
        let schedule = schedule();
        let other = Schedule::from_games(
            schedule
                .games()
                .iter()
                .cloned()
                .map(|mut game| {
                    if game.week >= 15 {
                        // Every home team wins, week 16 and on included.
                        game.score = Some(Score { away: 0, home: 40 });
                    }
                    game
                })
                .collect(),
        );
        let teams = [Team::BEARS, team("MIA"), team("DAL")];
        let weeks = [week(14), week(15)];
        let guides = filled("as_played", &schedule, &weeks, &teams, BARE);
        assert!(guides[3].contains("Magic number 1"), "{}", guides[3]);
        assert_eq!(guides, filled("otherwise", &other, &weeks, &teams, BARE));
    }
}
