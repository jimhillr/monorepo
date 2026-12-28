//! `chores priorities`: Jim's work priorities from `genai/priorities.toml`
//! (genai decision 0002, format in `genai/docs/priorities.md`). Prints a
//! table per half (product and other work) with each project's usage
//! target, actual share, outstanding work and weeks to finish; `--json`
//! for pane; `--check` for the audit (the per-half caps, ISS-007: the links
//! between to-dos, and ISS-008: hazards to users).
//!
//! It also gives `chores next-task` its project lists: focus projects by
//! usage, low ones and held ones.

pub mod model;
pub mod report;

use std::path::Path;

use anyhow::{Result, bail};
use model::{Priorities, Status};

use crate::hazard;
use crate::issue_links::Links;
use crate::issues::{self, ProjectLists};
use crate::new_issue::today;
use crate::planes::{self, Half};

#[derive(Debug, clap::Args)]
pub struct Args {
    /// Check the file (values, statuses, the per-half caps) and the links
    /// between to-dos (`blocked_by`, `replaced_by`), and that a fix naming a
    /// hazard to users has `priority: user-hazard`, and exit 1 on an error, printing nothing else. The audit runs this.
    #[arg(long)]
    pub check: bool,
    /// Print JSON instead of the tables.
    #[arg(long)]
    pub json: bool,
    /// Projects (or `repo`, `epic:<name>`) of the threads working now, one
    /// entry per thread. Comma separated or repeated.
    #[arg(long, value_delimiter = ',')]
    pub working: Vec<String>,
    /// Days of `main` history to count merged PRs over (0 for none).
    #[arg(long, default_value_t = 7)]
    pub days: u32,
    /// How many threads a full week of usage buys, for weeks to finish.
    #[arg(long, default_value_t = 60)]
    pub threads_a_week: u32,
}

fn side_in(root: &Path) -> impl Fn(&str) -> Half + '_ {
    move |n: &str| {
        if n == report::REPO {
            Half::Other
        } else {
            planes::half(root, Some(n))
        }
    }
}

pub fn run(root: &Path, args: &Args) -> Result<()> {
    let Some(p) = Priorities::load(root)? else {
        bail!("{} not found", model::PATH);
    };
    let side = side_in(root);
    let day = today();
    let all = issues::load(root)?;
    if args.check {
        for w in p.warnings(root, &day) {
            println!("warning[PRI-002] {}: {w}", model::PATH);
        }
        let errors = p.errors(&side);
        for e in &errors {
            println!("error[PRI-001] {}: {e}", model::PATH);
        }
        let links = Links::new(&all).errors();
        for e in &links {
            println!("error[ISS-007] {e}");
        }
        let hazards = hazard::errors(&all);
        for e in &hazards {
            println!("error[ISS-008] {e}");
        }
        let count = errors.len() + links.len() + hazards.len();
        if count > 0 {
            bail!("work priorities: {count} error(s)");
        }
        return Ok(());
    }
    let merged = report::merged_by_project(root, args.days);
    let r = report::build(
        &p,
        &all,
        &report::Inputs {
            today: &day,
            working: &args.working,
            merged: &merged,
            days: args.days,
            threads_a_week: args.threads_a_week.max(1),
        },
        &side,
    );
    if args.json {
        println!("{}", serde_json::to_string_pretty(&r)?);
    } else {
        print!("{}", report::render(&r));
    }
    Ok(())
}

/// The lists `next-task` orders and filters by, from the file as it reads
/// on `today`: focus projects by usage (highest first, file order on a
/// tie), then the low and held ones. No file gives empty lists.
pub fn lists(p: Option<&Priorities>, today: &str) -> ProjectLists {
    let mut lists = ProjectLists::default();
    let Some(p) = p else {
        return lists;
    };
    let mut focus: Vec<(u32, usize, &str)> = Vec::new();
    for (i, e) in p.projects.iter().enumerate() {
        match e.status_on(today) {
            Status::Focus(u) => focus.push((u, i, &e.name)),
            Status::Low => lists.low.push(e.name.clone()),
            Status::Hold => lists.on_hold.push(e.name.clone()),
            Status::Active => {}
        }
    }
    focus.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
    lists.priority = focus.into_iter().map(|(_, _, n)| n.to_string()).collect();
    lists
}

/// [`lists`] for the repo at `root`, today.
pub fn project_lists(root: &Path) -> Result<ProjectLists> {
    Ok(lists(Priorities::load(root)?.as_ref(), &today()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lists_order_focus_by_usage() {
        let p = Priorities::parse(
            "[split]\nproduct = 50\n[spikes]\nproduct = 5\nother = 5\n\
             [[project]]\nname = \"cookbook\"\nusage = 8\n\
             [[project]]\nname = \"bear_down\"\nusage = 20\n\
             [[project]]\nname = \"cost\"\nusage = 20\n\
             [[project]]\nname = \"homer\"\nstatus = \"low\"\n\
             [[project]]\nname = \"luggage\"\nstatus = \"hold\"\nuntil = 2026-12-01\n",
        )
        .unwrap();
        let l = lists(Some(&p), "2026-12-08");
        assert_eq!(l.priority, vec!["bear_down", "cost", "cookbook"]);
        assert_eq!(l.low, vec!["homer"]);
        assert!(l.on_hold.is_empty(), "until passed, so luggage is active");
        assert!(lists(None, "2026-12-08").priority.is_empty());
    }
}
