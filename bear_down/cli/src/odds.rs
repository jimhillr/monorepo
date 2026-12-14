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
}

const USAGE: &str = "usage: bear_down odds sql --guide <rooting.json> --teams-dir <dir> --rows <out.sql> --current <out.sql>\n       bear_down odds check --guide <rooting.json> --answer <wrangler json>";

pub fn parse_args(args: impl IntoIterator<Item = String>) -> anyhow::Result<Args> {
    let mut args = args.into_iter();
    let command = args.next().context(USAGE)?;
    let (mut guide, mut teams_dir, mut rows, mut current, mut answer) =
        (None, None, None, None, None);
    while let Some(arg) = args.next() {
        let mut value = || args.next().with_context(|| format!("{arg} needs a value"));
        match arg.as_str() {
            "--guide" => guide = Some(value()?),
            "--teams-dir" => teams_dir = Some(value()?),
            "--rows" => rows = Some(value()?),
            "--current" => current = Some(value()?),
            "--answer" => answer = Some(value()?),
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
    }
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
        assert!(args(&["sql", "--guide", "g"]).is_err());
        assert!(args(&["nope"]).is_err());
        assert!(args(&[]).is_err());
    }
}
