//! Everything the trial does outside its own process: the programs it runs
//! and the files it reads.

use std::{process::Stdio, time::Duration};

use crate::Res;

#[expect(
    clippy::disallowed_types,
    reason = "the trial's job is running wrangler; no input reaches a program's name"
)]
type Command = std::process::Command;

#[expect(clippy::disallowed_methods, reason = "reads its own wrangler.toml")]
pub fn read(path: &str) -> Res<String> {
    std::fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))
}

#[expect(
    clippy::disallowed_methods,
    reason = "the size of the export wrangler wrote here"
)]
pub fn megabytes(path: &str) -> Res<u64> {
    let meta = std::fs::metadata(path).map_err(|e| format!("{path}: {e}"))?;
    Ok(meta.len() / 1_000_000)
}

/// Runs a program for at most `limit` and returns what it printed, or an
/// error with it. What it prints is never echoed on success: an export
/// prints a link anyone could download it from.
pub fn run(limit: Duration, program: &str, args: &[&str]) -> Res<String> {
    let seconds = limit.as_secs().max(1).to_string();
    let out = Command::new("timeout")
        .args(["-k", "10", &seconds, program])
        .args(args)
        .stdin(Stdio::null())
        .output()
        .map_err(|e| format!("{program}: {e}"))?;
    let printed = String::from_utf8_lossy(&out.stdout).into_owned();
    if out.status.success() {
        return Ok(printed);
    }
    let shown = args.iter().take(3).copied().collect::<Vec<_>>().join(" ");
    Err(format!(
        "{program} {shown}: {}\n{printed}\n{}",
        out.status,
        String::from_utf8_lossy(&out.stderr)
    ))
}
