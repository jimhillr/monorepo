//! Everything the trial does outside its own process: programs it runs,
//! requests it sends, files and variables it reads.

use std::{process::Stdio, time::Duration};

use crate::Res;

#[expect(
    clippy::disallowed_types,
    reason = "the trial's job is running wrangler, curl and git; no input reaches a program's name"
)]
type Command = std::process::Command;

/// What one HTTP request came back with.
pub struct Answer {
    pub status: String,
    pub body: String,
}

#[expect(
    clippy::disallowed_methods,
    reason = "reads the run's own address and host, never a secret"
)]
pub fn variable(name: &str) -> Option<String> {
    std::env::var(name).ok()
}

#[expect(
    clippy::disallowed_methods,
    reason = "reads wrangler.toml and the output files wrangler wrote here"
)]
pub fn read(path: &str) -> Res<String> {
    std::fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))
}

#[expect(
    clippy::disallowed_methods,
    reason = "writes each version's wrangler config in the project folder"
)]
pub fn write(path: &str, text: &str) -> Res<()> {
    std::fs::write(path, text).map_err(|e| format!("{path}: {e}"))
}

/// Runs a program for at most `limit` and returns what it printed, or an
/// error with it. `output` is where wrangler writes its machine-readable results.
pub fn run(limit: Duration, program: &str, args: &[&str], output: Option<&str>) -> Res<String> {
    let seconds = limit.as_secs().max(1).to_string();
    let mut command = Command::new("timeout");
    command
        .args(["-k", "10", &seconds, program])
        .args(args)
        .stdin(Stdio::null());
    if let Some(path) = output {
        command.env("WRANGLER_OUTPUT_FILE_PATH", path);
    }
    let out = command.output().map_err(|e| format!("{program}: {e}"))?;
    let printed = String::from_utf8_lossy(&out.stdout).into_owned();
    if out.status.success() {
        return Ok(printed);
    }
    let shown = args.iter().take(2).copied().collect::<Vec<_>>().join(" ");
    Err(format!(
        "{program} {shown}: {}\n{printed}\n{}",
        out.status,
        String::from_utf8_lossy(&out.stderr)
    ))
}

/// One request, on a connection of its own. Never fails: a request that got
/// no answer has status 000.
pub fn get(url: &str, headers: &[String]) -> Answer {
    let mut args = vec!["-sS", "--max-time", "10", "-A", "jimhillr-deploy"];
    args.extend(["-w", "\n%{http_code}"]);
    for h in headers {
        args.extend(["-H", h]);
    }
    args.push(url);
    let text = run(Duration::from_secs(15), "curl", &args, None).unwrap_or_default();
    let (body, status) = text.rsplit_once('\n').unwrap_or(("", "000"));
    Answer {
        status: status.to_string(),
        body: body.to_string(),
    }
}
