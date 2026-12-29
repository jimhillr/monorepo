//! The Rust live tests `evals observe` repeats every day: each project's
//! `tests/live.rs`, which a deploy runs too (`LIVE_TESTS_DIR`,
//! standards/docs/evals.md). The job runner has no Rust toolchain, so its
//! image carries them built, one program a folder
//! (operate/job_runner/container/Dockerfile).
//!
//! Only a test the program reports counts. One it never names is an error,
//! and one it hadn't finished in time is a failure: neither is a pass.

use std::io::Read;
use std::path::{Component, Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use anyhow::Result;
use evals_model::{Eval, EvalResult, Kind, ResultStatus, Stage};

use crate::observe::env_lines;
use crate::reports::{TestCase, parse_cargo_output};
use crate::run::{RunContext, has_match, judge, result};

/// How long one project's live tests may take. They try a page for up to two
/// minutes when its site hangs, and the job runner's step ends at eight.
pub const TIME_LIMIT: Duration = Duration::from_secs(180);

/// Enough that a test waiting for a slow page doesn't hold up the others,
/// however few processors the job runner has.
const THREADS: &str = "--test-threads=8";

/// How much of a failed run's output goes in the log.
const MAX_SAID: usize = 4_000;

/// Where the built programs are, and how long each may run.
#[derive(Debug, Clone, Copy)]
pub struct Programs<'a> {
    pub dir: &'a Path,
    pub limit: Duration,
}

/// One project's live tests.
#[derive(Debug, PartialEq, Eq)]
struct LiveTests {
    /// The program's name: its crate's folder, with dashes, such as
    /// `jimhillr-www`.
    program: String,
    site: String,
}

/// What one program printed, and why it didn't finish, if it didn't.
struct Ran {
    output: String,
    stopped: Option<Stopped>,
}

enum Stopped {
    /// It never ran, so nothing is known about the site.
    NoStart(String),
    TimedOut(Duration),
}

/// The results of a project's `cargo` evals that run after a deploy, from
/// its live tests, and notes for the log. None when the project has no live
/// tests in Rust.
pub fn run(
    root: &Path,
    evals: &[Eval],
    ctx: &RunContext,
    programs: Option<Programs>,
) -> Result<(Vec<EvalResult>, Vec<String>)> {
    let project = &ctx.project;
    let evals: Vec<&Eval> = evals
        .iter()
        .filter(|e| matches!(e.kind, Kind::Cargo { .. }))
        .filter(|e| e.run_stage(Stage::Observe).is_some())
        .collect();
    let tests = live_tests(root, project)?;
    if evals.is_empty() || tests.is_empty() {
        return Ok((Vec::new(), Vec::new()));
    }
    let Some(programs) = programs else {
        let note = format!(
            "{project}: {} live test eval(s) not checked, no --live-tests",
            evals.len()
        );
        return Ok((Vec::new(), vec![note]));
    };
    let root = std::path::absolute(root)?;
    let mut cases = Vec::new();
    let mut late = None;
    let mut notes = Vec::new();
    for tests in tests {
        let program = programs.dir.join(&tests.program);
        let ran = start(&program, &tests.site, &root, programs.limit);
        cases.extend(parse_cargo_output(&ran.output));
        match ran.stopped {
            Some(Stopped::NoStart(why)) => {
                notes.push(format!("{project}: {} didn't start: {why}", tests.program));
            }
            Some(Stopped::TimedOut(limit)) => {
                let why = format!("not done after {} s", limit.as_secs());
                notes.push(format!("{project}: {}: {why}", tests.program));
                late = Some(why);
            }
            None => {}
        }
        if let Some(why) = failures(&ran.output) {
            notes.push(format!("{project}: {} said:\n{why}", tests.program));
        }
    }
    let results = evals
        .into_iter()
        .map(|eval| {
            let (status, note) = outcome(eval, &cases, late.as_deref());
            result(eval, ctx, eval.kind.name(), status, note)
        })
        .collect();
    Ok((results, notes))
}

/// A test that ran is judged as after a deploy. `late` says why a program was
/// stopped, which fails the tests it hadn't finished.
fn outcome(eval: &Eval, cases: &[TestCase], late: Option<&str>) -> (ResultStatus, String) {
    match late {
        Some(why) if !has_match(eval, Some(cases)) => (ResultStatus::Fail, why.to_string()),
        _ => judge(eval, Some(cases), "live test"),
    }
}

/// Whether `project` has live tests in Rust.
pub fn has_any(root: &Path, project: &str) -> Result<bool> {
    Ok(!live_tests(root, project)?.is_empty())
}

/// The live tests of `project`: each sub-project that deploys a site and
/// names the tests' folder.
fn live_tests(root: &Path, project: &str) -> Result<Vec<LiveTests>> {
    let sites = env_lines(root, project, "DEPLOY_URL")?;
    let folders = env_lines(root, project, "LIVE_TESTS_DIR")?;
    Ok(folders
        .iter()
        .filter_map(|(sub, folder)| {
            Some(LiveTests {
                program: program_name(&Path::new(project).join(sub).join(folder)),
                site: sites.get(sub)?.clone(),
            })
        })
        .collect())
}

/// `jimhillr/www_worker/../www` is `jimhillr-www`.
fn program_name(folder: &Path) -> String {
    let mut parts: Vec<String> = Vec::new();
    for part in folder.components() {
        match part {
            Component::Normal(name) => parts.push(name.to_string_lossy().into_owned()),
            Component::ParentDir => {
                parts.pop();
            }
            _ => {}
        }
    }
    parts.join("-")
}

/// Runs one program against `site`, reading the project files in `root`, and
/// stops it at `limit`.
fn start(program: &PathBuf, site: &str, root: &Path, limit: Duration) -> Ran {
    let not_started = |why: std::io::Error| Ran {
        output: String::new(),
        stopped: Some(Stopped::NoStart(why.to_string())),
    };
    let mut child = match Command::new(program)
        .args(["--ignored", THREADS])
        .env("BASE_URL", site)
        .env("REPO_ROOT", root)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .spawn()
    {
        Ok(child) => child,
        Err(why) => return not_started(why),
    };
    // Read as it runs: a full pipe would stop the program.
    let reader = child.stdout.take().map(|mut out| {
        std::thread::spawn(move || {
            let mut said = Vec::new();
            let _ = out.read_to_end(&mut said);
            String::from_utf8_lossy(&said).into_owned()
        })
    });
    let deadline = Instant::now() + limit;
    let mut stopped = None;
    loop {
        match child.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) if Instant::now() < deadline => {
                std::thread::sleep(Duration::from_millis(50));
            }
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                stopped = Some(Stopped::TimedOut(limit));
                break;
            }
        }
    }
    let output = reader.and_then(|r| r.join().ok()).unwrap_or_default();
    Ran { output, stopped }
}

/// What the failed tests said, cut to [`MAX_SAID`] characters.
fn failures(output: &str) -> Option<String> {
    let (_, why) = output.split_once("\nfailures:\n")?;
    let mut said: String = why.trim().chars().take(MAX_SAID).collect();
    if said.len() < why.trim().len() {
        said.push('…');
    }
    Some(said)
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::os::unix::fs::PermissionsExt;

    use anyhow::Context;
    use evals_model::parse_evals;

    use super::*;

    const EVALS: &str = r#"
prefix = "JIMH"

[[eval]]
id = "live-cards"
requirement = "JIMH-001"
stages = ["cd"]
kind = "cargo"
filter = "jimh_001_live"

[[eval]]
id = "live-links"
requirement = "JIMH-002"
stages = ["cd"]
kind = "cargo"
filter = "jimh_002_live"

[[eval]]
id = "unit"
requirement = "JIMH-001"
stages = ["ci"]
kind = "cargo"
filter = "jimh_001"
"#;

    /// A checkout whose `www_worker` deploys a site that `../www` tests, and
    /// a folder with that program: a script that runs `body`.
    fn repo(body: &str) -> Result<tempfile::TempDir> {
        let dir = tempfile::tempdir()?;
        let worker = dir.path().join("jimhillr/www_worker");
        fs::create_dir_all(&worker)?;
        fs::write(
            worker.join("mise.toml"),
            "[env]\nDEPLOY_URL = \"https://www.example\"\nLIVE_TESTS_DIR = \"../www\"\n",
        )?;
        let program = dir.path().join("programs/jimhillr-www");
        fs::create_dir_all(program.parent().context("a folder")?)?;
        fs::write(&program, format!("#!/bin/sh\n{body}\n"))?;
        fs::set_permissions(&program, fs::Permissions::from_mode(0o755))?;
        Ok(dir)
    }

    fn check(dir: &Path, limit: Duration) -> Result<(Vec<(String, ResultStatus)>, String)> {
        let file = parse_evals(EVALS).map_err(|e| anyhow::anyhow!("{e:?}"))?;
        let ctx = RunContext {
            project: "jimhillr".into(),
            stage: Stage::Observe,
            commit: "abc".into(),
            run: None,
            evidence: None,
            at: "2026-12-29T09:25:00Z".parse()?,
            partial: true,
            deploy_url: None,
            deployer: None,
            load_url: None,
            worker: None,
        };
        let programs = dir.join("programs");
        let programs = Programs {
            dir: &programs,
            limit,
        };
        let (results, notes) = run(dir, &file.evals, &ctx, Some(programs))?;
        for r in &results {
            // Never `cd`: nothing was deployed.
            assert_eq!((r.stage, r.kind.as_str()), (Stage::Observe, "cargo"));
        }
        let found = results.into_iter().map(|r| (r.eval, r.status)).collect();
        Ok((found, notes.join("\n")))
    }

    fn found(cards: ResultStatus, links: ResultStatus) -> Vec<(String, ResultStatus)> {
        vec![("live-cards".into(), cards), ("live-links".into(), links)]
    }

    #[test]
    fn the_live_tests_run_on_the_live_site_and_this_checkout() -> Result<()> {
        // The tests pass only when asked for the site and handed the files.
        let dir = repo(
            r#"[ "$1" = --ignored ] && [ "$BASE_URL" = https://www.example ] &&
[ -f "$REPO_ROOT/jimhillr/www_worker/mise.toml" ] && echo 'test jimh_001_live_cards ... ok'
echo 'test jimh_002_live_links_all_answer ... ok'"#,
        )?;
        let (results, notes) = check(dir.path(), TIME_LIMIT)?;
        assert_eq!(results, found(ResultStatus::Pass, ResultStatus::Pass));
        assert_eq!(notes, "");
        Ok(())
    }

    #[test]
    fn a_failed_test_fails_and_the_log_says_why() -> Result<()> {
        let dir = repo(
            "printf 'test jimh_001_live_cards ... FAILED\\ntest jimh_002_live_links ... ok\\n\
             \\nfailures:\\n\\n9 cards, not 10\\n'; exit 101",
        )?;
        let (results, notes) = check(dir.path(), TIME_LIMIT)?;
        assert_eq!(results, found(ResultStatus::Fail, ResultStatus::Pass));
        assert!(notes.contains("9 cards, not 10"), "{notes}");
        Ok(())
    }

    /// The program was built before a test was added, or isn't there.
    #[test]
    fn a_test_nobody_ran_never_passes() -> Result<()> {
        let dir = repo("echo 'test jimh_001_live_cards ... ok'")?;
        let (results, _) = check(dir.path(), TIME_LIMIT)?;
        assert_eq!(results, found(ResultStatus::Pass, ResultStatus::Error));

        fs::remove_file(dir.path().join("programs/jimhillr-www"))?;
        let (results, notes) = check(dir.path(), TIME_LIMIT)?;
        assert_eq!(results, found(ResultStatus::Error, ResultStatus::Error));
        assert!(notes.contains("jimhillr-www didn't start"), "{notes}");
        Ok(())
    }

    #[test]
    fn a_site_that_hangs_fails_what_was_not_done() -> Result<()> {
        let dir = repo("echo 'test jimh_001_live_cards ... ok'\nexec sleep 60")?;
        let (results, notes) = check(dir.path(), Duration::from_secs(1))?;
        assert_eq!(results, found(ResultStatus::Pass, ResultStatus::Fail));
        assert!(notes.contains("not done after 1 s"), "{notes}");
        Ok(())
    }

    #[test]
    fn a_program_is_named_after_its_folder() {
        for (folder, name) in [
            ("jimhillr/www_worker/../www", "jimhillr-www"),
            ("psy_ents/site/.", "psy_ents-site"),
        ] {
            assert_eq!(program_name(Path::new(folder)), name);
        }
    }

    #[test]
    fn a_long_failure_is_cut() {
        let long = format!(
            "test a ... FAILED\n\nfailures:\n{}",
            "é".repeat(MAX_SAID + 1)
        );
        let said = failures(&long).unwrap_or_default();
        assert_eq!(said.chars().count(), MAX_SAID + 1);
        assert!(said.ends_with('…'));
        assert_eq!(failures("test a ... ok\n"), None);
    }
}
