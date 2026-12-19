//! `chores effects --base`: the effect sites a branch adds or removes, for
//! the PR's Security summary.
//!
//! In a checked project clippy fails on any effect that isn't declared, so
//! the declarations are the effect sites: an added
//! `#[expect(clippy::disallowed_methods | disallowed_types, ...)]` line, or
//! an added `extern "C"` block (a `#[wasm_bindgen]` import reaches any
//! JavaScript API). Each one labels the PR `needs-human`, and so does a
//! change that weakens the check: an entry taken off the shared list, a
//! project put back in the baseline, a clippy.toml losing its block, or a
//! manifest touching the lints. In a baseline project nothing is declared,
//! so added lines that name an effectful API are listed as warnings only.

use std::fmt::Write as _;
use std::path::Path;
use std::process::Command;

use anyhow::{Context, Result};

use super::block::BEGIN;
use super::{BASELINE, LIST, Projects};

/// Words that suggest an effect, for projects clippy doesn't check yet.
const HINTS: &[&str] = &[
    "std::fs",
    "fs::",
    "File::",
    "OpenOptions",
    "Command::new",
    "env::var",
    "TcpStream",
    "TcpListener",
    "UdpSocket",
    "Fetch::",
    "Reflect::",
    "js_sys::eval",
    "js_sys::global",
    "Function::new",
    "fetch_with_",
    "ureq::",
    "reqwest::",
];

/// One line of interest.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Site {
    /// `file:line` (the new line for added ones, the old for removed).
    pub place: String,
    /// The reason given, or the line itself.
    pub what: String,
}

/// What a branch does to the effect sites.
#[derive(Debug, Default)]
pub struct Report {
    /// Declared effect sites added in checked projects.
    pub added: Vec<Site>,
    /// Declared effect sites removed.
    pub removed: Vec<Site>,
    /// Changes that weaken the check.
    pub weakened: Vec<Site>,
    /// Lines naming an effectful API, added in baseline projects.
    pub unchecked: Vec<Site>,
}

impl Report {
    /// Whether the PR needs a person's look.
    pub fn needs_human(&self) -> bool {
        !self.added.is_empty() || !self.weakened.is_empty()
    }

    /// The report as Markdown for the job summary.
    pub fn render(&self) -> String {
        let mut out = String::from("### Side effects (SEC-010, SEC-011)\n\n");
        if self.added.is_empty()
            && self.removed.is_empty()
            && self.weakened.is_empty()
            && self.unchecked.is_empty()
        {
            out.push_str("No effect sites added or removed.\n");
            return out;
        }
        let sections: [(&str, &Vec<Site>); 4] = [
            ("New effect sites (needs Jim)", &self.added),
            (
                "Changes that weaken the effect check (needs Jim)",
                &self.weakened,
            ),
            ("Effect sites removed", &self.removed),
            (
                "Lines naming an effectful API in projects not checked yet (look closely)",
                &self.unchecked,
            ),
        ];
        for (title, sites) in sections {
            if sites.is_empty() {
                continue;
            }
            let _ = writeln!(out, "**{title}**\n\n| Where | What |\n| --- | --- |");
            for s in sites {
                let what = s.what.replace('|', "\\|");
                let _ = writeln!(out, "| `{}` | {} |", s.place, what);
            }
            out.push('\n');
        }
        out
    }
}

/// `git diff --unified=0` from the merge base of `base` and HEAD to the
/// working tree.
pub fn git_diff(root: &Path, base: &str) -> Result<String> {
    let git = |args: &[&str]| -> Result<String> {
        let out = Command::new("git")
            .arg("-C")
            .arg(root)
            .args(args)
            .output()
            .with_context(|| format!("running git {}", args.join(" ")))?;
        anyhow::ensure!(
            out.status.success(),
            "git {} failed: {}",
            args.join(" "),
            String::from_utf8_lossy(&out.stderr).trim()
        );
        Ok(String::from_utf8_lossy(&out.stdout).into_owned())
    };
    let merge_base = git(&["merge-base", base, "HEAD"])?;
    git(&[
        "diff",
        "--unified=0",
        "--no-color",
        "--no-ext-diff",
        "--no-renames",
        merge_base.trim(),
    ])
}

/// One changed line.
struct Line<'a> {
    file: &'a str,
    number: usize,
    added: bool,
    text: &'a str,
    /// The next few lines of the same kind in the hunk, for a reason that
    /// rustfmt put on its own line.
    after: Vec<&'a str>,
}

fn changed_lines(diff: &str) -> Vec<Line<'_>> {
    let mut out: Vec<Line> = Vec::new();
    let (mut file, mut old_no, mut new_no) = ("", 0, 0);
    for line in diff.lines() {
        if let Some(path) = line.strip_prefix("+++ ") {
            if path != "/dev/null" {
                file = path.strip_prefix("b/").unwrap_or(path);
            }
        } else if line.starts_with("--- ") {
            if let Some(path) = line.strip_prefix("--- a/") {
                file = path;
            }
        } else if let Some(hunk) = line.strip_prefix("@@ ") {
            let mut parts = hunk.split(' ');
            old_no = start_of(parts.next());
            new_no = start_of(parts.next());
        } else if let Some(text) = line.strip_prefix('+') {
            out.push(Line {
                file,
                number: new_no,
                added: true,
                text,
                after: Vec::new(),
            });
            new_no += 1;
        } else if let Some(text) = line.strip_prefix('-') {
            out.push(Line {
                file,
                number: old_no,
                added: false,
                text,
                after: Vec::new(),
            });
            old_no += 1;
        }
    }
    for i in 0..out.len() {
        let after = out[i + 1..]
            .iter()
            .take_while(|l| l.file == out[i].file && l.added == out[i].added)
            .take(4)
            .map(|l| l.text)
            .collect();
        out[i].after = after;
    }
    out
}

fn start_of(range: Option<&str>) -> usize {
    range
        .and_then(|r| r.get(1..))
        .and_then(|r| r.split(',').next())
        .and_then(|n| n.parse().ok())
        .unwrap_or(0)
}

fn declares(text: &str) -> bool {
    !text.trim_start().starts_with("//")
        && (text.contains("clippy::disallowed_methods")
            || text.contains("clippy::disallowed_types"))
}

fn imports_js(text: &str) -> bool {
    let t = text.trim();
    (t.starts_with("extern \"C\"") || t.starts_with("unsafe extern \"C\"")) && t.ends_with('{')
}

fn reason(line: &Line) -> String {
    std::iter::once(line.text)
        .chain(line.after.iter().copied())
        .find_map(|t| {
            let (_, rest) = t.split_once("reason")?;
            let rest = rest.split_once('"')?.1;
            Some(rest.split('"').next().unwrap_or(rest).to_string())
        })
        .unwrap_or_else(|| "(no reason given)".to_string())
}

fn site(line: &Line, what: impl Into<String>) -> Site {
    Site {
        place: format!("{}:{}", line.file, line.number),
        what: what.into(),
    }
}

/// Add a site, unless it is the next line of the same attribute (one
/// `#[expect]` naming both lints).
fn push_once(sites: &mut Vec<Site>, line: &Line, what: String) {
    let same = sites.last().is_some_and(|last| {
        last.what == what
            && last.place == format!("{}:{}", line.file, line.number.saturating_sub(1))
    });
    if !same {
        sites.push(site(line, what));
    }
}

/// Sort the changed lines of a diff into a report.
pub fn parse_diff(diff: &str, projects: &Projects) -> Report {
    let mut r = Report::default();
    for line in changed_lines(diff) {
        let f = line.file;
        let text = line.text.trim();
        if super::has_ext(f, "rs") {
            let kind = if declares(line.text) {
                Some(reason(&line))
            } else if imports_js(line.text) {
                Some("a new `extern` block: JavaScript or native imports".to_string())
            } else {
                None
            };
            match (kind, line.added) {
                (Some(what), true) => push_once(&mut r.added, &line, what),
                (Some(what), false) => push_once(&mut r.removed, &line, what),
                (None, true)
                    if !projects.is_checked(f)
                        && !text.starts_with("//")
                        && HINTS.iter().any(|h| text.contains(h)) =>
                {
                    r.unchecked.push(site(&line, format!("`{text}`")));
                }
                _ => {}
            }
        } else if f == LIST && !line.added && text.contains("path =") {
            r.weakened
                .push(site(&line, format!("taken off the effect list: `{text}`")));
        } else if f == BASELINE && line.added && text.starts_with('"') {
            r.weakened
                .push(site(&line, format!("put back in the baseline: {text}")));
        } else if (f.ends_with("clippy.toml")) && !line.added && text.starts_with(BEGIN) {
            r.weakened
                .push(site(&line, "the effect list taken out of this clippy.toml"));
        } else if (f.ends_with("Cargo.toml")
            || f.ends_with("mise.toml")
            || f.starts_with("standards/tasks/"))
            && line.added
            && !text.starts_with('#')
            && (text.contains("disallowed_") || text.contains("disallowed-"))
        {
            r.weakened.push(site(
                &line,
                format!("sets an effect lint's level: `{text}`"),
            ));
        }
    }
    r
}
