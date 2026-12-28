//! `landing-record` (FORG-009): every new commit on `main` names its pull
//! request, who approved it and when, and the review roles that counted; an
//! agent's work has an agent as its author; and the commit is signed.
//!
//! It reads raw commit objects, as `git cat-file commit` prints them, one a
//! file, which the job runner writes out of its checkout. It doesn't check
//! the signature against the gate's key, only that there is one.

use std::fs;
use std::path::Path;

use anyhow::{Context, Result};
use chrono::DateTime;

use super::Checked;

/// The authors that are machines (the root AGENTS.md, "Agent commits").
const MACHINES: [&str; 3] = ["Claude <noreply@anthropic.com>", "jimhillr-agt", "[bot]"];

/// The line a commit made with Claude carries.
const BY_AGENT: &str = "Co-authored-by: Claude ";

pub fn check(log: Option<&Path>) -> Result<Checked> {
    let log = log.context("no commits were given (`evals observe --log`)")?;
    let mut files = Vec::new();
    for entry in fs::read_dir(log).with_context(|| format!("listing {}", log.display()))? {
        files.push(entry?.path());
    }
    files.sort();
    let mut problems = Vec::new();
    for file in &files {
        let raw = fs::read(file).with_context(|| format!("reading {}", file.display()))?;
        let id = file.file_name().unwrap_or_default().to_string_lossy();
        let id = id.get(..9).unwrap_or(&id);
        if let Some(missing) = missing(&String::from_utf8_lossy(&raw)) {
            problems.push(format!("{id} {missing}"));
        }
    }
    Ok(Checked {
        count: files.len(),
        what: "newest commits on main",
        problems,
    })
}

/// The first thing a commit's record lacks.
fn missing(commit: &str) -> Option<String> {
    let (headers, message) = commit.split_once("\n\n").unwrap_or((commit, ""));
    let header = |name: &str| headers.lines().find_map(|line| line.strip_prefix(name));
    // The gate's lines are in the message's last paragraph; text a pull
    // request's author wrote above it doesn't count.
    let trailers = message.trim_end().rsplit("\n\n").next().unwrap_or_default();
    let trailer = |name: &'static str| trailers.lines().filter_map(move |l| l.strip_prefix(name));

    if !trailer("Merge-request: ").any(|link| link.starts_with("https://")) {
        return Some("doesn't name its pull request".into());
    }
    let approvals: Vec<&str> = trailer("Approved-by: ").collect();
    if approvals.is_empty() {
        return Some("doesn't say who approved it".into());
    }
    if let Some(bad) = approvals.iter().find(|approval| !who_and_when(approval)) {
        return Some(format!("has an approval with no name or time: `{bad}`"));
    }
    if !trailer("Gate: ").any(|roles| roles.contains("-reviewer")) {
        return Some("doesn't say which review roles counted".into());
    }
    let author = header("author ").unwrap_or_default();
    if trailers.contains(BY_AGENT) && !MACHINES.iter().any(|name| author.contains(name)) {
        return Some("is an agent's work with a person as its author".into());
    }
    if header("gpgsig ").is_none() {
        return Some("is not signed".into());
    }
    None
}

/// `jimhillr <github:jimhillr> at 2026-12-28T21:25:47Z`.
fn who_and_when(approval: &str) -> bool {
    approval.rsplit_once(" at ").is_some_and(|(who, when)| {
        !who.trim().is_empty() && DateTime::parse_from_rfc3339(when.trim()).is_ok()
    })
}

#[cfg(test)]
mod tests {
    use evals_model::{ResultStatus, Rule};

    use super::*;

    /// A real landing, with its signature cut short.
    const LANDED: &str = "\
tree 12182fb888a1cc8c64228d65bf758e2dd0d8b79a
parent 33da11582574796d2812f922c59eeb1e51840870
author Claude <noreply@anthropic.com> 1798493160 +0000
committer jimhillr-gate <jimhillr-gate@jimhillr.com> 1798493160 +0000
gpgsig -----BEGIN SSH SIGNATURE-----
 U1NIU0lHAAAAAQAAADMAAAALc3NoLWVkMjU1MTkAAAAgbdBPm8CqHtAnbIDQBMDo
 -----END SSH SIGNATURE-----

Delete the infra drift workflow; the job runner does the check (#2368)

Merge-request: https://github.com/jimhillr/monorepo/pull/2368
Approved-by: jimhillr <github:jimhillr> at 2026-12-28T21:25:47Z
Gate: #2368 approved after its head commit: jimhillr (change-reviewer for infra)
Gate-run: forge coordinator lease 1972 on 7f2ba7e11f7dce1aacc93c974fbe75674801fa28
Co-authored-by: Claude Opus 5.6 <noreply@anthropic.com>
";

    fn run(commits: &[&str]) -> Result<(ResultStatus, String)> {
        let dir = tempfile::tempdir()?;
        for (i, commit) in commits.iter().enumerate() {
            fs::write(dir.path().join(format!("{i}0dd5c6412345")), commit)?;
        }
        let root = Path::new("not read");
        Ok(super::super::run(
            Rule::LandingRecord,
            root,
            Some(dir.path()),
        ))
    }

    #[test]
    fn a_landing_with_its_whole_record_passes() -> Result<()> {
        let bot = LANDED.replace(
            "jimhillr <github:jimhillr> at",
            "jimhillr-reviewer-app[bot] <github:jimhillr-reviewer-app[bot]> at",
        );
        let expected = (
            ResultStatus::Pass,
            "2 newest commits on main checked".to_string(),
        );
        assert_eq!(run(&[LANDED, &bot])?, expected);
        Ok(())
    }

    #[test]
    fn each_missing_part_fails() -> Result<()> {
        let cases = [
            ("Merge-request: ", "MR: ", "doesn't name its pull request"),
            ("Approved-by: ", "Seen-by: ", "doesn't say who approved it"),
            (" at 2026-12-28T21:25:47Z", "", "no name or time"),
            (" at 2026-12-28T21:25:47Z", " at noon", "no name or time"),
            ("jimhillr <github:jimhillr> at", " at", "no name or time"),
            ("Gate: ", "Gate-was: ", "which review roles counted"),
            (
                "author Claude <noreply@anthropic.com>",
                "author Jim <jim@example.com>",
                "a person as its author",
            ),
            ("gpgsig ", "x-sig ", "is not signed"),
        ];
        for (from, to, why) in cases {
            let broken = LANDED.replacen(from, to, 1);
            assert_ne!(broken, LANDED, "{from}");
            let (status, note) = run(&[LANDED, &broken])?;
            assert_eq!(status, ResultStatus::Fail, "{why}");
            assert!(
                note.starts_with("10dd5c641 ") && note.contains(why),
                "{note}"
            );
        }
        Ok(())
    }

    /// The lines count only where the gate writes them.
    #[test]
    fn an_approval_in_the_authors_own_text_does_not_count() -> Result<()> {
        let text = LANDED.replacen("Gate: ", "\nGate: ", 1);
        let (status, note) = run(&[&text])?;
        assert_eq!(status, ResultStatus::Fail);
        assert!(note.contains("doesn't name its pull request"), "{note}");
        Ok(())
    }

    #[test]
    fn a_long_list_is_counted() -> Result<()> {
        let (_, note) = run(&["x"; 8])?;
        assert!(note.ends_with("; and 3 more"), "{note}");
        Ok(())
    }

    #[test]
    fn no_commits_is_an_error_and_never_a_pass() -> Result<()> {
        assert_eq!(run(&[])?.0, ResultStatus::Error);
        let (status, note) = super::super::run(Rule::LandingRecord, Path::new("."), None);
        assert_eq!(status, ResultStatus::Error);
        assert!(note.contains("--log"), "{note}");
        Ok(())
    }
}
