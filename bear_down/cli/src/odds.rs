//! `bear_down odds`: the odds in Bear Down's own D1 database (decision 0019
//! points 3 and 7). The release step writes a computation's 32 guides with
//! `wrangler d1 execute` and the deploy token, then makes its key current;
//! the SQL comes from [`bear_down_core::odds`], which the live Worker's
//! tests run on SQLite against its migration.
//!
//! - `bear_down odds sql --guide <rooting.json> --teams-dir <dir> --rows
//!   <out.sql> --current <out.sql>` writes the rows (`INSERT OR IGNORE`, one
//!   a team) and the statement that makes their key current, which reads
//!   the current key back.
//! - `bear_down odds check --guide <rooting.json> --answer <wrangler json>`
//!   says whether the key `wrangler` read back is the guide's, and fails
//!   when it isn't.

use std::path::Path;
use std::time::SystemTime;

use anyhow::{Context, bail};
use bear_down_core::Team;
use bear_down_core::odds::{self, Computation, Row};

/// The `odds` subcommand's options.
#[derive(Debug, PartialEq)]
pub enum Args {
    Sql {
        guide: String,
        teams_dir: String,
        rows: String,
        current: String,
    },
    Check {
        guide: String,
        answer: String,
    },
    /// Writes all 32 guides from `wrangler d1 execute --json` for
    /// `READ_CURRENT_GUIDES_SQL` to `out` (`CHI`) and `teams_dir/<TEAM>.json`,
    /// each with its header after a win and what its team can clinch worked
    /// out again from `games`.
    Export {
        answer: String,
        out: String,
        teams_dir: String,
        games: String,
    },
    /// Copies unchanged past-week archive files from `from` (a live site URL
    /// or local directory) into `archive`, skipping weeks already written.
    CopyArchive {
        from: String,
        archive: String,
        games: String,
    },
}

const USAGE: &str = "usage: bear_down odds sql --guide <rooting.json> --teams-dir <dir> --rows <out.sql> --current <out.sql>\n       bear_down odds check --guide <rooting.json> --answer <wrangler json>\n       bear_down odds export --answer <wrangler json> --out <rooting.json> --teams-dir <dir> [--games <path or URL>]\n       bear_down odds copy-archive --from <url or dir> --archive <dir> [--games <path or URL>]";

pub fn parse_args(args: impl IntoIterator<Item = String>) -> anyhow::Result<Args> {
    let mut args = args.into_iter();
    let command = args.next().context(USAGE)?;
    let (
        mut guide,
        mut teams_dir,
        mut rows,
        mut current,
        mut answer,
        mut out,
        mut from,
        mut archive,
        mut games,
    ) = (None, None, None, None, None, None, None, None, None);
    while let Some(arg) = args.next() {
        let mut value = || args.next().with_context(|| format!("{arg} needs a value"));
        match arg.as_str() {
            "--guide" => guide = Some(value()?),
            "--teams-dir" => teams_dir = Some(value()?),
            "--rows" => rows = Some(value()?),
            "--current" => current = Some(value()?),
            "--answer" => answer = Some(value()?),
            "--out" => out = Some(value()?),
            "--from" => from = Some(value()?),
            "--archive" => archive = Some(value()?),
            "--games" => games = Some(value()?),
            other => bail!("unknown argument {other:?}\n{USAGE}"),
        }
    }
    let need = |value: Option<String>, flag: &str| {
        value.with_context(|| format!("bear_down odds {command} needs {flag}\n{USAGE}"))
    };
    match command.as_str() {
        "sql" => Ok(Args::Sql {
            guide: need(guide, "--guide")?,
            teams_dir: need(teams_dir, "--teams-dir")?,
            rows: need(rows, "--rows")?,
            current: need(current, "--current")?,
        }),
        "check" => Ok(Args::Check {
            guide: need(guide, "--guide")?,
            answer: need(answer, "--answer")?,
        }),
        "export" => Ok(Args::Export {
            answer: need(answer, "--answer")?,
            out: need(out, "--out")?,
            teams_dir: need(teams_dir, "--teams-dir")?,
            games: games.unwrap_or_else(|| crate::GAMES_URL.to_string()),
        }),
        "copy-archive" => Ok(Args::CopyArchive {
            from: need(from, "--from")?,
            archive: need(archive, "--archive")?,
            games: games.unwrap_or_else(|| crate::GAMES_URL.to_string()),
        }),
        other => bail!("unknown odds command {other:?}\n{USAGE}"),
    }
}

pub fn run(args: &Args) -> anyhow::Result<()> {
    match args {
        Args::Sql {
            guide,
            teams_dir,
            rows,
            current,
        } => {
            let computation = read(Path::new(guide), Path::new(teams_dir))?;
            let at = crate::rfc3339(SystemTime::now());
            std::fs::write(rows, odds::insert_rows(&computation)?)
                .with_context(|| format!("couldn't write {rows}"))?;
            std::fs::write(current, odds::set_current(computation.key(), &at))
                .with_context(|| format!("couldn't write {current}"))?;
            eprintln!(
                "bear_down: odds for inputs key {} ({} teams) to {rows} and {current}",
                computation.key(),
                computation.rows().len()
            );
            Ok(())
        }
        Args::Check { guide, answer } => {
            let key = row(Path::new(guide))?.inputs;
            let text = std::fs::read_to_string(answer)
                .with_context(|| format!("couldn't read {answer}"))?;
            match odds::current_from_d1(&text).map_err(anyhow::Error::msg)? {
                Some(current) if current == key => {
                    eprintln!("bear_down: D1's current odds are inputs key {key}");
                    Ok(())
                }
                Some(current) => bail!("D1's current odds are inputs key {current}, not {key}"),
                None => bail!("D1 has no current odds, not {key}"),
            }
        }
        Args::Export {
            answer,
            out,
            teams_dir,
            games,
        } => export(
            Path::new(answer),
            Path::new(out),
            Path::new(teams_dir),
            games,
        ),
        Args::CopyArchive {
            from,
            archive,
            games,
        } => copy_archive(from, Path::new(archive), games),
    }
}

/// Writes all 32 guides from `READ_CURRENT_GUIDES_SQL`'s `wrangler` JSON to
/// `out` (`CHI`) and `teams_dir/<TEAM>.json`.
fn export(answer: &Path, out: &Path, teams_dir: &Path, games: &str) -> anyhow::Result<()> {
    let text = std::fs::read_to_string(answer)
        .with_context(|| format!("couldn't read {}", answer.display()))?;
    let computation = odds::guides_from_d1(&text).map_err(anyhow::Error::msg)?;
    if let Some(parent) = out.parent()
        && !parent.as_os_str().is_empty()
    {
        std::fs::create_dir_all(parent)
            .with_context(|| format!("couldn't create {}", parent.display()))?;
    }
    std::fs::create_dir_all(teams_dir)
        .with_context(|| format!("couldn't create {}", teams_dir.display()))?;
    // What is certain, and the header after a win, move no odd, so they aren't part of the inputs key, and
    // rows computed by an older build can lack it. Without the games file
    // each guide keeps what it was stored with.
    let schedule = crate::read_games(games)
        .and_then(|csv| crate::schedule::parse(&csv))
        .inspect_err(|e| eprintln!("bear_down: magic numbers not worked out again: {e:#}"))
        .ok();
    let season = schedule.as_ref().and_then(|s| s.latest_season());
    let last = season.and_then(|season| schedule.as_ref()?.season(season.year - 1));
    for row in computation.rows() {
        let mut value: serde_json::Value = serde_json::from_str(&row.guide)
            .with_context(|| format!("invalid guide JSON for {}", row.team))?;
        if let (Some(schedule), Some(season), Some(team)) =
            (&schedule, &season, Team::from_abbr(&row.team))
        {
            crate::clinch::refresh(&mut value, season, team)?;
            crate::clinch::refresh_before(&mut value, schedule, team);
            crate::proven::refresh(&mut value, season, last.as_ref(), team)?;
            crate::proven::refresh_before(&mut value, schedule, team)?;
            value["banner"] = serde_json::to_value(crate::banner::of(schedule, team))?;
        }
        let pretty = serde_json::to_string_pretty(&value)? + "\n";
        let path = if row.team == Team::BEARS.abbr() {
            out.to_path_buf()
        } else {
            teams_dir.join(format!("{}.json", row.team))
        };
        std::fs::write(&path, pretty)
            .with_context(|| format!("couldn't write {}", path.display()))?;
    }
    eprintln!(
        "bear_down: exported {} guides for inputs key {} from D1",
        computation.rows().len(),
        computation.key()
    );
    Ok(())
}

/// Copies past-week archive files from `from` (a live site URL such as
/// `https://bear-down.jimhillr.com` or a local site folder) into `dir`,
/// skipping any week already written in `dir`, and works out again what was
/// certain before each.
fn copy_archive(from: &str, dir: &Path, games: &str) -> anyhow::Result<()> {
    let schedule = crate::schedule::parse(&crate::read_games(games)?)?;
    let mut teams = vec![Team::BEARS];
    teams.extend(Team::all().filter(|&t| t != Team::BEARS));
    let weeks = crate::archive::past_weeks(&schedule);
    std::fs::create_dir_all(dir).with_context(|| format!("couldn't create {}", dir.display()))?;
    let base = from.trim_end_matches('/');
    let mut copied_weeks = 0_usize;
    for &week in &weeks {
        if crate::archive::is_written(dir, week, &teams) {
            continue;
        }
        for &team in &teams {
            let rel = week.path(team, Team::BEARS);
            let rel_str = rel.to_string_lossy().replace('\\', "/");
            let source = format!("{base}/archive/{rel_str}");
            let body = crate::read_games(&source)
                .with_context(|| format!("couldn't copy archive file {source}"))?;
            serde_json::from_str::<serde::de::IgnoredAny>(&body)
                .with_context(|| format!("archive file {source} isn't valid JSON"))?;
            let dest = dir.join(&rel);
            if let Some(parent) = dest.parent() {
                std::fs::create_dir_all(parent)
                    .with_context(|| format!("couldn't create {}", parent.display()))?;
            }
            std::fs::write(&dest, body)
                .with_context(|| format!("couldn't write {}", dest.display()))?;
        }
        copied_weeks += 1;
    }
    // The live site's files can be from before past weeks said what was
    // certain, or in an older build's words, and have no final scores.
    crate::archive::fill(dir, &schedule, &weeks, &teams)?;
    let index = serde_json::json!({ "weeks": weeks });
    let index_path = dir.join("index.json");
    std::fs::write(&index_path, serde_json::to_string_pretty(&index)? + "\n")
        .with_context(|| format!("couldn't write {}", index_path.display()))?;
    eprintln!(
        "bear_down: archive ready ({} weeks total, {} copied from {base})",
        weeks.len(),
        copied_weeks
    );
    Ok(())
}

/// Every team's guide: `guide` for its own team, `teams_dir/<team>.json`
/// for the others.
fn read(guide: &Path, teams_dir: &Path) -> anyhow::Result<Computation> {
    let first = row(guide)?;
    let mut rows = Vec::with_capacity(32);
    for team in Team::all() {
        if team.abbr() == first.team {
            continue;
        }
        rows.push(row(&teams_dir.join(format!("{}.json", team.abbr())))?);
    }
    rows.push(first);
    Ok(Computation::new(rows)?)
}

fn row(path: &Path) -> anyhow::Result<Row> {
    let text = std::fs::read_to_string(path)
        .with_context(|| format!("couldn't read {}", path.display()))?;
    Row::from_guide(&text).with_context(|| format!("{}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn guide(team: &str, key: &str) -> String {
        format!(
            r#"{{"generated_at":"2026-12-14T04:27:37Z","season":2026,"week":15,"model":"2026-12-14","inputs":"{key}","team":"{team}","games":[]}}"#
        )
    }

    /// A release's folder: the Bears in `rooting.json`, the rest in `teams/`.
    fn site(name: &str, key_of: impl Fn(&str) -> String) -> anyhow::Result<std::path::PathBuf> {
        let dir =
            std::env::temp_dir().join(format!("bear_down_odds_{name}_{}", std::process::id()));
        let teams = dir.join("teams");
        std::fs::create_dir_all(&teams)?;
        for team in Team::all() {
            let text = guide(team.abbr(), &key_of(team.abbr()));
            let path = if team == Team::BEARS {
                dir.join("rooting.json")
            } else {
                teams.join(format!("{}.json", team.abbr()))
            };
            std::fs::write(path, text)?;
        }
        Ok(dir)
    }

    fn sql(dir: &Path) -> anyhow::Result<()> {
        run(&Args::Sql {
            guide: dir.join("rooting.json").display().to_string(),
            teams_dir: dir.join("teams").display().to_string(),
            rows: dir.join("rows.sql").display().to_string(),
            current: dir.join("current.sql").display().to_string(),
        })
    }

    #[test]
    fn a_release_becomes_rows_and_a_current_key() -> anyhow::Result<()> {
        let dir = site("whole", |_| "abc".into())?;
        sql(&dir)?;
        let rows = std::fs::read_to_string(dir.join("rows.sql"))?;
        assert_eq!(rows.matches("INSERT OR IGNORE").count(), 32);
        let current = std::fs::read_to_string(dir.join("current.sql"))?;
        assert!(current.contains("'abc'"));
        std::fs::remove_dir_all(dir)?;
        Ok(())
    }

    #[test]
    fn a_release_with_two_keys_or_a_missing_team_is_refused() -> anyhow::Result<()> {
        let mixed = site("mixed", |team| {
            if team == "GB" {
                "def".into()
            } else {
                "abc".into()
            }
        })?;
        assert!(sql(&mixed).is_err());
        std::fs::remove_dir_all(mixed)?;
        let missing = site("missing", |_| "abc".into())?;
        std::fs::remove_file(missing.join("teams/GB.json"))?;
        assert!(sql(&missing).is_err());
        std::fs::remove_dir_all(missing)?;
        Ok(())
    }

    #[test]
    fn check_compares_d1s_key_with_the_guides() -> anyhow::Result<()> {
        let dir = site("check", |_| "abc".into())?;
        let check = |answer: &str| {
            std::fs::write(dir.join("answer.json"), answer)?;
            run(&Args::Check {
                guide: dir.join("rooting.json").display().to_string(),
                answer: dir.join("answer.json").display().to_string(),
            })
        };
        assert!(check(r#"[{"results":[{"inputs":"abc"}]}]"#).is_ok());
        assert!(check(r#"[{"results":[{"inputs":"old"}]}]"#).is_err());
        assert!(check(r#"[{"results":[]}]"#).is_err());
        assert!(check("not json").is_err());
        std::fs::remove_dir_all(dir)?;
        Ok(())
    }

    #[test]
    fn export_writes_all_32_guides_from_d1_answer() -> anyhow::Result<()> {
        let dir = std::env::temp_dir().join(format!("bear_down_export_{}", std::process::id()));
        std::fs::create_dir_all(&dir)?;
        let results: Vec<_> = Team::all()
            .map(|team| {
                serde_json::json!({
                    "team": team.abbr(),
                    "guide": guide(team.abbr(), "abc"),
                })
            })
            .collect();
        let answer_path = dir.join("guides-d1.json");
        std::fs::write(
            &answer_path,
            serde_json::json!([{ "results": results, "success": true }]).to_string(),
        )?;
        let out = dir.join("site/rooting.json");
        let teams_dir = dir.join("site/teams");
        run(&Args::Export {
            answer: answer_path.display().to_string(),
            out: out.display().to_string(),
            teams_dir: teams_dir.display().to_string(),
            games: concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../core/fixtures/season-2026-week-15.csv"
            )
            .to_string(),
        })?;
        let bears = std::fs::read_to_string(&out)?;
        // D1's row had no magic numbers; the exported guide does.
        assert!(bears.contains("Magic number"), "{bears}");
        assert!(bears.contains("\"team\": \"CHI\""));
        assert!(bears.contains("\"inputs\": \"abc\""));
        let gb = std::fs::read_to_string(teams_dir.join("GB.json"))?;
        assert!(gb.contains("\"team\": \"GB\""));
        // The header after a win is worked out again too, from results alone.
        let lions = std::fs::read_to_string(teams_dir.join("DET.json"))?;
        assert!(lions.contains("\"headline\": \"Lions win!"), "{lions}");
        assert!(!teams_dir.join("CHI.json").exists());
        std::fs::remove_dir_all(dir)?;
        Ok(())
    }

    /// The archive on the live site is from before past weeks said what was
    /// certain, and a deploy that reuses the odds copies it.
    #[test]
    fn a_copied_past_week_gains_what_was_certain_then() -> anyhow::Result<()> {
        let dir = std::env::temp_dir().join(format!("bear_down_copied_{}", std::process::id()));
        let games = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../core/fixtures/season-2026-week-15.csv"
        );
        let schedule = crate::schedule::parse(&std::fs::read_to_string(games)?)?;
        let live = dir.join("live/archive");
        // The live site's guides have the proven sides of the version in use,
        // which are kept (`archive/certain.rs` tests the ones that don't).
        let version = bear_down_clinch::version::PROVEN;
        let proven = format!(r#","proven":{{"version":"{version}","sides":[]}}}}"#);
        let proved = |team: Team| {
            let guide = guide(team.abbr(), "abc");
            format!("{}{proven}", guide.trim_end_matches('}'))
        };
        for week in crate::archive::past_weeks(&schedule) {
            for team in Team::all() {
                let path = live.join(week.path(team, Team::BEARS));
                std::fs::create_dir_all(path.parent().context("no folder")?)?;
                std::fs::write(path, proved(team))?;
            }
        }
        let archive = dir.join("archive");
        run(&Args::CopyArchive {
            from: dir.join("live").display().to_string(),
            archive: archive.display().to_string(),
            games: games.to_string(),
        })?;
        let dolphins = std::fs::read_to_string(archive.join("teams/MIA/2026-week-14.json"))?;
        assert!(dolphins.contains("Out of reach"), "{dolphins}");
        let bears = std::fs::read_to_string(archive.join("2026-week-01.json"))?;
        assert_eq!(bears, proved(Team::BEARS));
        std::fs::remove_dir_all(dir)?;
        Ok(())
    }

    #[test]
    fn arguments() {
        let args = |list: &[&str]| parse_args(list.iter().map(ToString::to_string));
        assert!(matches!(
            args(&[
                "sql",
                "--guide",
                "g",
                "--teams-dir",
                "t",
                "--rows",
                "r",
                "--current",
                "c"
            ]),
            Ok(Args::Sql { .. })
        ));
        assert!(matches!(
            args(&["check", "--guide", "g", "--answer", "a"]),
            Ok(Args::Check { .. })
        ));
        assert!(matches!(
            args(&["export", "--answer", "a", "--out", "o", "--teams-dir", "t"]),
            Ok(Args::Export { .. })
        ));
        assert!(matches!(
            args(&[
                "copy-archive",
                "--from",
                "https://example.com",
                "--archive",
                "a"
            ]),
            Ok(Args::CopyArchive { .. })
        ));
        assert!(args(&["sql", "--guide", "g"]).is_err());
        assert!(args(&["nope"]).is_err());
        assert!(args(&[]).is_err());
    }
}
