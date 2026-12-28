//! `rule` evals: rules about the repo itself, run every day on `main` as it
//! is (evals/docs/decisions/0001-what-counts-as-production.md). The names are
//! [`Rule`]'s allow-list; each rule is a module here, so nothing an
//! `evals.toml` says is ever run as a command.

mod backup_inventory;
mod landing_record;

use std::path::Path;

use anyhow::Result;
use evals_model::{Kind, ResultStatus, Rule, parse_evals};

use crate::check::{EVALS, Finding, read_optional};

/// How many problems a result's note names before it only counts them.
const NAMED: usize = 5;

/// What a rule found.
struct Checked {
    /// How many things it looked at, and what they are.
    count: usize,
    what: &'static str,
    problems: Vec<String>,
}

/// The rule's result and note. A rule that found nothing to look at, or
/// couldn't look, is an error and never a pass.
pub fn run(rule: Rule, root: &Path, log: Option<&Path>) -> (ResultStatus, String) {
    let checked = match check(rule, root, log) {
        Ok(checked) => checked,
        Err(e) => return (ResultStatus::Error, format!("couldn't check: {e:#}")),
    };
    let Checked {
        count,
        what,
        problems,
    } = checked;
    if count == 0 {
        return (ResultStatus::Error, format!("found no {what} to check"));
    }
    if problems.is_empty() {
        return (ResultStatus::Pass, format!("{count} {what} checked"));
    }
    let more = match problems.len().saturating_sub(NAMED) {
        0 => String::new(),
        more => format!("; and {more} more"),
    };
    let named = problems[..problems.len().min(NAMED)].join("; ");
    (ResultStatus::Fail, format!("{named}{more}"))
}

fn check(rule: Rule, root: &Path, log: Option<&Path>) -> Result<Checked> {
    match rule {
        Rule::BackupInventory => backup_inventory::check(root),
        Rule::LandingRecord => landing_record::check(log),
    }
}

/// EVL-010: a rule one of the project's evals names doesn't hold on this
/// tree, so its requirement would turn red once the change lands. Only for
/// the rules that read nothing but files.
pub fn findings(root: &Path, project: &str) -> Result<Vec<Finding>> {
    let path = format!("{project}/{EVALS}");
    // A file that doesn't parse is EVL-009's.
    let Some(Ok(file)) = read_optional(&root.join(&path))?.map(|text| parse_evals(&text)) else {
        return Ok(Vec::new());
    };
    let mut findings = Vec::new();
    for eval in &file.evals {
        let Kind::Rule { rule } = eval.kind else {
            continue;
        };
        if !rule.reads_only_files() {
            continue;
        }
        let (status, note) = run(rule, root, None);
        if status != ResultStatus::Pass {
            findings.push(Finding {
                code: Some("EVL-010"),
                path: path.clone(),
                line: None,
                message: format!("rule eval `{}` doesn't hold: {note}", eval.id),
            });
        }
    }
    Ok(findings)
}
