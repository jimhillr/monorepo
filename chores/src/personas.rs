//! `chores personas`: PER-001 to PER-005 over every app's `authz/flags.toml`
//! and `authz/personas.toml` ([`auth_sdk` decision 0007](../../auth_sdk/docs/decisions/0007-per-user-flags-and-personas.md)
//! item 4), in the audit. The rules live in `auth_sdk_authz::flags::decl`,
//! which an app's Worker runs on the same files when it loads them.
//!
//! PER-006 (item 8): every declared persona has at least one end-to-end
//! test that runs the app as it, found by its `@persona:<key>` tag in a
//! tracked `.rs`, `.ts` or `.js` file of the same top-level project (the
//! Playwright fixture and the Rust helper are in
//! `auth_sdk/token_check`'s `test-identities` feature).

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
    let findings = check(root, &tracked(root)?, &test_files(root)?)?;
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
/// under `authz/`, given the tracked files and the tracked test sources
/// (`.rs`, `.ts`, `.js`) where PER-006 looks for each persona's tag.
///
/// # Errors
///
/// A tracked file that can't be read.
pub fn check(root: &Path, files: &[String], tests: &[String]) -> Result<Vec<Finding>> {
    let projects: BTreeSet<&str> = files
        .iter()
        .filter_map(|f| {
            f.strip_suffix("/authz/flags.toml")
                .or_else(|| f.strip_suffix("/authz/personas.toml"))
        })
        .collect();
    let mut findings = Vec::new();
    for project in projects {
        findings.extend(folder(
            &root.join(project).join("authz"),
            project,
            root,
            tests,
        )?);
    }
    Ok(findings)
}

fn folder(dir: &Path, project: &str, root: &Path, tests: &[String]) -> Result<Vec<Finding>> {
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
    let personas = match Personas::parse(&text, &flags, levels.as_ref()) {
        Ok(personas) => personas,
        Err(e) => return Ok(vec![found("personas.toml", e)]),
    };
    let top = project.split('/').next().unwrap_or(project);
    let tagged = tags(root, top, tests);
    Ok(personas
        .personas()
        .iter()
        .filter(|p| !tagged.contains(&p.key))
        .map(|p| Finding {
            code: "PER-006".to_owned(),
            path: format!("{project}/authz/personas.toml"),
            message: format!(
                "persona `{key}` has no end-to-end test: tag one `@persona:{key}` in {top}/ \
                 (auth_sdk/token_check's test-identities: `as_persona`)",
                key = p.key
            ),
        })
        .collect())
}

/// The persona keys tagged `@persona:<key>` in the test sources under
/// `top/`.
fn tags(root: &Path, top: &str, tests: &[String]) -> BTreeSet<String> {
    const TAG: &str = "@persona:";
    let prefix = format!("{top}/");
    let mut keys = BTreeSet::new();
    for file in tests.iter().filter(|f| f.starts_with(&prefix)) {
        let Ok(text) = fs::read_to_string(root.join(file)) else {
            continue; // Deleted in the working tree, or not text.
        };
        for (i, _) in text.match_indices(TAG) {
            let key: String = text[i + TAG.len()..]
                .chars()
                .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                .collect();
            if !key.is_empty() {
                keys.insert(key);
            }
        }
    }
    keys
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
    ls_files(root, &["*authz/flags.toml", "*authz/personas.toml"])
}

fn test_files(root: &Path) -> Result<Vec<String>> {
    ls_files(root, &["*.rs", "*.ts", "*.js"])
}

fn ls_files(root: &Path, patterns: &[&str]) -> Result<Vec<String>> {
    let out = Command::new("git")
        .arg("ls-files")
        .arg("--")
        .args(patterns)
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
        codes_with(root, files, &[])
    }

    fn codes_with(root: &Path, files: &[String], tests: &[String]) -> Vec<String> {
        check(root, files, tests)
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
        let test = write_test(
            root,
            "app/web/tests/fan.spec.ts",
            "test('picks @persona:fan', ...)",
        );
        assert!(codes_with(root, &files, &[test]).is_empty());
    }

    fn write_test(root: &Path, path: &str, text: &str) -> String {
        let file = root.join(path);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, text).unwrap();
        path.to_owned()
    }

    #[test]
    fn every_persona_needs_a_tagged_test_in_its_project() {
        let root = tempfile::tempdir().unwrap();
        let root = root.path();
        write(root, "app", "flags.toml", FLAGS);
        let files = [write(
            root,
            "app/worker",
            "personas.toml",
            "[[persona]]\nkey = \"new_fan\"\nname = \"New fan\"\ndescription = \"d\"\n\n\
             [[persona]]\nkey = \"sponsor\"\nname = \"Sponsor\"\ndescription = \"d\"",
        )];
        // No test at all: both are reported, against the personas file.
        let found = check(root, &files, &[]).unwrap();
        assert_eq!(found.len(), 2);
        assert!(
            found
                .iter()
                .all(|f| f.code == "PER-006" && f.path == "app/worker/authz/personas.toml")
        );
        // A tag elsewhere in the project counts; a longer key, another
        // project or an untracked file doesn't.
        let tests = [
            write_test(
                root,
                "app/worker/tests/e2e.rs",
                "// @persona:new_fan runs as a new fan",
            ),
            write_test(
                root,
                "app/web/tests/s.spec.ts",
                "test('x @persona:sponsor_two', ...)",
            ),
            write_test(
                root,
                "other/tests/s.spec.ts",
                "test('x @persona:sponsor', ...)",
            ),
        ];
        write_test(root, "app/web/tests/untracked.spec.ts", "@persona:sponsor");
        let found = check(root, &files, &tests).unwrap();
        assert_eq!(found.len(), 1);
        assert!(
            found[0].message.contains("`sponsor`"),
            "{}",
            found[0].message
        );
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
        let first = &check(root, &files, &[]).unwrap()[0];
        assert_eq!(first.path, "a/authz/flags.toml");
    }
}
