//! Runs Kani: the pinned install, and one crate's proofs read from its
//! JSON report.

use std::path::Path;
use std::process::Command;

use anyhow::{Context, Result, bail, ensure};
use serde::Deserialize;

/// The Kani release every run uses (FV-006). It brings its own nightly.
/// Bump it by PR, with a green run of every harness.
pub const VERSION: &str = "0.68.0";

/// FV-005: the most time one harness gets.
pub const TIME_BOX: &str = "2m";

/// One harness's result.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Proof {
    pub harness: String,
    pub proven: bool,
    pub millis: u64,
}

#[derive(Deserialize)]
struct Report {
    verification_results: Results,
}

#[derive(Deserialize)]
struct Results {
    results: Vec<HarnessResult>,
}

#[derive(Deserialize)]
struct HarnessResult {
    harness_id: String,
    status: String,
    duration_ms: u64,
}

/// Reads the file `cargo kani --export-json` writes.
pub fn parse(json: &str) -> Result<Vec<Proof>> {
    let report: Report = serde_json::from_str(json).context("reading Kani's JSON report")?;
    Ok(report
        .verification_results
        .results
        .into_iter()
        .map(|r| Proof {
            harness: r.harness_id,
            proven: r.status == "Success",
            millis: r.duration_ms,
        })
        .collect())
}

/// The version in `cargo kani --version`, such as
/// `Kani Rust Verifier 0.68.0 (cargo plugin)`.
pub fn version_in(text: &str) -> Option<&str> {
    text.lines()
        .find_map(|l| l.strip_prefix("Kani Rust Verifier "))?
        .split_whitespace()
        .next()
}

fn installed() -> Option<String> {
    let out = Command::new("cargo")
        .args(["kani", "--version"])
        .output()
        .ok()?;
    version_in(&String::from_utf8_lossy(&out.stdout)).map(str::to_string)
}

pub fn check_version() -> Result<()> {
    match installed() {
        Some(v) if v == VERSION => Ok(()),
        Some(v) => bail!("Kani {v} is installed, not {VERSION}: run `chores verify setup`"),
        None => bail!("Kani isn't installed: run `chores verify setup`"),
    }
}

fn cargo(args: &[&str]) -> Result<()> {
    let status = Command::new("cargo")
        .args(args)
        .status()
        .with_context(|| format!("running cargo {}", args.join(" ")))?;
    ensure!(status.success(), "cargo {} failed", args.join(" "));
    Ok(())
}

pub fn setup() -> Result<()> {
    if check_version().is_ok() {
        println!("Kani {VERSION} is installed.");
        return Ok(());
    }
    cargo(&[
        "install",
        "--locked",
        "--force",
        "kani-verifier",
        "--version",
        VERSION,
    ])?;
    cargo(&["kani", "setup"])?;
    check_version()
}

/// Proves every harness of one crate, one at a time: several at once run
/// CBMC out of memory. A failed proof is in the result; an error means Kani
/// couldn't say (the crate didn't build, say).
pub fn prove(root: &Path, path: &str) -> Result<Vec<Proof>> {
    let json = std::env::temp_dir().join(format!("chores-kani-{}.json", std::process::id()));
    // A crate that doesn't build writes no report: never read the last one.
    remove(&json)?;
    let status = Command::new("cargo")
        .current_dir(root)
        .args(["kani", "--manifest-path"])
        .arg(format!("{path}/Cargo.toml"))
        .args(["-Z", "unstable-options", "--output-format", "terse"])
        .args(["--harness-timeout", TIME_BOX, "--export-json"])
        .arg(&json)
        .status()
        .context("running cargo kani")?;
    let text = std::fs::read_to_string(&json)
        .with_context(|| format!("cargo kani wrote no report ({status}); see its output above"))?;
    remove(&json)?;
    let proofs = parse(&text)?;
    ensure!(
        status.success() || proofs.iter().any(|p| !p.proven),
        "cargo kani failed ({status}) with no failed proof; see its output above"
    );
    Ok(proofs)
}

fn remove(path: &Path) -> Result<()> {
    match std::fs::remove_file(path) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => {
            Err(e).with_context(|| format!("removing {}", path.display()))
        }
        _ => Ok(()),
    }
}
