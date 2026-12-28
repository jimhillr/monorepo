//! `--archive <dir>`: rebuilds every past week of the latest season into
//! `<dir>/<season>-week-<nn>.json`, plus `<dir>/index.json`, for the web
//! app's Past weeks picker (phase 3 of `docs/plans/2026-11-archive.md`).
//! With `--teams-dir`, every other team's past weeks go to
//! `<dir>/teams/<team>/<season>-week-<nn>.json`, from the same simulation
//! of each week (decision 0011). With `--archive-keep`, a week whose guides
//! are all in the folder already is kept, not rebuilt: a past week never
//! changes, so a game-day rebuild only simulates the week a final just
//! completed (step 2 of `docs/retros/2026-12-22-fast-guide-refresh.md`). What was
//! certain before each week is worked out again for every guide, kept ones
//! included ([`certain`]), and each game's final score is put beside what the
//! guide said of it ([`scores`]). The formats are in `docs/rooting-json.md`.

mod certain;
mod scores;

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
/// once, since each is a whole simulation. With `keep`, a week that is
/// already in `dir` for every team ([`is_written`]) is left as it is.
/// Returns every past week, as the index lists them.
pub fn write(
    dir: &Path,
    schedule: &Schedule,
    teams: &[Team],
    keep: bool,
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
    let todo: Vec<Week> = weeks
        .iter()
        .copied()
        .filter(|&week| !(keep && is_written(dir, week, teams)))
        .collect();
    if todo.len() < weeks.len() {
        eprintln!(
            "bear_down: kept {} past weeks already in {}",
            weeks.len() - todo.len(),
            dir.display()
        );
    }
    on_every_core(todo, |week| write_week(dir, schedule, week, teams, &guides))?;
    fill(dir, schedule, &weeks, teams)?;
    write_index(dir, &weeks)?;
    Ok(weeks)
}

/// Puts what doesn't come from a simulation into the past guides already in
/// `dir`, whoever wrote them: what was certain before each week, and the
/// final scores.
pub fn fill(dir: &Path, schedule: &Schedule, weeks: &[Week], teams: &[Team]) -> anyhow::Result<()> {
    certain::fill(dir, schedule, weeks, teams)?;
    scores::fill(dir, schedule, weeks, teams)
}

/// Writes `dir/index.json`, which lists `weeks`.
pub fn write_index(dir: &Path, weeks: &[Week]) -> anyhow::Result<()> {
    let index = Index {
        weeks: weeks.to_vec(),
    };
    let json = serde_json::to_string_pretty(&index)?;
    let path = dir.join("index.json");
    std::fs::write(&path, json + "\n").with_context(|| format!("couldn't write {}", path.display()))
}

/// Does `work` on each of `items`, as many at once as there are cores, and
/// returns the first error once every worker has stopped.
pub fn on_every_core<T: Send>(
    items: Vec<T>,
    work: impl Fn(T) -> anyhow::Result<()> + Sync,
) -> anyhow::Result<()> {
    let workers = std::thread::available_parallelism().map_or(1, usize::from);
    let workers = workers.min(items.len());
    let queue = Mutex::new(items.into_iter());
    let next = || queue.lock().ok().and_then(|mut queue| queue.next());
    let results: Vec<anyhow::Result<()>> = std::thread::scope(|scope| {
        let handles: Vec<_> = (0..workers)
            .map(|_| {
                scope.spawn(|| {
                    while let Some(item) = next() {
                        work(item)?;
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
    results.into_iter().collect()
}

/// Whether `week`'s guide for every one of `teams` is in `dir`, each a
/// whole JSON document, so a cut-off file from an earlier run counts as
/// missing.
pub fn is_written(dir: &Path, week: Week, teams: &[Team]) -> bool {
    let Some(&first) = teams.first() else {
        return false;
    };
    teams.iter().all(|&team| {
        std::fs::read(dir.join(week.path(team, first)))
            .is_ok_and(|bytes| serde_json::from_slice::<serde::de::IgnoredAny>(&bytes).is_ok())
    })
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
        let written = write(&dir, &schedule, &teams, false, |before| {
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
    fn keep_rebuilds_only_the_weeks_missing_a_guide() {
        use std::sync::atomic::{AtomicUsize, Ordering};
        let dir =
            std::env::temp_dir().join(format!("bear_down_archive_keep_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let schedule = fixture(2024, 5);
        let Some(chiefs) = Team::from_abbr("KC") else {
            panic!("KC is a team")
        };
        let teams = [Team::BEARS, chiefs];
        let built = AtomicUsize::new(0);
        let guides = |before: &Schedule| {
            built.fetch_add(1, Ordering::Relaxed);
            let season = before.latest_season().context("no season")?;
            let week = season.current_week().map_or(0, |week| week.number);
            Ok(teams
                .iter()
                .map(|team| format!("{{\"team\": \"{team}\", \"week\": {week}}}\n"))
                .collect())
        };
        let all = weeks(2024, 1..=4);
        assert_eq!(
            write(&dir, &schedule, &teams, false, guides).ok(),
            Some(all.clone())
        );
        assert_eq!(built.swap(0, Ordering::Relaxed), 4);
        // Week 1 stays as it is; week 2 has lost a team's guide, week 3's
        // was cut off and week 4's index entry is all that's left of it.
        let path = |name: &str| dir.join(name);
        let kept = "{\"kept\": true}\n";
        let _ = std::fs::write(path("2024-week-01.json"), kept);
        let _ = std::fs::remove_file(path("teams/KC/2024-week-02.json"));
        let _ = std::fs::write(path("2024-week-03.json"), "{\"team\": ");
        let _ = std::fs::remove_file(path("2024-week-04.json"));
        let _ = std::fs::remove_file(path("teams/KC/2024-week-04.json"));
        assert!(is_written(
            &dir,
            Week {
                season: 2024,
                week: 1
            },
            &teams
        ));
        assert!(!is_written(
            &dir,
            Week {
                season: 2024,
                week: 3
            },
            &teams
        ));
        assert_eq!(write(&dir, &schedule, &teams, true, guides).ok(), Some(all));
        assert_eq!(built.load(Ordering::Relaxed), 3);
        let read = |name: &str| std::fs::read_to_string(path(name)).unwrap_or_default();
        assert_eq!(read("2024-week-01.json"), kept);
        assert_eq!(
            read("teams/KC/2024-week-02.json"),
            "{\"team\": \"KC\", \"week\": 2}\n"
        );
        assert_eq!(
            read("2024-week-03.json"),
            "{\"team\": \"CHI\", \"week\": 3}\n"
        );
        assert_eq!(
            read("2024-week-04.json"),
            "{\"team\": \"CHI\", \"week\": 4}\n"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_failed_week_fails_the_archive() {
        let dir =
            std::env::temp_dir().join(format!("bear_down_archive_err_{}", std::process::id()));
        let result = write(&dir, &fixture(2024, 3), &[Team::BEARS], false, |_| {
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
