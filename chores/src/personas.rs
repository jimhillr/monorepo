//! `chores personas`: PER-001 to PER-005 over every app's `authz/flags.toml`
//! and `authz/personas.toml` ([`auth_sdk` decision 0007](../../auth_sdk/docs/decisions/0007-per-user-flags-and-personas.md)
//! item 4), in the audit. The rules live in `auth_sdk_authz::flags::decl`,
//! which an app's Worker runs on the same files when it loads them.
//!
//! PER-006 (every persona has an end-to-end test, item 8) comes with the
//! test personas, phase 3.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;
use std::process::Command;

use anyhow::{Context, Result, bail};
use auth_sdk_authz::Schema;
use auth_sdk_authz::flags::{Flags, Personas};
use auth_sdk_authz::levels::Levels;
use serde::Serialize;

#[derive(Debug, clap::Args)]
pub struct Args {
    /// Print JSON instead of text.
    #[arg(long)]
    pub json: bool,
}

/// One problem.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Finding {
    pub code: String,
    pub path: String,
    pub message: String,
}

/// Runs `chores personas`; `Ok(false)` when it found something.
///
/// # Errors
///
/// `git ls-files` failing or a tracked file that can't be read.
pub fn run(root: &Path, args: &Args) -> Result<bool> {
    let findings = check(root, &tracked(root)?)?;
    if args.json {
        println!("{}", serde_json::to_string_pretty(&findings)?);
    } else {
        for f in &findings {
            println!("error[{}] {}: {}", f.code, f.path, f.message);
        }
    }
    Ok(findings.is_empty())
}

/// Checks every product folder that has a `flags.toml` or `personas.toml`
/// under `authz/`, given the tracked files.
///
/// # Errors
///
/// A tracked file that can't be read.
pub fn check(root: &Path, files: &[String]) -> Result<Vec<Finding>> {
    let projects: BTreeSet<&str> = files
        .iter()
        .filter_map(|f| {
            f.strip_suffix("/authz/flags.toml")
                .or_else(|| f.strip_suffix("/authz/personas.toml"))
        })
        .collect();
    let mut findings = Vec::new();
    for project in projects {
        findings.extend(folder(&root.join(project).join("authz"), project)?);
    }
    Ok(findings)
}

fn folder(dir: &Path, project: &str) -> Result<Vec<Finding>> {
    let found = |rest: &str, e: auth_sdk_authz::Error| {
        let (code, message) = match e {
            auth_sdk_authz::Error::Levels { rule, message } => (rule, message),
            other => ("PER-001".to_owned(), other.to_string()),
        };
        Finding {
            code,
            path: format!("{project}/authz/{rest}"),
            message,
        }
    };
    let flags = match read(dir, "flags.toml")? {
        None => Flags::default(),
        Some(text) => match Flags::parse(&text) {
            Ok(flags) => flags,
            // The personas can't be checked against flags that don't parse.
            Err(e) => return Ok(vec![found("flags.toml", e)]),
        },
    };
    let Some(text) = read(dir, "personas.toml")? else {
        return Ok(Vec::new());
    };
    // A broken schema or levels file is `chores authz check`'s finding;
    // here it means no levels, so a persona naming one is PER-004.
    let levels = match (read(dir, "schema.zed")?, read(dir, "levels.toml")?) {
        (Some(schema), Some(levels)) => Schema::parse(&schema)
            .ok()
            .and_then(|schema| Levels::parse(&levels, &schema).ok()),
        _ => None,
    };
    Ok(Personas::parse(&text, &flags, levels.as_ref())
        .err()
        .map(|e| found("personas.toml", e))
        .into_iter()
        .collect())
}

fn read(dir: &Path, name: &str) -> Result<Option<String>> {
    let path = dir.join(name);
    if !path.exists() {
        return Ok(None);
    }
    fs::read_to_string(&path)
        .map(Some)
        .with_context(|| format!("reading {}", path.display()))
}

fn tracked(root: &Path) -> Result<Vec<String>> {
    let out = Command::new("git")
        .args([
            "ls-files",
            "--",
            "*authz/flags.toml",
            "*authz/personas.toml",
        ])
        .current_dir(root)
        .output()
        .context("running git ls-files")?;
    if !out.status.success() {
        bail!(
            "git ls-files failed: {}",
            String::from_utf8_lossy(&out.stderr)
        );
    }
    Ok(String::from_utf8_lossy(&out.stdout)
        .lines()
        .map(str::to_owned)
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write(root: &Path, project: &str, name: &str, text: &str) -> String {
        let dir = root.join(project).join("authz");
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join(name), text).unwrap();
        format!("{project}/authz/{name}")
    }

    const SCHEMA: &str = "definition user {}
        definition app { relation admin: user relation reviewer: user permission appoint = admin }";
    const LEVELS: &str =
        "[[level]]\nrelation = \"reviewer\"\nname = \"Reviewer\"\ndescription = \"Reads.\"";
    const FLAGS: &str = "[[flag]]\nkey = \"sponsor\"\ndescription = \"Sponsor buttons.\"";

    fn codes(root: &Path, files: &[String]) -> Vec<String> {
        check(root, files)
            .unwrap()
            .into_iter()
            .map(|f| f.code)
            .collect()
    }

    #[test]
    fn a_good_app_passes() {
        let root = tempfile::tempdir().unwrap();
        let root = root.path();
        write(root, "app", "schema.zed", SCHEMA);
        write(root, "app", "levels.toml", LEVELS);
        let files = [
            write(root, "app", "flags.toml", FLAGS),
            write(
                root,
                "app",
                "personas.toml",
                "[[persona]]\nkey = \"fan\"\nname = \"Fan\"\ndescription = \"d\"\n\
                 flags = { sponsor = \"on\" }\nlevel = \"reviewer\"",
            ),
        ];
        assert!(codes(root, &files).is_empty());
    }

    #[test]
    fn each_rule_is_reported_with_its_file() {
        let root = tempfile::tempdir().unwrap();
        let root = root.path();
        let persona = |extra: &str| {
            format!("[[persona]]\nkey = \"p\"\nname = \"P\"\ndescription = \"d\"\n{extra}")
        };
        let files = [
            write(
                root,
                "a",
                "flags.toml",
                "[[flag]]\nkey = \"Bad\"\ndescription = \"d\"",
            ),
            write(
                root,
                "b",
                "personas.toml",
                &persona("flags = { sponsor = \"on\" }"),
            ),
            write(root, "c", "personas.toml", &persona("level = \"reviewer\"")),
            write(root, "d", "personas.toml", &persona("sample = \"family\"")),
            write(root, "e", "personas.toml", "[[persona]]\nkey = \"p\""),
        ];
        assert_eq!(
            codes(root, &files),
            ["PER-001", "PER-003", "PER-004", "PER-005", "PER-002"]
        );
        let first = &check(root, &files).unwrap()[0];
        assert_eq!(first.path, "a/authz/flags.toml");
    }
}
