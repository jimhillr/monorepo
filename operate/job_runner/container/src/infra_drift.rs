//! The infra drift step: writes one stack's committed `OpenTofu` code out of
//! the bare checkout, puts its state beside it and runs a refresh-only plan,
//! What counts as
//! drift is `infra/plan_rules`, the same code the `infra` CLI runs.
//!
//! The one program is the static `OpenTofu` binary the image carries, run with
//! fixed arguments and only the environment the ask lists. It fetches the
//! providers itself, each checked against the hashes in the stack's
//! committed lock file. The state on disk is the ciphertext `OpenTofu` wrote,
//! and so is the saved plan. The readable plan holds live settings, so it
//! stays in memory and the log says only names.

use std::fmt::Write as _;
use std::path::Path;

use gix::ObjectId;
use operate_job_runner::infra_drift::DRIFTED;
use operate_job_runner::run::ContainerAsk;
use operate_job_runner::tofu::{STACK, Stack, TofuAsk};
use plan_rules::{hidden, rulesets, summary};
use serde_json::Value;

/// Where the image keeps `OpenTofu` (`Dockerfile`).
pub const PROGRAM: &str = "/tofu";

const CODE: &str = "main.tf.json";
const LOCK: &str = ".terraform.lock.hcl";
const STATE: &str = "state.tfstate";
const PLAN: &str = "drift.tfplan";
/// Reads the state from the file beside the code instead of the state
/// Worker, which the Container can't sign in to.
const BACKEND: &str = "backend_override.tf.json";

/// What a check found.
#[derive(Debug, PartialEq)]
pub struct Said {
    /// 0 for no drift, [`DRIFTED`] for drift.
    pub exit_code: i32,
    pub log: String,
    /// The addresses of the resources that differ.
    pub found: Vec<String>,
}

/// Checks the stack `ask` names, with its files under `dir`.
///
/// # Errors
///
/// When the check couldn't finish: the commit has no such stack, or `OpenTofu`
/// can't be run or fails. That is never "no drift".
pub fn run(
    repo: &gix::Repository,
    id: ObjectId,
    ask: &ContainerAsk,
    dir: &Path,
    program: &Path,
) -> Result<Said, String> {
    let name = ask.inputs.get(STACK).map_or("", String::as_str);
    let stack = Stack::named(name).ok_or("the ask names no stack")?;
    let with = ask.tofu.as_ref().ok_or("the ask has no state")?;
    let code = write_out(repo, id, stack, with, dir)?;
    let tofu = |args: &[&str]| tofu(program, args, with, dir);

    let (exit, _) = tofu(&["init", "-no-color", "-input=false", "-lockfile=readonly"])?;
    if exit != 0 {
        return Err(format!("tofu init: exit {exit}"));
    }
    let out = format!("-out={PLAN}");
    let (exit, _) = tofu(&[
        "plan",
        "-no-color",
        "-input=false",
        "-refresh-only",
        "-lock=false",
        "-detailed-exitcode",
        &out,
    ])?;
    let mut said = Said {
        exit_code: 0,
        log: format!("infra-drift: {name}\n"),
        found: Vec::new(),
    };
    match exit {
        0 => said
            .log
            .push_str("no live setting differs from the state\n"),
        DRIFTED => {
            let (exit, json) = tofu(&["show", "-json", PLAN])?;
            if exit != 0 {
                return Err(format!("tofu show: exit {exit}"));
            }
            let plan: Value =
                serde_json::from_slice(&json).map_err(|_| "tofu show didn't print a plan")?;
            read(&plan, &mut said)?;
        }
        other => return Err(format!("tofu plan: exit {other}")),
    }
    if let Some(live) = &with.rulesets {
        edited(&code, live, &with.written_at, &mut said)?;
    }
    if with.private_reporting == Some(false) {
        said.log.push_str(
            "private vulnerability reporting is off: nobody can report a hole privately\n",
        );
        said.exit_code = DRIFTED;
        said.found
            .push("private vulnerability reporting is off".to_string());
    }
    Ok(said)
}

/// What a plan with differences means.
fn read(plan: &Value, said: &mut Said) -> Result<(), String> {
    let lines = summary::drift_lines(plan).map_err(|e| e.to_string())?;
    for line in lines {
        let _ = writeln!(said.log, "{line}");
    }
    if hidden::only_unread_drift(plan) {
        said.log.push_str(
            "not drift: the differences are settings the vendor doesn't show \
             the read credential, or ones it writes itself\n",
        );
        return Ok(());
    }
    said.exit_code = DRIFTED;
    said.found = hidden::resource_drift(plan)
        .filter(|drift| !hidden::unread_drift(drift))
        .filter_map(|drift| drift["address"].as_str().map(String::from))
        .collect();
    if said.found.is_empty() {
        // Only an output differs, or OpenTofu listed nothing.
        said.found.push("an output".to_string());
    }
    Ok(())
}

/// A refresh can't show a bypass someone added to a ruleset by hand, so any
/// edit after the last apply counts.
fn edited(
    code: &Value,
    live: &[operate_job_runner::tofu::Ruleset],
    applied: &str,
    said: &mut Said,
) -> Result<(), String> {
    let live: Vec<rulesets::Ruleset> = live
        .iter()
        .map(|r| rulesets::Ruleset {
            name: r.name.clone(),
            updated_at: r.updated_at.clone(),
        })
        .collect();
    let edited = rulesets::edited_since(code, &live, applied)
        .map_err(|e| format!("can't tell whether a ruleset was edited: {e}"))?;
    if let Some(name) = edited {
        let _ = writeln!(
            said.log,
            "the ruleset {name:?} was edited after the last apply, outside the code"
        );
        said.exit_code = DRIFTED;
        said.found.push(format!("the ruleset {name}"));
    }
    Ok(())
}

/// One `OpenTofu` command in `dir`: its exit code and what it printed on
/// stdout. A failure's stderr goes into the error; it is cut from nothing
/// here, because every answer's log has the ask's secrets cut out.
#[expect(
    clippy::disallowed_types,
    reason = "runs the image's own OpenTofu binary, fixed arguments, over the run's folder"
)]
fn tofu(
    program: &Path,
    args: &[&str],
    with: &TofuAsk,
    dir: &Path,
) -> Result<(i32, Vec<u8>), String> {
    let out = std::process::Command::new(program)
        .args(args)
        .env_clear()
        .envs(&with.env)
        .env("TF_IN_AUTOMATION", "1")
        .env("TF_INPUT", "0")
        .env("HOME", dir)
        .current_dir(dir)
        .output()
        .map_err(|e| format!("starting {}: {e}", program.display()))?;
    let code = out.status.code().ok_or("OpenTofu was killed")?;
    if code != 0 && code != DRIFTED {
        let why = String::from_utf8_lossy(&out.stderr);
        return Err(format!("tofu {}: exit {code}\n{}", args[0], why.trim()));
    }
    Ok((code, out.stdout))
}

/// Writes the stack's code and lock file, its state and the backend that
/// reads it under `dir`, and answers the code.
#[expect(
    clippy::disallowed_methods,
    reason = "writes the stack into the run's own folder under /tmp/runs"
)]
fn write_out(
    repo: &gix::Repository,
    id: ObjectId,
    stack: Stack,
    with: &TofuAsk,
    dir: &Path,
) -> Result<Value, String> {
    let tree = repo
        .find_commit(id)
        .map_err(|e| format!("reading {id}: {e}"))?
        .tree()
        .map_err(|e| format!("reading {id}'s files: {e}"))?;
    let blob = |file: &str| {
        let path = format!("infra/out/{}/{file}", stack.name());
        let object = tree
            .lookup_entry_by_path(&path)
            .map_err(|e| format!("reading {path}: {e}"))?
            .filter(|entry| entry.mode().is_blob())
            .ok_or_else(|| format!("{id} has no {path}"))?
            .object()
            .map_err(|e| format!("reading {path}: {e}"))?;
        Ok::<_, String>(object.data.clone())
    };
    let (code, lock) = (blob(CODE)?, blob(LOCK)?);
    let backend = serde_json::json!({
        "terraform": { "backend": { "local": { "path": STATE } } }
    });
    std::fs::create_dir_all(dir).map_err(|e| format!("making a folder: {e}"))?;
    for (file, data) in [
        (CODE, code.as_slice()),
        (LOCK, lock.as_slice()),
        (STATE, with.state.as_bytes()),
        (BACKEND, backend.to_string().as_bytes()),
    ] {
        std::fs::write(dir.join(file), data).map_err(|e| format!("writing {file}: {e}"))?;
    }
    serde_json::from_slice(&code).map_err(|_| format!("{CODE} isn't JSON"))
}

#[cfg(test)]
mod tests;
