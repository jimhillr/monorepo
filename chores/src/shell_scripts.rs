//! Scripts and tools stay Rust-only. Each check fails a tracked file of its
//! language that isn't on its allow list, which only shrinks.
//!
//!   QUAL-404  Shell (Jim, 2026-11-27, decision 0015): a tracked `.sh`
//!             file not in `standards/shell-scripts.toml`, or a listed file
//!             that is no longer tracked (delete its line).
//!   QUAL-408  Python (Jim, 2026-11-29: "our repo should not include any
//!             python. Everything should be rust"): the same for `.py`
//!             files and `standards/python-files.toml`.

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::fs;
use std::path::Path;
use std::process::Command;

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

/// One language that must not grow: its rule, files and allow list.
#[derive(Debug, Clone, Copy)]
pub struct Kind {
    pub rule: &'static str,
    pub pattern: &'static str,
    pub list: &'static str,
    pub what: &'static str,
    pub advice: &'static str,
}

pub const SHELL: Kind = Kind {
    rule: "QUAL-404",
    pattern: "*.sh",
    list: "standards/shell-scripts.toml",
    what: "shell script",
    advice: "write it as a chores command instead \
             (scripts stay Rust-only, standards/docs/plans/2026-11-code-quality.md)",
};

pub const PYTHON: Kind = Kind {
    rule: "QUAL-408",
    pattern: "*.py",
    list: "standards/python-files.toml",
    what: "Python file",
    advice: "write it in Rust instead (Jim, 2026-11-29: everything should be Rust)",
};

#[derive(Debug, Default, Deserialize)]
struct AllowList {
    /// Tracked files still to port, from the repo root.
    #[serde(default)]
    scripts: Vec<String>,
}

/// The result of the check.
#[derive(Debug, Default, Serialize, PartialEq, Eq)]
pub struct Report {
    /// Tracked `.sh` files not on the list.
    pub new: Vec<String>,
    /// Listed files that are no longer tracked.
    pub stale: Vec<String>,
    /// How many listed scripts are left to port.
    pub left: usize,
}

impl Report {
    pub fn ok(&self) -> bool {
        self.new.is_empty() && self.stale.is_empty()
    }
}

/// Compare the tracked `.sh` files with the allow list.
pub fn compare(tracked: &[String], listed: &[String]) -> Report {
    let tracked: BTreeSet<&str> = tracked.iter().map(String::as_str).collect();
    let listed: BTreeSet<&str> = listed.iter().map(String::as_str).collect();
    Report {
        new: tracked
            .difference(&listed)
            .map(ToString::to_string)
            .collect(),
        stale: listed
            .difference(&tracked)
            .map(ToString::to_string)
            .collect(),
        left: listed.intersection(&tracked).count(),
    }
}

fn tracked_files(root: &Path, pattern: &str) -> Result<Vec<String>> {
    let out = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(["ls-files", "--", pattern])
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

/// Check the repo at `root` for one kind of file.
pub fn check(root: &Path, kind: Kind) -> Result<Report> {
    let list = kind.list;
    let text = fs::read_to_string(root.join(list)).with_context(|| format!("reading {list}"))?;
    let allowed: AllowList = toml::from_str(&text).with_context(|| format!("parsing {list}"))?;
    Ok(compare(
        &tracked_files(root, kind.pattern)?,
        &allowed.scripts,
    ))
}

/// The report as audit lines.
pub fn render(report: &Report, kind: Kind) -> String {
    let Kind {
        rule,
        list,
        what,
        advice,
        ..
    } = kind;
    let mut out = String::new();
    for f in &report.new {
        let _ = writeln!(out, "error[{rule}] {f}: new {what}; {advice}");
    }
    for f in &report.stale {
        let _ = writeln!(
            out,
            "error[{rule}] {list} lists {f}, which is no longer tracked; delete its line"
        );
    }
    if report.ok() {
        let _ = writeln!(out, "{what}s: ok ({} left to port)", report.left);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(v: &[&str]) -> Vec<String> {
        v.iter().map(ToString::to_string).collect()
    }

    #[test]
    fn listed_scripts_pass() {
        let r = compare(&s(&["a.sh", "b/c.sh"]), &s(&["b/c.sh", "a.sh"]));
        assert!(r.ok());
        assert_eq!(r.left, 2);
        assert!(render(&r, SHELL).contains("2 left to port"));
    }

    #[test]
    fn a_new_script_fails() {
        let r = compare(&s(&["a.sh", "new.sh"]), &s(&["a.sh"]));
        assert_eq!(r.new, s(&["new.sh"]));
        assert!(!r.ok());
        assert!(render(&r, SHELL).contains("error[QUAL-404] new.sh: new shell script"));
    }

    #[test]
    fn a_ported_script_leaves_the_list() {
        let r = compare(&s(&["a.sh"]), &s(&["a.sh", "gone.sh"]));
        assert_eq!(r.stale, s(&["gone.sh"]));
        assert!(!r.ok());
        assert!(render(&r, SHELL).contains("lists gone.sh, which is no longer tracked"));
    }

    #[test]
    fn a_new_python_file_fails_under_its_own_rule() {
        let r = compare(&s(&["forge/ci/new.py"]), &s(&[]));
        let out = render(&r, PYTHON);
        assert!(out.contains("error[QUAL-408] forge/ci/new.py: new Python file; write it in Rust"));
        let ok = render(&compare(&s(&["a.py"]), &s(&["a.py"])), PYTHON);
        assert!(ok.contains("Python files: ok (1 left to port)"));
    }

    #[test]
    fn checks_a_repo() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let git = |args: &[&str]| {
            assert!(
                Command::new("git")
                    .arg("-C")
                    .arg(root)
                    .args(args)
                    .env_remove("GIT_DIR")
                    .env_remove("GIT_INDEX_FILE")
                    .env_remove("GIT_WORK_TREE")
                    .status()
                    .unwrap()
                    .success()
            );
        };
        git(&["init", "-q"]);
        fs::create_dir_all(root.join("standards/scripts")).unwrap();
        fs::write(root.join("standards/scripts/old.sh"), "").unwrap();
        fs::write(root.join("standards/scripts/new.sh"), "").unwrap();
        fs::write(
            root.join(SHELL.list),
            "scripts = [\"standards/scripts/old.sh\"]\n",
        )
        .unwrap();
        git(&["add", "standards/scripts/old.sh"]);
        assert!(
            check(root, SHELL).unwrap().ok(),
            "untracked files don't count"
        );
        git(&["add", "standards/scripts/new.sh"]);
        assert_eq!(
            check(root, SHELL).unwrap().new,
            s(&["standards/scripts/new.sh"])
        );
    }
}
