//! `chores pqc-deps`: PQC-101 to PQC-106, the Rust Foundation's
//! post-quantum dependency checks, read from every tracked `Cargo.lock`.
//!
//! The Rust Foundation's "Rust, Post-Quantum Cryptography, and You"
//! (2026-12-04, athenaeum/resources/security/rust-post-quantum-cryptography.md)
//! gives `cargo tree | grep` one-liners for crates that may leave a build
//! without post-quantum key exchange. `cargo tree` needs every crate's
//! manifest (a network fetch in a fresh clone), so this reads the
//! lockfiles instead: a lockfile names each package's version and the
//! dependencies the workspace actually enabled, which is enough for the
//! version floors and for "who pulls in `ring`". The rules and their
//! reasons are in risk/docs/rust-post-quantum.md; security rule 6 points
//! there.
//!
//! Warnings only for now: the audit prints them and never fails on them,
//! until risk/docs/issues/rustls-off-ring.md moves every project off
//! `ring`. `--strict` exits 1 on any finding.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::Path;
use std::process::Command;

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

#[derive(Debug, clap::Args)]
pub struct Args {
    /// Print JSON instead of text.
    #[arg(long)]
    pub json: bool,
    /// Exit 1 when there is any finding.
    #[arg(long)]
    pub strict: bool,
    /// Check only these lockfiles (paths from the repo root) instead of
    /// every tracked `Cargo.lock`.
    pub lockfiles: Vec<String>,
}

/// One problem in one lockfile.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Finding {
    pub code: &'static str,
    pub lockfile: String,
    pub package: String,
    pub message: String,
}

#[derive(Debug, Deserialize)]
struct Lock {
    #[serde(default)]
    package: Vec<Package>,
}

#[derive(Debug, Deserialize)]
struct Package {
    name: String,
    version: String,
    #[serde(default)]
    dependencies: Vec<String>,
}

/// The lowest versions the Rust Foundation recommends.
const RUSTLS_MIN: [u64; 3] = [0, 23, 48];
const UREQ_MIN: [u64; 3] = [3, 6, 0];
const OPENSSL_SYS_MIN: [u64; 3] = [0, 9, 110];

/// What to do about a crate that depends on `ring`, by its name.
fn ring_advice(name: &str) -> &'static str {
    match name {
        "quinn" | "quinn-proto" => {
            "turn off its default `ring` feature and enable `rustls-aws-lc-rs`"
        }
        "rcgen" => {
            "use its `aws_lc_rs` feature (`aws_lc_rs_unstable` for ML-DSA) instead of `ring`"
        }
        "jsonwebtoken" => {
            "use its `aws_lc_rs` feature instead of `rust_crypto`/`ring` where the version has one"
        }
        "ureq" => "update to ureq 3.6.0 or later, which defaults to aws-lc-rs",
        "reqwest" => "use reqwest 0.13 with its default rustls (aws-lc-rs) backend",
        _ => "move to a library with post-quantum support, or record why it can't",
    }
}

fn parse_version(v: &str) -> Option<[u64; 3]> {
    let core = v.split(['-', '+']).next()?;
    let mut parts = core.split('.').map(str::parse::<u64>);
    Some([
        parts.next()?.ok()?,
        parts.next()?.ok()?,
        parts.next()?.ok()?,
    ])
}

fn below(v: &str, min: [u64; 3]) -> bool {
    parse_version(v).is_some_and(|v| v < min)
}

fn fmt_min(min: [u64; 3]) -> String {
    format!("{}.{}.{}", min[0], min[1], min[2])
}

/// The name of a dependency entry (`"ring 0.17.8 (registry+...)"` is `ring`).
fn dep_name(entry: &str) -> &str {
    entry.split(' ').next().unwrap_or(entry)
}

/// Check one lockfile's text.
pub fn check_lock(lockfile: &str, text: &str) -> Result<Vec<Finding>> {
    let lock: Lock = toml::from_str(text).with_context(|| format!("reading {lockfile}"))?;
    let mut out = Vec::new();
    let mut push = |code, package: &Package, message: String| {
        out.push(Finding {
            code,
            lockfile: lockfile.to_string(),
            package: format!("{} {}", package.name, package.version),
            message,
        });
    };
    let has_ring = lock.package.iter().any(|p| p.name == "ring");
    let mut ring_dependent = false;
    for p in &lock.package {
        let uses_ring = p.dependencies.iter().any(|d| dep_name(d) == "ring");
        match p.name.as_str() {
            "rustls" => {
                if below(&p.version, RUSTLS_MIN) {
                    push(
                        "PQC-101",
                        p,
                        format!(
                            "rustls older than {}: update so it always prefers post-quantum key exchange",
                            fmt_min(RUSTLS_MIN)
                        ),
                    );
                }
                if uses_ring {
                    push(
                        "PQC-102",
                        p,
                        "rustls with the `ring` provider, which has no post-quantum key exchange: use `aws-lc-rs`".into(),
                    );
                }
            }
            "ureq" if below(&p.version, UREQ_MIN) => push(
                "PQC-104",
                p,
                format!(
                    "ureq older than {}: update so it defaults to aws-lc-rs",
                    fmt_min(UREQ_MIN)
                ),
            ),
            "openssl-sys" if below(&p.version, OPENSSL_SYS_MIN) => push(
                "PQC-105",
                p,
                format!(
                    "openssl-sys older than {}: update it and build against OpenSSL 3.5 or later",
                    fmt_min(OPENSSL_SYS_MIN)
                ),
            ),
            "native-tls" => push(
                "PQC-106",
                p,
                "native-tls: post-quantum only with OpenSSL 3.5+ and never on macOS; prefer rustls on aws-lc-rs".into(),
            ),
            _ => {}
        }
        ring_dependent |= uses_ring;
        // rustls-webpki follows rustls's provider features, so PQC-102 covers it.
        if uses_ring && p.name != "rustls" && p.name != "rustls-webpki" {
            push(
                "PQC-103",
                p,
                format!("depends on `ring`: {}", ring_advice(&p.name)),
            );
        }
    }
    if has_ring && !ring_dependent {
        // `ring` with no dependent in the lockfile is a workspace member's
        // own direct dependency.
        if let Some(p) = lock.package.iter().find(|p| p.name == "ring") {
            push(
                "PQC-103",
                p,
                "`ring` is a direct dependency: move to a library with post-quantum support".into(),
            );
        }
    }
    Ok(out)
}

fn tracked_lockfiles(root: &Path) -> Result<Vec<String>> {
    let out = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(["ls-files", "--", "Cargo.lock", "*/Cargo.lock"])
        .output()
        .context("running git ls-files")?;
    anyhow::ensure!(
        out.status.success(),
        "git ls-files failed: {}",
        String::from_utf8_lossy(&out.stderr).trim()
    );
    Ok(String::from_utf8_lossy(&out.stdout)
        .lines()
        .filter(|l| !l.is_empty())
        .map(ToString::to_string)
        .collect())
}

/// Check the lockfiles named in `args`, or every tracked one.
pub fn check(root: &Path, args: &Args) -> Result<Vec<Finding>> {
    let files = if args.lockfiles.is_empty() {
        tracked_lockfiles(root)?
    } else {
        args.lockfiles.clone()
    };
    let mut all = Vec::new();
    for f in files {
        let text =
            std::fs::read_to_string(root.join(&f)).with_context(|| format!("reading {f}"))?;
        all.extend(check_lock(&f, &text)?);
    }
    Ok(all)
}

/// Text for the audit log, grouped by lockfile.
pub fn render(findings: &[Finding]) -> String {
    let mut s = String::new();
    if findings.is_empty() {
        s.push_str("PQC-1xx: no post-quantum dependency findings\n");
        return s;
    }
    let mut by_file: BTreeMap<&str, Vec<&Finding>> = BTreeMap::new();
    for f in findings {
        by_file.entry(&f.lockfile).or_default().push(f);
    }
    for (file, list) in by_file {
        let _ = writeln!(s, "{file}");
        for f in list {
            let _ = writeln!(s, "  warning: {} {}: {}", f.code, f.package, f.message);
        }
    }
    let _ = writeln!(
        s,
        "{} post-quantum dependency finding(s); see risk/docs/rust-post-quantum.md",
        findings.len()
    );
    s
}

/// Run the command; `Ok(false)` means `--strict` and there were findings.
pub fn run(root: &Path, args: &Args) -> Result<bool> {
    let findings = check(root, args)?;
    if args.json {
        println!("{}", serde_json::to_string_pretty(&findings)?);
    } else {
        print!("{}", render(&findings));
    }
    Ok(!args.strict || findings.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn codes(text: &str) -> Vec<(&'static str, String)> {
        check_lock("x/Cargo.lock", text)
            .unwrap_or_default()
            .into_iter()
            .map(|f| (f.code, f.package))
            .collect()
    }

    #[test]
    fn old_rustls_on_ring_is_two_findings() {
        let lock = r#"
version = 4
[[package]]
name = "rustls"
version = "0.23.47"
dependencies = ["ring", "rustls-pki-types"]
[[package]]
name = "ring"
version = "0.17.14"
"#;
        assert_eq!(
            codes(lock),
            vec![
                ("PQC-101", "rustls 0.23.47".to_string()),
                ("PQC-102", "rustls 0.23.47".to_string()),
            ]
        );
    }

    #[test]
    fn current_rustls_on_aws_lc_rs_is_clean() {
        let lock = r#"
version = 4
[[package]]
name = "rustls"
version = "0.23.48"
dependencies = ["aws-lc-rs 1.15.0", "rustls-pki-types"]
[[package]]
name = "ureq"
version = "3.6.0"
[[package]]
name = "openssl-sys"
version = "0.9.110"
"#;
        assert_eq!(codes(lock), Vec::new());
    }

    #[test]
    fn other_ring_users_and_old_versions() {
        let lock = r#"
version = 4
[[package]]
name = "quinn-proto"
version = "0.11.9"
dependencies = ["ring 0.17.14 (registry+https://github.com/rust-lang/crates.io-index)"]
[[package]]
name = "ring"
version = "0.17.14"
[[package]]
name = "ureq"
version = "2.12.1"
[[package]]
name = "openssl-sys"
version = "0.9.109"
[[package]]
name = "native-tls"
version = "0.2.14"
"#;
        let got: Vec<_> = codes(lock).into_iter().map(|(c, _)| c).collect();
        assert_eq!(got, vec!["PQC-103", "PQC-104", "PQC-105", "PQC-106"]);
    }

    #[test]
    fn direct_ring_dependency_is_reported() {
        let lock = r#"
version = 4
[[package]]
name = "ring"
version = "0.17.14"
"#;
        assert_eq!(codes(lock), vec![("PQC-103", "ring 0.17.14".to_string())]);
    }

    #[test]
    fn version_parsing() {
        assert!(below("0.23.9", RUSTLS_MIN));
        assert!(below("0.21.12", RUSTLS_MIN));
        assert!(!below("0.24.0-alpha.1", RUSTLS_MIN));
        assert!(!below("0.23.48", RUSTLS_MIN));
    }
}
