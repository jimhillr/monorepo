//! The `evals` command (evals/cli), for the two steps that need it: the
//! daily check of everything live and of the rules on `main` (`evals observe`) and the verdicts pane
//! shows (`evals verdicts`). The rules stay in that project; this only
//! writes the files it reads out of the bare checkout and runs it.
//!
//! The one program is the static binary the image carries, built from the
//! same commit, run with fixed arguments and an empty environment, never
//! through a shell.

use std::path::{Component, Path, PathBuf};

use gix::ObjectId;
use gix::bstr::ByteSlice;
use operate_job_runner::run::MAX_EARLIER;
use operate_job_runner::step::NEWEST_COMMITS;

/// Where the image keeps it (`Dockerfile`).
pub const PROGRAM: &str = "/evals";

/// Where the image keeps the sites' built Rust live tests (`Dockerfile`),
/// which `evals observe` runs.
const LIVE_TESTS: &str = "/live-tests";

const EARLIER: &str = "earlier.jsonl";
const OBSERVED: &str = "observed.jsonl";
const LOG: &str = "log";

/// The live checks: the results file, with `earlier` runs' last days kept,
/// and what the command printed.
///
/// # Errors
///
/// When the files can't be written or `evals observe` fails, which it does
/// when not one check passed. A site that fails its evals is a result, not
/// an error.
#[expect(
    clippy::disallowed_methods,
    reason = "reads what the step wrote in the run's own folder under /tmp/runs"
)]
pub fn observe(
    repo: &gix::Repository,
    id: ObjectId,
    earlier: Option<&str>,
    dir: &Path,
    program: &Path,
) -> Result<(String, String), String> {
    let root = dir.join("main");
    write_out(repo, id, &root, |path| {
        is_eval_file(path) || is_rule_file(path) || is_live_test_file(path)
    })?;
    write_log(repo, id, &dir.join(LOG))?;
    write(&dir.join(EARLIER), earlier.unwrap_or_default().as_bytes())?;
    let commit = id.to_string();
    let args = [
        "observe",
        "--root",
        "main",
        "--commit",
        &commit,
        "--earlier",
        EARLIER,
        "--log",
        LOG,
        "--live-tests",
        LIVE_TESTS,
        "--out",
        OBSERVED,
    ];
    let said = run(program, &args, dir)?;
    let made = std::fs::read_to_string(dir.join(OBSERVED))
        .map_err(|e| format!("reading {OBSERVED}: {e}"))?;
    if made.len() > MAX_EARLIER {
        return Err(format!(
            "the results are {} bytes, over the {MAX_EARLIER} the next run can read",
            made.len()
        ));
    }
    Ok((made, said))
}

/// `evals verdicts --json` for the requirements in `main` (a checkout and
/// its commit), the stored `results` and the live checks in `observed`.
///
/// # Errors
///
/// When the files can't be written or the command fails.
pub fn verdicts(
    (main, id): (&gix::Repository, ObjectId),
    results: &[(String, String)],
    observed: &str,
    dir: &Path,
    program: &Path,
) -> Result<String, String> {
    write_out(main, id, &dir.join("main"), is_eval_file)?;
    for (path, text) in results {
        write(&inside(&dir.join("branch"), path)?, text.as_bytes())?;
    }
    write(&dir.join(OBSERVED), observed.as_bytes())?;
    let args = [
        "verdicts",
        "--root",
        "main",
        "--dir",
        "branch",
        "--observed",
        OBSERVED,
        "--json",
    ];
    run(program, &args, dir)
}

/// The files `evals` reads from `main`: each project's requirements, evals
/// and live addresses, the thresholds, and the settings Jim checks.
fn is_eval_file(path: &str) -> bool {
    let parts: Vec<&str> = path.split('/').collect();
    matches!(
        parts.as_slice(),
        [_, "evals.toml" | "mise.toml"]
            | [_, _, "mise.toml"]
            | [_, "docs", "requirements.md"]
            | [_, "docs", "requirements", _]
            | ["evals", "verdicts.toml"]
            | ["standards", "settings.toml" | "settings-checks.jsonl"]
    )
}

/// The files the rules read (`evals/cli/src/rules/`): every Worker's settings,
/// the backup inventory and the infra stacks.
fn is_rule_file(path: &str) -> bool {
    path == "reliability/docs/backups/inventory.md"
        || path.starts_with("infra/src/stacks/")
        || path.ends_with("/wrangler.toml")
}

/// The files the live tests read: what each product says about itself, which
/// www.jimhillr.com must show (`jimhillr/www/src/catalog.rs`), and the books
/// on the Psy-Ents site in every edition (`psy_ents/site/src/books.rs`), whose
/// picture packs are small Git LFS pointers here.
fn is_live_test_file(path: &str) -> bool {
    let parts: Vec<&str> = path.split('/').collect();
    matches!(
        parts.as_slice(),
        [_, "docs", "project.toml" | "public.toml"]
            | ["sponsor", "apps.toml"]
            | ["psy_ents", "site", "books.toml"]
            | ["psy_ents", "site", "books", _, _]
            | ["psy_ents", _, "manuscripts", _]
    )
}

/// Writes `main`'s newest commits under `dir`, each as git keeps it, in a file
/// named by its id. The gate lands one commit at a time, so the first parents
/// are all of them; the walk ends where the shallow checkout does.
fn write_log(repo: &gix::Repository, id: ObjectId, dir: &Path) -> Result<(), String> {
    let mut next = Some(id);
    for _ in 0..NEWEST_COMMITS {
        let Some(commit) = next.and_then(|id| repo.find_commit(id).ok()) else {
            break;
        };
        write(&dir.join(commit.id.to_string()), &commit.data)?;
        next = commit.parent_ids().next().map(gix::Id::detach);
    }
    Ok(())
}

/// Writes the commit's files that `wanted` picks under `dir`. Regular files
/// only: a symlink is a blob too, and never followed.
fn write_out(
    repo: &gix::Repository,
    id: ObjectId,
    dir: &Path,
    wanted: fn(&str) -> bool,
) -> Result<(), String> {
    let files = repo
        .find_commit(id)
        .map_err(|e| format!("reading {id}: {e}"))?
        .tree()
        .map_err(|e| format!("reading {id}'s files: {e}"))?
        .traverse()
        .breadthfirst
        .files()
        .map_err(|e| format!("listing {id}'s files: {e}"))?;
    let mut wrote = 0;
    for file in files.into_iter().filter(|f| f.mode.is_blob()) {
        let path = file.filepath.to_str_lossy().into_owned();
        if !wanted(&path) {
            continue;
        }
        let blob = repo
            .find_blob(file.oid)
            .map_err(|e| format!("reading {path}: {e}"))?;
        write(&inside(dir, &path)?, &blob.data)?;
        wrote += 1;
    }
    if wrote == 0 {
        return Err(format!("{id} has no evals"));
    }
    Ok(())
}

/// `path` under `dir`: git allows no `..` in a tree, and this refuses one
/// anyway.
fn inside(dir: &Path, path: &str) -> Result<PathBuf, String> {
    let path = Path::new(path);
    if path.components().all(|c| matches!(c, Component::Normal(_))) {
        Ok(dir.join(path))
    } else {
        Err(format!("{} is not a plain path", path.display()))
    }
}

#[expect(
    clippy::disallowed_methods,
    reason = "writes into the run's own folder under /tmp/runs"
)]
fn write(path: &Path, data: &[u8]) -> Result<(), String> {
    let failed = |e: std::io::Error| format!("writing {}: {e}", path.display());
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(failed)?;
    }
    std::fs::write(path, data).map_err(failed)
}

/// What the command printed, when it exits 0.
#[expect(
    clippy::disallowed_types,
    reason = "runs the image's own evals binary, fixed arguments, over the run's folder"
)]
fn run(program: &Path, args: &[&str], dir: &Path) -> Result<String, String> {
    let out = std::process::Command::new(program)
        .args(args)
        .env_clear()
        .current_dir(dir)
        .output()
        .map_err(|e| format!("starting {}: {e}", program.display()))?;
    let said = String::from_utf8_lossy(&out.stdout).into_owned();
    if !out.status.success() {
        let why = String::from_utf8_lossy(&out.stderr);
        return Err(format!(
            "evals {}: {}\n{said}{}",
            args[0],
            out.status,
            why.trim()
        ));
    }
    Ok(said)
}

#[cfg(test)]
mod tests;
