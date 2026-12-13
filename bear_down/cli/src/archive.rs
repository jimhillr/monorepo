//! `--archive <dir>`: rebuilds every past week of the latest season into
//! `<dir>/<season>-week-<nn>.json`, plus `<dir>/index.json`, for the web
//! app's Past weeks picker (phase 3 of `docs/plans/2026-11-archive.md`).
//! With `--teams-dir`, every other team's past weeks go to
//! `<dir>/teams/<team>/<season>-week-<nn>.json`, from the same simulation
//! of each week (decision 0011). The formats are in
//! `docs/rooting-json.md`.

use std::path::Path;
use std::sync::Mutex;

use anyhow::{Context, anyhow, bail};
use bear_down_core::{Schedule, Team};
use serde::Serialize;

/// One past week, as `archive/index.json` lists it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub struct Week {
    pub season: u16,
    pub week: u8,
}

impl Week {
    /// The week's file name, as in `2026-week-07.json`.
    pub fn file_name(self) -> String {
        format!("{}-week-{:02}.json", self.season, self.week)
    }

    /// Where `team`'s guide for the week goes under the archive folder:
    /// the file name itself for the first team (`first`, the Bears on the
    /// site), `teams/<team>/<file name>` for any other.
    pub fn path(self, team: Team, first: Team) -> std::path::PathBuf {
        if team == first {
            self.file_name().into()
        } else {
            Path::new("teams").join(team.abbr()).join(self.file_name())
        }
    }
}

/// `archive/index.json`.
#[derive(Debug, Serialize)]
struct Index {
    weeks: Vec<Week>,
}

/// The latest season's past weeks, oldest first: every regular-season week
/// whose games have all been played. The live guide's week still has games
/// to play, so it is never one of them. Playoff rounds are left out: their
/// guides have no week to pick (`Rooting::archive_week` in the web app).
pub fn past_weeks(schedule: &Schedule) -> Vec<Week> {
    let Some(season) = schedule.latest_season() else {
        return Vec::new();
    };
    season
        .weeks()
        .filter(|week| {
            week.games()
                .iter()
                .all(|game| !game.game_type.is_playoff() && game.is_played())
        })
        .map(|week| Week {
            season: season.year,
            week: week.number,
        })
        .collect()
}

/// Rebuilds every past week's guides for `teams` into `dir` with `guides`,
/// which turns the schedule as it stood before a week into each team's
/// JSON for that week, in the order of `teams`, and writes the index. The
/// first team's guides go in `dir` itself and the others' in
/// `dir/teams/<team>/` ([`Week::path`]). Weeks are rebuilt on every core at
/// once, since each is a whole simulation. Returns the weeks written.
pub fn write(
    dir: &Path,
    schedule: &Schedule,
    teams: &[Team],
    guides: impl Fn(&Schedule) -> anyhow::Result<Vec<String>> + Sync,
) -> anyhow::Result<Vec<Week>> {
    let first = *teams.first().context("the archive needs a team")?;
    for &team in teams.iter().filter(|&&team| team != first) {
        let teams_dir = dir.join("teams").join(team.abbr());
        std::fs::create_dir_all(&teams_dir)
            .with_context(|| format!("couldn't create {}", teams_dir.display()))?;
    }
    std::fs::create_dir_all(dir).with_context(|| format!("couldn't create {}", dir.display()))?;
    let weeks = past_weeks(schedule);
    let queue = Mutex::new(weeks.iter().copied());
    let next = || queue.lock().ok().and_then(|mut queue| queue.next());
    let workers = std::thread::available_parallelism().map_or(1, usize::from);
    let results: Vec<anyhow::Result<()>> = std::thread::scope(|scope| {
        let handles: Vec<_> = (0..workers.min(weeks.len()))
            .map(|_| {
                scope.spawn(|| {
                    while let Some(week) = next() {
                        write_week(dir, schedule, week, teams, &guides)?;
                    }
                    Ok(())
                })
            })
            .collect();
        handles
            .into_iter()
            .map(|handle| {
                handle
                    .join()
                    .unwrap_or_else(|_| Err(anyhow!("an archive worker panicked")))
            })
            .collect()
    });
    results.into_iter().collect::<anyhow::Result<()>>()?;
    let index = Index {
        weeks: weeks.clone(),
    };
    let json = serde_json::to_string_pretty(&index)?;
    let path = dir.join("index.json");
    std::fs::write(&path, json + "\n")
        .with_context(|| format!("couldn't write {}", path.display()))?;
    Ok(weeks)
}

fn write_week(
    dir: &Path,
    schedule: &Schedule,
    week: Week,
    teams: &[Team],
    guides: &impl Fn(&Schedule) -> anyhow::Result<Vec<String>>,
) -> anyhow::Result<()> {
    let before = schedule.as_of(week.season, week.week)?;
    let jsons = guides(&before).with_context(|| format!("week {}", week.week))?;
    if jsons.len() != teams.len() {
        bail!(
            "week {}: {} guides for {} teams",
            week.week,
            jsons.len(),
            teams.len()
        );
    }
    for (&team, json) in teams.iter().zip(jsons) {
        let path = dir.join(week.path(team, teams[0]));
        std::fs::write(&path, json)
            .with_context(|| format!("couldn't write {}", path.display()))?;
    }
    eprintln!(
        "bear_down: wrote week {} of {} for {} teams",
        week.week,
        week.season,
        teams.len()
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture(year: u16, week: u8) -> Schedule {
        let full = match Schedule::parse(include_str!("../../core/fixtures/seasons.csv")) {
            Ok(schedule) => schedule,
            Err(error) => panic!("fixture should parse: {error}"),
        };
        match full.as_of(year, week) {
            Ok(schedule) => schedule,
            Err(error) => panic!("{year} week {week}: {error}"),
        }
    }

    fn weeks(season: u16, numbers: std::ops::RangeInclusive<u8>) -> Vec<Week> {
        numbers.map(|week| Week { season, week }).collect()
    }

    #[test]
    fn past_weeks_are_the_played_regular_season_weeks() {
        assert_eq!(past_weeks(&fixture(2024, 12)), weeks(2024, 1..=11));
        assert_eq!(past_weeks(&fixture(2024, 1)), Vec::new());
        // In the playoffs, the whole regular season is past, but no round is.
        assert_eq!(past_weeks(&fixture(2020, 18)), weeks(2020, 1..=17));
    }

    #[test]
    fn writes_each_past_week_and_the_index() {
        let dir = std::env::temp_dir().join(format!("bear_down_archive_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let schedule = fixture(2024, 4);
        let Some(chiefs) = Team::from_abbr("KC") else {
            panic!("KC is a team")
        };
        let teams = [Team::BEARS, chiefs];
        let written = write(&dir, &schedule, &teams, |before| {
            let season = before.latest_season().context("no season")?;
            let week = season.current_week().map_or(0, |week| week.number);
            Ok(teams
                .iter()
                .map(|team| format!("{{\"team\": \"{team}\", \"week\": {week}}}\n"))
                .collect())
        });
        assert_eq!(written.ok(), Some(weeks(2024, 1..=3)));
        let read = |name: &str| std::fs::read_to_string(dir.join(name)).unwrap_or_default();
        // Each file is that week's guide: the schedule as it stood before it.
        // The first team's are at the top, every other team's in its folder.
        assert_eq!(
            read("2024-week-01.json"),
            "{\"team\": \"CHI\", \"week\": 1}\n"
        );
        assert_eq!(
            read("2024-week-03.json"),
            "{\"team\": \"CHI\", \"week\": 3}\n"
        );
        assert_eq!(
            read("teams/KC/2024-week-03.json"),
            "{\"team\": \"KC\", \"week\": 3}\n"
        );
        let index: serde_json::Value = match serde_json::from_str(&read("index.json")) {
            Ok(index) => index,
            Err(error) => panic!("index.json should be JSON: {error}"),
        };
        assert_eq!(
            index,
            serde_json::json!({"weeks": [
                {"season": 2024, "week": 1},
                {"season": 2024, "week": 2},
                {"season": 2024, "week": 3},
            ]})
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_failed_week_fails_the_archive() {
        let dir =
            std::env::temp_dir().join(format!("bear_down_archive_err_{}", std::process::id()));
        let result = write(&dir, &fixture(2024, 3), &[Team::BEARS], |_| {
            Err(anyhow!("boom"))
        });
        // Either week may fail first, since they run at once.
        assert!(
            result
                .as_ref()
                .is_err_and(|error| format!("{error:#}").ends_with(": boom")),
            "{result:?}"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }
}
