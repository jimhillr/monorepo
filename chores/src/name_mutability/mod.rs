//! `chores name-mutability`: every name can change
//! (standards/docs/name-mutability.md, standards decision 0048).
//!
//! Reads every tracked `wrangler.toml` for the names Cloudflare won't
//! change in place (Worker and Pages project names, D1 databases, R2
//! buckets, queues) and every resource record, and fails:
//!
//!   NAM-202  a fixed name that isn't a resource ID
//!            (`jhr-<type>-<lifecycle>-<8 Crockford base32>`) and isn't in
//!            the baseline, or an ID whose type doesn't match the resource;
//!   NAM-203  an ID without a record, a record whose ID isn't in use, two
//!            records with one ID, a record file not named after its ID,
//!            a record that doesn't parse or has no purpose, and two
//!            `wrangler.toml` files that deploy one Worker, Pages project
//!            or Container application;
//!   NAM-207  a baseline entry no longer in use (delete its lines: the
//!            baseline only shrinks);
//!   NAM-209  a lifecycle code that isn't `p`, `s`, `d` or `l` and a rank,
//!            and a record whose `type` or `lifecycle` differs from its ID.
//!
//! `chores resource-id new` prints a fresh ID that no record holds.

mod ids;
mod records;
mod scan;
#[cfg(test)]
mod tests;

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::fs;
use std::path::Path;
use std::process::Command;

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

use records::RecordFile;
pub use scan::FixedName;

/// The baseline of fixed names made before the rule (NAM-207).
pub const BASELINE: &str = "standards/fixed-names.toml";

#[derive(Debug, clap::Args)]
pub struct Args {
    /// Print JSON instead of text.
    #[arg(long)]
    pub json: bool,
}

#[derive(Debug, clap::Args)]
pub struct IdArgs {
    #[command(subcommand)]
    pub action: IdAction,
}

#[derive(Debug, clap::Subcommand)]
pub enum IdAction {
    /// Print a fresh resource ID, `jhr-<type>-<lifecycle>-<id>`, that no
    /// resource record or wrangler.toml uses yet.
    New {
        /// The two-letter resource type: db, os, kv, qu, sv, ca, lg or sc.
        #[arg(long = "type")]
        kind: String,
        /// The lifecycle code, such as p1 (primary production) or s1.
        #[arg(long)]
        lifecycle: String,
    },
}

#[derive(Debug, Default, Deserialize)]
struct Baseline {
    #[serde(default)]
    names: Vec<FixedName>,
}

/// One problem.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Finding {
    pub rule: &'static str,
    pub message: String,
}

/// The result of the check.
#[derive(Debug, Default, Serialize)]
pub struct Report {
    pub findings: Vec<Finding>,
    /// Fixed names that are resource IDs with a record.
    pub ids: usize,
    /// Baseline names still in use, to move to an ID.
    pub baselined: usize,
}

impl Report {
    pub fn ok(&self) -> bool {
        self.findings.is_empty()
    }
}

fn check_name(n: &FixedName, ids: &BTreeMap<&str, &str>, findings: &mut Vec<Finding>) -> bool {
    let mut add = |rule, message| findings.push(Finding { rule, message });
    let what = format!("{} names {} `{}`", n.file, n.resource.label(), n.name);
    let id = match ids::parse(&n.name) {
        Ok(id) => id,
        Err(e) => {
            add(
                e.rule,
                format!(
                    "{what}, which is a fixed name and not a resource ID: {}. Name it \
                     with `chores resource-id new --type {} --lifecycle p1` and add its \
                     record (standards/docs/name-mutability.md)",
                    e.why,
                    n.resource.id_type()
                ),
            );
            return false;
        }
    };
    if id.kind != n.resource.id_type() {
        add(
            "NAM-202",
            format!(
                "{what}, whose type is `{}`; a {} is `{}`",
                id.kind,
                n.resource.label(),
                n.resource.id_type()
            ),
        );
    }
    if ids.contains_key(n.name.as_str()) {
        true
    } else {
        add(
            "NAM-203",
            format!(
                "{what}, which has no record; add <project>/docs/resources/{}.toml saying \
                 what it is for",
                n.name
            ),
        );
        false
    }
}

fn check_record(file: &RecordFile, used: &BTreeSet<&str>, findings: &mut Vec<Finding>) {
    let mut add = |rule, message| findings.push(Finding { rule, message });
    let path = &file.path;
    let r = match &file.record {
        Ok(r) => r,
        Err(e) => {
            add("NAM-203", format!("{path} is not a resource record: {e}"));
            return;
        }
    };
    if records::stem(path) != r.id {
        add(
            "NAM-203",
            format!("{path} holds `{}`; name the file after its ID", r.id),
        );
    }
    if r.purpose.trim().is_empty() {
        add(
            "NAM-203",
            format!("{path} doesn't say what `{}` is for", r.id),
        );
    }
    match ids::parse(&r.id) {
        Err(e) => add(e.rule, format!("{path}: `{}`: {}", r.id, e.why)),
        Ok(id) => {
            if r.kind != id.kind {
                add(
                    "NAM-209",
                    format!(
                        "{path} says type `{}`, but its ID says `{}`",
                        r.kind, id.kind
                    ),
                );
            }
            if r.lifecycle != id.lifecycle {
                add(
                    "NAM-209",
                    format!(
                        "{path} says lifecycle `{}`, but its ID says `{}`; a resource \
                         keeps its lifecycle for life (NAM-210)",
                        r.lifecycle, id.lifecycle
                    ),
                );
            }
        }
    }
    if !used.contains(r.id.as_str()) {
        add(
            "NAM-203",
            format!(
                "{path}: `{}` is not named in any wrangler.toml; delete the record once the \
                 resource is retired",
                r.id
            ),
        );
    }
}

/// Two files that deploy one resource: each deploy would replace the
/// other's. Databases, buckets and queues may be bound from several files.
fn check_one_owner(names: &[FixedName], findings: &mut Vec<Finding>) {
    let mut owners: BTreeMap<(scan::Resource, &str), &str> = BTreeMap::new();
    for n in names.iter().filter(|n| n.resource.has_one_owner()) {
        match owners.get(&(n.resource, n.name.as_str())) {
            Some(first) if *first != n.file => findings.push(Finding {
                rule: "NAM-203",
                message: format!(
                    "{} and {first} both claim {} `{}`, so each deploy would replace the \
                     other's; give one its own with `chores resource-id new`",
                    n.file,
                    n.resource.label(),
                    n.name
                ),
            }),
            Some(_) => {}
            None => {
                owners.insert((n.resource, &n.name), &n.file);
            }
        }
    }
}

/// Check the names in use against the baseline and the records.
pub fn compare(names: &[FixedName], baseline: &[FixedName], records: &[RecordFile]) -> Report {
    let mut report = Report::default();
    let mut ids: BTreeMap<&str, &str> = BTreeMap::new();
    for file in records {
        if let Ok(r) = &file.record
            && let Some(first) = ids.insert(r.id.as_str(), file.path.as_str())
        {
            report.findings.push(Finding {
                rule: "NAM-203",
                message: format!("{} and {first} both hold `{}`", file.path, r.id),
            });
        }
    }
    for n in names {
        if baseline.contains(n) {
            report.baselined += 1;
        } else if check_name(n, &ids, &mut report.findings) {
            report.ids += 1;
        }
    }
    check_one_owner(names, &mut report.findings);
    for b in baseline.iter().filter(|b| !names.contains(b)) {
        report.findings.push(Finding {
            rule: "NAM-207",
            message: format!(
                "{BASELINE} lists {} `{}` in {}, which no longer names it; delete its entry \
                 (the baseline only shrinks)",
                b.resource.label(),
                b.name,
                b.file
            ),
        });
    }
    let used: BTreeSet<&str> = names.iter().map(|n| n.name.as_str()).collect();
    for file in records {
        check_record(file, &used, &mut report.findings);
    }
    report
}

fn tracked(root: &Path, pattern: &str) -> Result<Vec<String>> {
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

fn read(root: &Path, path: &str) -> Result<String> {
    fs::read_to_string(root.join(path)).with_context(|| format!("reading {path}"))
}

/// Every fixed name in the tracked `wrangler.toml` files.
pub fn names_in_use(root: &Path) -> Result<Vec<FixedName>> {
    let mut names = Vec::new();
    for file in tracked(root, "*wrangler.toml")? {
        names.extend(scan::fixed_names(&file, &read(root, &file)?)?);
    }
    names.sort();
    Ok(names)
}

/// Every tracked resource record.
fn record_files(root: &Path) -> Result<Vec<RecordFile>> {
    tracked(root, "*docs/resources/*.toml")?
        .into_iter()
        .filter(|p| records::is_record_path(p))
        .map(|p| Ok(records::parse(&p, &read(root, &p)?)))
        .collect()
}

/// Check the repo at `root`.
pub fn check(root: &Path) -> Result<Report> {
    let text = read(root, BASELINE)?;
    let baseline: Baseline =
        toml::from_str(&text).with_context(|| format!("parsing {BASELINE}"))?;
    Ok(compare(
        &names_in_use(root)?,
        &baseline.names,
        &record_files(root)?,
    ))
}

/// The report as audit lines.
pub fn render(report: &Report) -> String {
    let mut out = String::new();
    for f in &report.findings {
        let _ = writeln!(out, "error[{}] {}", f.rule, f.message);
    }
    if report.ok() {
        let _ = writeln!(
            out,
            "name-mutability: ok ({} resource IDs; {} fixed names left in {BASELINE})",
            report.ids, report.baselined
        );
    }
    out
}

/// Run the check and print it. Returns whether it passed.
pub fn run(root: &Path, args: &Args) -> Result<bool> {
    let report = check(root)?;
    if args.json {
        println!("{}", serde_json::to_string_pretty(&report)?);
    } else {
        print!("{}", render(&report));
    }
    Ok(report.ok())
}

/// Run `chores resource-id`.
pub fn run_id(root: &Path, args: &IdArgs) -> Result<()> {
    let IdAction::New { kind, lifecycle } = &args.action;
    let mut taken: BTreeSet<String> = names_in_use(root)?.into_iter().map(|n| n.name).collect();
    for file in record_files(root)? {
        if let Ok(r) = file.record {
            taken.insert(r.id);
        }
        taken.insert(records::stem(&file.path).to_string());
    }
    let id = ids::fresh(kind, lifecycle, &|id| taken.contains(id), &mut |bytes| {
        getrandom::fill(bytes).map_err(|e| anyhow::anyhow!("random bytes: {e}"))
    })?;
    println!("{id}");
    Ok(())
}
