//! `chores repo-health`: the "Repo health" tables in the root `README.md`
//! and `standards/docs/repo-health.md` are written from one file,
//! `standards/repo-health.toml`, which pane's Repo health summary reads too,
//! so the README badges and pane never disagree (Jim, 2026-11-28: "A top
//! level pane summary should have the same information as those badges").
//!
//!   HLT-001  A generated table differs from `standards/repo-health.toml`:
//!            run `chores repo-health --write`.
//!
//! Each table sits between `<!-- repo-health:start -->` and
//! `<!-- repo-health:end -->` markers, with one `###` heading per domain.

use std::fmt::Write as _;
use std::fs;
use std::path::Path;

use anyhow::{Context, Result, bail};
use serde::Deserialize;

/// The one source, from the repo root.
pub const SOURCE: &str = "standards/repo-health.toml";

/// Where the generated tables go, from the repo root.
pub const README: &str = "README.md";
pub const POLICY: &str = "standards/docs/repo-health.md";

const START: &str = "<!-- repo-health:start -->";
const END: &str = "<!-- repo-health:end -->";

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RepoHealth {
    pub domain: Vec<Domain>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Domain {
    pub name: String,
    pub summary: String,
    pub row: Vec<Row>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Row {
    pub area: String,
    /// The top-level project the check is about, which pane shows it with;
    /// the tables don't. `None` for one about the whole repo.
    #[serde(default)]
    pub project: Option<String>,
    pub runs: String,
    pub checks: String,
    pub red: String,
    /// pane's drill-down route; pane reads it, the tables don't.
    #[serde(default)]
    #[allow(dead_code)]
    pub pane: Option<String>,
    /// A service pane asks itself, for a check no workflow runs.
    #[serde(default)]
    pub service: Option<String>,
    /// Our own jobs whose reports pane reads.
    #[serde(default)]
    pub job: Vec<String>,
    /// When a check done by hand was last done.
    #[serde(default)]
    pub review: Option<Review>,
    /// What starting its workflow by hand does; pane reads it, the tables
    /// don't.
    #[serde(default)]
    pub by_hand: Option<String>,
    #[serde(default)]
    pub badge: Vec<Badge>,
}

/// The last day a check was done by hand, and the age in days that turns
/// pane's light yellow, then red.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Review {
    pub last: String,
    pub yellow_after_days: u64,
    pub red_after_days: u64,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Badge {
    pub alt: String,
    pub image: String,
    pub link: String,
}

/// Parse the source file's text.
pub fn parse(text: &str) -> Result<RepoHealth> {
    let health: RepoHealth = toml::from_str(text).context("parse standards/repo-health.toml")?;
    for domain in &health.domain {
        if domain.row.is_empty() {
            bail!("domain {:?} has no rows", domain.name);
        }
        for row in &domain.row {
            let sources = [
                !row.badge.is_empty(),
                row.service.is_some(),
                !row.job.is_empty(),
                row.review.is_some(),
            ];
            if sources.iter().filter(|s| **s).count() != 1 {
                bail!(
                    "row {:?} needs badges, a service, a job or a review, and only one of them",
                    row.area
                );
            }
            if row.by_hand.is_some() && !row.badge.iter().any(|b| b.image.contains("/workflows/")) {
                bail!("row {:?}: by_hand is for a check a workflow runs", row.area);
            }
            if let Some(review) = &row.review {
                check_review(review).with_context(|| format!("row {:?}", row.area))?;
            }
        }
    }
    Ok(health)
}

/// Each `project` is a top-level project (a folder with
/// `mise.toml`, the ones pane lists), or pane would show its check with nothing.
fn check_projects(root: &Path, health: &RepoHealth) -> Result<()> {
    for row in health.domain.iter().flat_map(|d| &d.row) {
        if let Some(project) = &row.project
            && (project.is_empty()
                || project.contains('/')
                || !root.join(project).join("mise.toml").is_file())
        {
            bail!(
                "row {:?}: project {project:?} is not a top-level project (a folder with mise.toml); leave it out for a check about the whole repo",
                row.area
            );
        }
    }
    Ok(())
}

/// A review needs a real date, and to go yellow before it goes red.
fn check_review(review: &Review) -> Result<()> {
    crate::new_issue::check_date(&review.last)?;
    if review.yellow_after_days >= review.red_after_days {
        bail!("a review goes yellow before it goes red");
    }
    Ok(())
}

/// A row's badges as Markdown images that link to their runs. A service's,
/// a job's or a review's light is only on pane.
fn badges(row: &Row) -> String {
    if row.badge.is_empty() {
        return "On pane".into();
    }
    row.badge
        .iter()
        .map(|b| format!("[![{}]({})]({})", b.alt, b.image, b.link))
        .collect::<Vec<_>>()
        .join(" ")
}

/// Repo-root-relative Markdown links made relative to `standards/docs/`.
fn from_standards_docs(markdown: &str) -> String {
    let mut out = String::new();
    let mut rest = markdown;
    while let Some(i) = rest.find("](") {
        out.push_str(&rest[..i + 2]);
        rest = &rest[i + 2..];
        if let Some(path) = rest.strip_prefix("standards/docs/") {
            rest = path;
        } else if !(rest.starts_with("http") || rest.starts_with('#')) {
            out.push_str("../../");
        }
    }
    out.push_str(rest);
    out
}

/// The README table: area, badges, when it runs and what it checks.
pub fn readme_table(health: &RepoHealth) -> String {
    let mut out = String::new();
    for domain in &health.domain {
        let _ = write!(
            out,
            "\n### {}\n\n{}\n\n| Area | Status | Runs | Checks |\n| --- | --- | --- | --- |\n",
            domain.name, domain.summary
        );
        for row in &domain.row {
            let _ = writeln!(
                out,
                "| {} | {} | {} | {} |",
                row.area,
                badges(row),
                row.runs,
                row.checks
            );
        }
    }
    out.push('\n');
    out
}

/// The policy table: area, when it runs and what red means.
pub fn policy_table(health: &RepoHealth) -> String {
    let mut out = String::new();
    for domain in &health.domain {
        let _ = write!(
            out,
            "\n### {}\n\n| Area | Runs | Red means |\n| --- | --- | --- |\n",
            domain.name
        );
        for row in &domain.row {
            let _ = writeln!(
                out,
                "| {} | {} | {} |",
                row.area,
                row.runs,
                from_standards_docs(&row.red)
            );
        }
    }
    out.push('\n');
    out
}

/// `text` with the part between the markers replaced by `table`.
pub fn splice(text: &str, table: &str, file: &str) -> Result<String> {
    let Some(start) = text.find(START) else {
        bail!("{file} has no {START} marker");
    };
    let Some(end) = text.find(END) else {
        bail!("{file} has no {END} marker");
    };
    if end < start {
        bail!("{file} has {END} before {START}");
    }
    Ok(format!(
        "{}{START}\n{table}{}",
        &text[..start],
        &text[end..]
    ))
}

/// Each generated file and the text it should have.
fn targets(root: &Path) -> Result<Vec<(&'static str, String, String)>> {
    let source = fs::read_to_string(root.join(SOURCE)).with_context(|| format!("read {SOURCE}"))?;
    let health = parse(&source)?;
    check_projects(root, &health)?;
    let mut out = Vec::new();
    for (file, table) in [
        (README, readme_table(&health)),
        (POLICY, policy_table(&health)),
    ] {
        let text = fs::read_to_string(root.join(file)).with_context(|| format!("read {file}"))?;
        let want = splice(&text, &table, file)?;
        out.push((file, text, want));
    }
    Ok(out)
}

/// The files whose table is out of date (HLT-001).
pub fn check(root: &Path) -> Result<Vec<&'static str>> {
    Ok(targets(root)?
        .into_iter()
        .filter(|(_, have, want)| have != want)
        .map(|(file, _, _)| file)
        .collect())
}

/// Rewrite the tables; returns the files that changed.
pub fn write(root: &Path) -> Result<Vec<&'static str>> {
    let mut changed = Vec::new();
    for (file, have, want) in targets(root)? {
        if have != want {
            fs::write(root.join(file), want).with_context(|| format!("write {file}"))?;
            changed.push(file);
        }
    }
    Ok(changed)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = r#"
[[domain]]
name = "Build"
summary = "Whether main builds."

[[domain.row]]
area = "Main CI"
runs = "Every push"
checks = "CI ([docs](standards/docs/ci.md))"
red = "CI failed ([evals](standards/docs/evals.md#x), [readme](README.md), [web](https://e.x))"
pane = "/projects"
[[domain.row.badge]]
alt = "Main CI"
image = "https://example.com/a.svg"
link = "https://example.com/a"
[[domain.row.badge]]
alt = "Other"
image = "https://example.com/b.svg"
link = "https://example.com/b"
"#;

    #[test]
    fn readme_table_lists_each_badge() {
        let health = parse(SAMPLE).unwrap();
        let table = readme_table(&health);
        assert!(table.contains("### Build\n\nWhether main builds.\n"));
        assert!(table.contains(
            "| Main CI | [![Main CI](https://example.com/a.svg)](https://example.com/a) [![Other](https://example.com/b.svg)](https://example.com/b) | Every push | CI ([docs](standards/docs/ci.md)) |"
        ));
    }

    #[test]
    fn policy_table_rebases_links() {
        let health = parse(SAMPLE).unwrap();
        let table = policy_table(&health);
        assert!(table.contains(
            "| Main CI | Every push | CI failed ([evals](evals.md#x), [readme](../../README.md), [web](https://e.x)) |"
        ));
    }

    #[test]
    fn splice_replaces_between_markers() {
        let text = format!("a\n{START}\nold\n{END}\nb\n");
        let out = splice(&text, "\nnew\n\n", "f").unwrap();
        assert_eq!(out, format!("a\n{START}\n\nnew\n\n{END}\nb\n"));
        assert!(splice("no markers", "x", "f").is_err());
    }

    #[test]
    fn rejects_unknown_fields_and_empty_rows() {
        assert!(parse("[[domain]]\nname = \"a\"\nsummary = \"b\"\nrow = []\n").is_err());
        assert!(parse(&SAMPLE.replace("pane =", "nope =")).is_err());
    }

    #[test]
    fn a_rows_project_is_a_top_level_folder() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let check = |project: &str| {
            let text = SAMPLE.replace("runs =", &format!("project = \"{project}\"\nruns ="));
            check_projects(dir.path(), &parse(&text)?)
        };
        for folder in ["", "app", "app/web"] {
            fs::create_dir_all(dir.path().join(folder))?;
            fs::write(dir.path().join(folder).join("mise.toml"), "")?;
        }
        check("app")?;
        for wrong in ["ap", "app/web", ""] {
            let error = check(wrong).unwrap_err().to_string();
            assert!(error.contains("not a top-level project"), "{error}");
        }
        check_projects(dir.path(), &parse(SAMPLE)?)
    }

    #[test]
    fn a_review_row_needs_a_date_and_yellow_before_red() {
        let row = |last: &str, yellow: u32| {
            parse(&format!(
                "[[domain]]\nname = \"D\"\nsummary = \"s\"\n[[domain.row]]\narea = \"A\"\nruns = \"r\"\nchecks = \"c\"\nred = \"r\"\n[domain.row.review]\nlast = \"{last}\"\nyellow_after_days = {yellow}\nred_after_days = 90\n"
            ))
        };
        let health = row("2026-12-23", 60).unwrap();
        assert!(readme_table(&health).contains("| A | On pane | r | c |"));
        assert!(row("Dec 23", 60).is_err());
        assert!(row("2026-12-23", 90).is_err());
    }

    #[test]
    fn a_service_or_job_row_has_no_badge() {
        let row = "[[domain]]\nname = \"D\"\nsummary = \"s\"\n[[domain.row]]\narea = \"A\"\nruns = \"Hourly\"\nchecks = \"c\"\nred = \"r\"\n";
        assert!(parse(row).is_err());
        for asked in [r#"service = "a""#, r#"job = ["a", "b"]"#] {
            let health = parse(&format!("{row}{asked}\n")).unwrap();
            assert!(readme_table(&health).contains("| A | On pane | Hourly | c |"));
        }
        assert!(parse(&format!("{row}service = \"a\"\njob = [\"b\"]\n")).is_err());
        assert!(parse(&SAMPLE.replace("pane = ", "service = \"a\"\npane = ")).is_err());
    }
}
