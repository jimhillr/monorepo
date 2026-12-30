//! `chores next-task`: pick the next issue the way the `start-a-new-task`
//! skill orders them.
//!
//! 0. `user-hazard` issues, wherever they are: someone who uses a live
//!    product can be harmed today, so they go ahead of the product share too.
//! 1. `priority` issues in the root `issues/` folder. The audit allows none
//!    there (ISS-006), so this is only a safety net for a stray one.
//! 2. `priority` issues of each focus project in `genai/priorities.toml`
//!    (genai decision 0002), highest usage first.
//! 3. Any other `priority` issue, then backlog issues (root first, then the
//!    focus projects by usage, then the rest by name).
//! 4. `polish` issues, in that same project order, once nothing above is
//!    left (Jim, 2026-12-26: "do most valuable work first without churning on
//!    polish").
//!
//! Within a group, issues sort by project, epic, phase, `order` and path, so
//! an epic's earliest phase and lowest order come first; a named phase
//! with no number sorts after the numbered ones. Human tasks,
//! `agent-ignore` issues and held projects are never picked; a `low` project
//! gives only its `priority` fixes and its user hazards.
//!
//! To-dos order each other too (Jim, 2026-12-26, [`crate::issue_links`]):
//! one that waits for an open to-do (`blocked_by`) or that a planned
//! migration will make unnecessary (`replaced_by`) is held back, and what
//! it waits for takes its place in the order when that is earlier.
//!
//! Batch (Jim, 2026-12-30: "we should try to do more than 1 todo per PR",
//! "a part of the same project"): each pick also names the next to-dos of its
//! project, to finish in the same PR. One that waits only for others in the
//! batch counts, so an epic's phases go together. A user hazard goes alone,
//! because it shouldn't wait for other work.
//!
//! Product share (Jim, 2026-11-28): when the product plane's share of
//! recent work (threads working now and PRs merged in the last week, against
//! the dev and shared planes, see [`crate::planes`]) is under half, each pick takes the first qualifying
//! product issue in that order instead, if there is one. A soft heuristic:
//! with no product issue left it falls back to the plain order, and product
//! polish never goes ahead of another plane's more valuable issue.

use std::fmt::Write as _;
use std::fs;
use std::path::Path;

use anyhow::Result;
use serde::Serialize;

use crate::issue_links::Links;
use crate::issues::{self, Issue, ProjectLists};
use crate::planes::{self, Balance, Plane};
use crate::priorities;

/// What to leave out and how many to pick.
#[derive(Debug, Default)]
pub struct Options {
    /// Only issues of these projects (a top-level folder, or a path prefix
    /// such as `cahokia/web`). `repo` means the root `issues/` folder.
    pub projects: Vec<String>,
    /// Skip these projects or epics: work another thread already has.
    pub exclude: Vec<String>,
    /// Skip these issue files (paths from the repo root), such as ones an
    /// open PR already deletes.
    pub skip: Vec<String>,
    /// How many to pick. With more than one, each pick is from a different
    /// project (or, in the root folder, a different epic).
    pub count: usize,
    /// How many to-dos of one project go in one PR, the pick included (0
    /// and 1: only the pick).
    pub batch: usize,
    /// Projects (or `epic:` names, `repo`) of the threads working now, one
    /// entry per thread, for the product share.
    pub working: Vec<String>,
    /// Days of `main` history to count merged PRs over (0: none).
    pub days: u32,
    /// Turn the product share off and use the plain order.
    pub no_balance: bool,
}

#[derive(Debug, Serialize)]
pub struct Pick {
    pub issue: Issue,
    /// Which project or epic this pick takes; pass it to `--exclude` to
    /// keep another thread off it.
    pub key: String,
    /// The plane of the pick's project (`standards/docs/planes.md`).
    pub plane: Plane,
    /// Why it was chosen, in words.
    pub reason: String,
    /// What this to-do unblocks or replaces, in words.
    pub links: Vec<String>,
    /// The project's next to-dos, for the same PR.
    pub batch: Vec<Together>,
    /// The folder's README.md, when it has one.
    pub readme: Option<String>,
    /// The README section named after the issue's epic.
    pub epic_notes: Option<String>,
}

/// A to-do to finish in the same PR as its pick.
#[derive(Debug, Serialize)]
pub struct Together {
    pub path: String,
    pub priority: String,
    pub kind: String,
    /// The first line of its text.
    pub summary: String,
}

/// A `TODO` or `FIX` comment, the last place to look.
#[derive(Debug, Serialize)]
pub struct Todo {
    pub path: String,
    pub line: usize,
    pub text: String,
}

/// A to-do that would qualify, held back by an open one it names.
#[derive(Debug, Serialize)]
pub struct Held {
    pub path: String,
    pub blocked_by: Vec<String>,
    pub replaced_by: Vec<String>,
}

#[derive(Debug, Serialize)]
pub struct Outcome {
    pub picks: Vec<Pick>,
    /// To-dos left out because they wait for others.
    pub held: Vec<Held>,
    /// The split by plane before these picks, when balancing.
    pub balance: Option<Balance>,
    /// Only filled when no issue file qualified.
    pub todos: Vec<Todo>,
}

pub fn run(root: &Path, options: &Options) -> Result<Outcome> {
    let lists = priorities::project_lists(root)?;
    let all = issues::load(root)?;
    let balance = (options.projects.is_empty() && !options.no_balance).then(|| {
        let mut b = Balance::default();
        planes::count_working(root, &options.working, &mut b);
        if options.days > 0 {
            planes::count_merged(root, options.days, &mut b);
        }
        b
    });
    let plane = |i: &Issue| planes::plane(root, i.project());
    let mut picks = pick_balanced(&all, &lists, options, balance.clone(), &plane);
    for p in &mut picks {
        let readme = format!("{}/README.md", p.issue.folder());
        if let Ok(text) = fs::read_to_string(root.join(&readme)) {
            p.epic_notes = p
                .issue
                .epic_name()
                .and_then(|e| issues::epic_notes(&text, e));
            p.readme = Some(readme);
        }
    }
    let held = held(&all, &lists, options);
    let todos = if picks.is_empty() {
        find_todos(root, &lists, options)?
    } else {
        Vec::new()
    };
    Ok(Outcome {
        picks,
        held,
        balance,
        todos,
    })
}

/// The ordering key: (group, rank within the group's project list).
fn group(issue: &Issue, lists: &ProjectLists) -> (usize, usize, String) {
    let project = issue.project();
    let listed = project.and_then(|p| lists.priority.iter().position(|l| l == p));
    let name = project.unwrap_or("").to_string();
    let (place, rank) = match (project, listed) {
        (None, _) => (0, 0),
        (Some(_), Some(i)) => (1, i),
        (Some(_), None) => (2, 0),
    };
    // Three groups a level: `user-hazard` 0 to 2, `priority` 3 to 5,
    // `backlog` 6 to 8, `polish` 9 to 11.
    (issue.level() * 3 + place, rank, name)
}

/// The first of the `priority` groups; those before it are `user-hazard`.
const PRIORITY: usize = 3;
/// The first of the `polish` groups.
const POLISH: usize = 9;

fn reason(issue: &Issue, lists: &ProjectLists) -> String {
    let (g, i, name) = group(issue, lists);
    let level = issues::PRIORITIES[issue.level()];
    match g % 3 {
        0 => format!("{level} issue in the root issues/ folder"),
        1 => format!("{level} issue of focus project #{} ({name})", i + 1),
        _ => format!("{level} issue of {name}"),
    }
}

/// An agent issue in a project Jim lets agents work, whatever it waits for.
fn workable(issue: &Issue, lists: &ProjectLists) -> bool {
    let listed = |names: &[String]| {
        issue
            .project()
            .is_some_and(|p| names.iter().any(|n| n == p))
    };
    !issue.is_human()
        && !issue.has_tag("agent-ignore")
        && matches!(issue.kind.as_str(), "todo" | "fix")
        && !listed(&lists.on_hold)
        // A low project gives only its priority fixes (genai decision 0002)
        // and what can harm its users today.
        && (!listed(&lists.low)
            || issue.priority == issues::USER_HAZARD
            || (issue.kind == "fix" && issue.priority == "priority"))
}

/// Whether the caller's filters let this issue through.
fn wanted(issue: &Issue, options: &Options) -> bool {
    (options.projects.is_empty() || options.projects.iter().any(|p| matches_project(issue, p)))
        && !excluded(issue, &options.exclude)
        && !options
            .skip
            .iter()
            .any(|s| s.trim_start_matches("./") == issue.path)
}

/// The issues that qualify but for a to-do or migration they wait for.
fn held(all: &[Issue], lists: &ProjectLists, options: &Options) -> Vec<Held> {
    let links = Links::new(all);
    let owned = |paths: Vec<&str>| paths.into_iter().map(str::to_string).collect();
    all.iter()
        .filter(|i| workable(i, lists) && wanted(i, options))
        .map(|i| Held {
            path: i.path.clone(),
            blocked_by: owned(links.blockers(i)),
            replaced_by: owned(links.replacements(i)),
        })
        .filter(|h| !h.blocked_by.is_empty() || !h.replaced_by.is_empty())
        .collect()
}

/// What a pick means for the to-dos linked with it.
fn link_notes(issue: &Issue, links: &Links) -> Vec<String> {
    let mut notes = Vec::new();
    let unblocks = links.unblocks(&issue.path);
    if !unblocks.is_empty() {
        notes.push(format!("unblocks {}", unblocks.join(", ")));
    }
    let replaces = links.replaces(&issue.path);
    if !replaces.is_empty() {
        notes.push(format!(
            "replaces {}: delete each one this finishes in the same PR",
            replaces.join(", ")
        ));
    }
    if links.replacement_finished(issue) {
        notes.push(format!(
            "its replacement is finished ({}): check whether anything is left to fix, and if not, just delete this file",
            issue.replaced_by.join(", ")
        ));
    }
    notes
}

/// The project or epic a pick takes up.
pub fn key(issue: &Issue) -> String {
    match issue.project() {
        Some(p) => p.to_string(),
        None => match issue.epic_name() {
            Some(e) => format!("epic:{e}"),
            None => format!("repo:{}", issue.path),
        },
    }
}

fn matches_project(issue: &Issue, wanted: &str) -> bool {
    let wanted = wanted.trim_end_matches('/');
    match issue.project() {
        None => wanted == "repo" || wanted == "issues",
        Some(_) => issue.path.starts_with(&format!("{wanted}/")),
    }
}

fn excluded(issue: &Issue, exclude: &[String]) -> bool {
    let key = key(issue);
    exclude.iter().any(|e| {
        let e = e.trim();
        e == key
            || matches_project(issue, e)
            || issue
                .epic_name()
                .is_some_and(|epic| epic.eq_ignore_ascii_case(e.trim_start_matches("epic:")))
    })
}

/// The plain order, with no product share.
#[cfg(test)]
pub fn pick(all: &[Issue], lists: &ProjectLists, options: &Options) -> Vec<Pick> {
    pick_balanced(all, lists, options, None, &|_| Plane::Dev)
}

fn candidates<'a>(
    all: &'a [Issue],
    lists: &ProjectLists,
    options: &Options,
    links: &Links,
    ranks: &Ranks,
) -> Vec<&'a Issue> {
    let mut candidates: Vec<&Issue> = all
        .iter()
        .filter(|i| workable(i, lists) && wanted(i, options))
        .filter(|i| links.blockers(i).is_empty() && links.replacements(i).is_empty())
        .collect();
    candidates.sort_by_cached_key(|i| order(i, ranks));
    candidates
}

type Order = (Option<(usize, usize)>, String, String, u64, u64, String);

fn order(i: &Issue, ranks: &Ranks) -> Order {
    (
        ranks.get(i.path.as_str()).map(|(rank, _)| *rank),
        i.project().unwrap_or("").to_string(),
        i.epic_name().unwrap_or("").to_string(),
        // A named phase without a number ("Eval engine: ...") follows
        // the numbered ones, which usually come first in its plan.
        i.phase().unwrap_or(u64::MAX),
        i.order.unwrap_or(u64::MAX),
        i.path.clone(),
    )
}

/// The next to-dos of the pick's project, in the pick order, up to
/// `options.batch` with the pick itself.
fn batch(
    all: &[Issue],
    lists: &ProjectLists,
    options: &Options,
    links: &Links,
    ranks: &Ranks,
    pick: &Issue,
) -> Vec<Together> {
    let mut same: Vec<&Issue> = all
        .iter()
        .filter(|i| i.path != pick.path && key(i) == key(pick))
        .filter(|i| workable(i, lists) && wanted(i, options))
        .filter(|i| links.replacements(i).is_empty())
        .collect();
    same.sort_by_cached_key(|i| order(i, ranks));
    let mut taken: Vec<&Issue> = vec![pick];
    while taken.len() < options.batch {
        // Again from the top: the last one taken may free an earlier one.
        let next = same.iter().position(|i| {
            links
                .blockers(i)
                .iter()
                .all(|b| taken.iter().any(|t| t.path == *b))
        });
        let Some(next) = next else { break };
        taken.push(same.remove(next));
    }
    taken
        .iter()
        .skip(1)
        .map(|i| Together {
            path: i.path.clone(),
            priority: i.priority.clone(),
            kind: i.kind.clone(),
            summary: i
                .body
                .lines()
                .map(str::trim)
                .find(|l| !l.is_empty())
                .unwrap_or_default()
                .to_string(),
        })
        .collect()
}

/// Each to-do's (group, place in the focus list), after what waits for it
/// has lifted it, and the to-do that rank came from.
type Ranks<'a> = std::collections::BTreeMap<&'a str, ((usize, usize), &'a str)>;

/// Picks in the plain order, except that while `balance` says products
/// are under half, each pick is the first product issue left (if any, and
/// never polish while another plane has a more valuable issue, and never
/// ahead of a user hazard).
/// Each pick then counts as a working thread in its plane.
pub fn pick_balanced(
    all: &[Issue],
    lists: &ProjectLists,
    options: &Options,
    mut balance: Option<Balance>,
    plane: &dyn Fn(&Issue) -> Plane,
) -> Vec<Pick> {
    let links = Links::new(all);
    let ranks: Ranks = links.ranks(|i| {
        workable(i, lists).then(|| {
            let (group, place, _) = group(i, lists);
            (group, place)
        })
    });
    let candidates = candidates(all, lists, options, &links, &ranks);
    let group_of = |i: &Issue| ranks.get(i.path.as_str()).map(|((group, _), _)| *group);
    let is_polish = |i: &Issue| group_of(i).is_some_and(|g| g >= POLISH);
    let is_hazard = |i: &Issue| group_of(i).is_some_and(|g| g < PRIORITY);
    let count = options.count.max(1);
    let mut picks: Vec<Pick> = Vec::new();
    while picks.len() < count {
        let free = |i: &&&Issue| !picks.iter().any(|p| p.key == key(i));
        let first = candidates.iter().find(free);
        let wants_product = balance.as_ref().is_some_and(Balance::wants_product)
            && !first.is_some_and(|f| is_hazard(f));
        let preferred = if wants_product {
            candidates
                .iter()
                .filter(free)
                .find(|i| plane(i) == Plane::Product)
                .filter(|i| !is_polish(i) || first.is_some_and(|f| is_polish(f)))
        } else {
            None
        };
        let Some(issue) = preferred.or(first) else {
            break;
        };
        let s = plane(issue);
        let mut why = reason(issue, lists);
        if let Some((_, from)) = ranks.get(issue.path.as_str())
            && *from != issue.path
        {
            let _ = write!(why, ", first because {from} waits for it");
        }
        if let (Some(b), Some(f)) = (&balance, first)
            && wants_product
        {
            let share = b.product_share().unwrap_or(0.0) * 100.0;
            if s != Plane::Product {
                why.push_str(" (no product issue left to prefer, polish aside)");
            } else if f.path == issue.path {
                let _ = write!(
                    why,
                    "; first in order and a product issue (product at {share:.0}%)"
                );
            } else {
                let _ = write!(
                    why,
                    "; product preferred over {} (product at {share:.0}%, under the 50% floor)",
                    f.path
                );
            }
        }
        if let Some(b) = &mut balance {
            b.add_working(s);
        }
        picks.push(Pick {
            reason: why,
            key: key(issue),
            plane: s,
            issue: (*issue).clone(),
            links: link_notes(issue, &links),
            batch: if is_hazard(issue) {
                Vec::new()
            } else {
                batch(all, lists, options, &links, &ranks, issue)
            },
            readme: None,
            epic_notes: None,
        });
    }
    picks
}

/// `TODO` and `FIX` comments in code, skipping `agent-ignore` ones,
/// Markdown, on-hold projects and build output. At most `count` (min 5).
fn find_todos(root: &Path, lists: &ProjectLists, options: &Options) -> Result<Vec<Todo>> {
    let mut out = Vec::new();
    let limit = options.count.max(5);
    scan(root, root, lists, options, limit, &mut out)?;
    Ok(out)
}

const CODE: &[&str] = &[
    "rs", "ts", "tsx", "js", "mjs", "sh", "toml", "yml", "yaml", "py", "css", "html",
];
const MARKERS: &[&str] = &["// ", "# ", "/* ", "<!-- ", "-- ", "* "];

fn scan(
    root: &Path,
    dir: &Path,
    lists: &ProjectLists,
    options: &Options,
    limit: usize,
    out: &mut Vec<Todo>,
) -> Result<()> {
    let mut entries: Vec<_> = fs::read_dir(dir)?.filter_map(Result::ok).collect();
    entries.sort_by_key(std::fs::DirEntry::file_name);
    for entry in entries {
        if out.len() >= limit {
            return Ok(());
        }
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().into_owned();
        let rel = issues::relative(root, &path);
        let top = rel.split('/').next().unwrap_or("");
        if dir == root
            && (lists.on_hold.iter().chain(&lists.low).any(|h| h == top)
                || options.exclude.iter().any(|e| e == top)
                || (!options.projects.is_empty() && !options.projects.iter().any(|p| p == top)))
        {
            continue;
        }
        if entry.file_type()?.is_dir() {
            if !(name.starts_with('.')
                || name == "target"
                || name == "node_modules"
                || name == "dist")
            {
                scan(root, &path, lists, options, limit, out)?;
            }
            continue;
        }
        let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
        if !CODE.contains(&ext) {
            continue;
        }
        let Ok(text) = fs::read_to_string(&path) else {
            continue;
        };
        for (n, line) in text.lines().enumerate() {
            if out.len() >= limit {
                break;
            }
            let t = line.trim_start();
            let hit = MARKERS.iter().any(|m| {
                t.strip_prefix(m.trim_end()).is_some_and(|rest| {
                    let rest = rest.trim_start();
                    rest.starts_with("TODO") || rest.starts_with("FIX")
                })
            });
            if hit && !t.contains("agent-ignore") {
                out.push(Todo {
                    path: rel.clone(),
                    line: n + 1,
                    text: t.to_string(),
                });
            }
        }
    }
    Ok(())
}

/// The plain-text report agents read.
pub fn render(outcome: &Outcome) -> String {
    let mut s = String::new();
    if outcome.picks.is_empty() {
        for h in &outcome.held {
            let _ = writeln!(s, "Held back: {}", describe_held(h));
        }
    }
    if outcome.picks.is_empty() && outcome.todos.is_empty() {
        s.push_str(
            "No issue qualifies. Investigate the codebase and record a few real issues \
             (start-a-new-task step 1.5).\n",
        );
        return s;
    }
    if outcome.picks.is_empty() {
        s.push_str("No issue file qualifies. TODO/FIX comments to work instead:\n");
        for t in &outcome.todos {
            let _ = writeln!(s, "- {}:{}: {}", t.path, t.line, t.text);
        }
        return s;
    }
    if let Some(b) = &outcome.balance {
        let _ = writeln!(s, "Product share: {}\n", b.describe());
    }
    for (n, p) in outcome.picks.iter().enumerate() {
        let i = &p.issue;
        let _ = writeln!(s, "{}. {}", n + 1, i.path);
        let _ = writeln!(
            s,
            "   {} {} | {} | {} | key: {}",
            i.priority,
            i.kind.to_uppercase(),
            p.plane.id(),
            p.reason,
            p.key
        );
        if let Some(epic) = &i.epic {
            let order = i.order.map(|o| format!(", order {o}")).unwrap_or_default();
            let _ = writeln!(s, "   epic: {epic}{order}");
        }
        if !i.tags.is_empty() {
            let _ = writeln!(s, "   tags: {}", i.tags.join(", "));
        }
        for note in &p.links {
            let _ = writeln!(s, "   {note}");
        }
        if let Some(readme) = &p.readme {
            let _ = writeln!(s, "   folder notes: {readme}");
        }
        s.push('\n');
        for line in i.body.lines() {
            let _ = writeln!(s, "   {line}");
        }
        if let Some(notes) = &p.epic_notes {
            s.push_str("\n   Epic notes from the folder README:\n");
            for line in notes.lines() {
                let _ = writeln!(s, "   > {line}");
            }
        }
        if !p.batch.is_empty() {
            s.push_str("   Finish these in the same PR too (same project):\n");
            for t in &p.batch {
                let _ = writeln!(
                    s,
                    "   - {} ({} {}): {}",
                    t.path,
                    t.priority,
                    t.kind.to_uppercase(),
                    t.summary
                );
            }
        }
        s.push('\n');
    }
    if !outcome.held.is_empty() {
        let replaced = outcome
            .held
            .iter()
            .filter(|h| !h.replaced_by.is_empty())
            .count();
        let _ = writeln!(
            s,
            "Held back: {} waiting for another to-do, {replaced} that a planned migration replaces (--json lists them).",
            outcome.held.len() - replaced
        );
    }
    s
}

fn describe_held(held: &Held) -> String {
    if held.replaced_by.is_empty() {
        format!("{} waits for {}", held.path, held.blocked_by.join(", "))
    } else {
        format!(
            "{} is replaced by {}",
            held.path,
            held.replaced_by.join(", ")
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn issue(path: &str, priority: &str, extra: &str) -> Issue {
        let text = format!(
            "---\nkind: todo\npriority: {priority}\n{extra}added: 2026-11-27\n---\n\nDo {path}.\n"
        );
        issues::parse(path, &text).expect("front matter")
    }

    fn lists() -> ProjectLists {
        ProjectLists {
            priority: vec!["sparkhill".into(), "cookbook".into()],
            low: vec!["psy_ents".into()],
            on_hold: vec!["luggage".into()],
        }
    }

    fn paths(picks: &[Pick]) -> Vec<&str> {
        picks.iter().map(|p| p.issue.path.as_str()).collect()
    }

    fn all() -> Vec<Issue> {
        vec![
            issue("pane/issues/p.md", "priority", ""),
            issue("cookbook/issues/c.md", "priority", ""),
            issue("sparkhill/webapp/issues/s.md", "priority", ""),
            issue("issues/r.md", "priority", ""),
            issue("issues/b.md", "backlog", ""),
            issue("luggage/issues/l.md", "priority", ""),
            issue("homer/issues/h.md", "backlog", ""),
            issue("issues/human/x.md", "priority", ""),
            issue("bogan/issues/i.md", "priority", "tags: [agent-ignore]\n"),
        ]
    }

    #[test]
    fn follows_the_skill_order() {
        let opts = Options {
            count: 10,
            ..Options::default()
        };
        assert_eq!(
            paths(&pick(&all(), &lists(), &opts)),
            vec![
                "issues/r.md",
                "sparkhill/webapp/issues/s.md",
                "cookbook/issues/c.md",
                "pane/issues/p.md",
                "issues/b.md",
                "homer/issues/h.md",
            ]
        );
    }

    #[test]
    fn polish_comes_after_every_other_issue() {
        let mut all = all();
        all.push(issue("sparkhill/issues/spacing.md", "polish", ""));
        all.push(issue("account/issues/wording.md", "polish", ""));
        // Polish that something valuable waits for is no longer polish.
        all.push(issue("zeta/issues/rename.md", "polish", ""));
        all.push(issue(
            "zeta/issues/feature.md",
            "backlog",
            "blocked_by: [zeta/issues/rename.md]\n",
        ));
        let opts = Options {
            count: 10,
            ..Options::default()
        };
        // Blue Eel's polish waits although its project comes first.
        let skip = vec!["sparkhill/webapp/issues/s.md".to_string()];
        let picks = pick(&all, &lists(), &Options { skip, ..opts });
        assert_eq!(
            paths(&picks),
            vec![
                "issues/r.md",
                "cookbook/issues/c.md",
                "pane/issues/p.md",
                "issues/b.md",
                "homer/issues/h.md",
                "zeta/issues/rename.md",
                "sparkhill/issues/spacing.md",
                "account/issues/wording.md",
            ]
        );
        assert_eq!(
            picks[6].reason,
            "polish issue of focus project #1 (sparkhill)"
        );
    }

    #[test]
    fn a_user_hazard_comes_before_everything() {
        let mut all = all();
        all.push(issue("zeta/issues/hazard.md", "user-hazard", ""));
        all.push(issue(
            "psy_ents/issues/hazard.md",
            "user-hazard",
            "blocked_by: [homer/issues/h.md]\n",
        ));
        // Held projects stay held, whatever the level.
        all.push(issue("luggage/issues/hazard.md", "user-hazard", ""));
        let opts = Options {
            count: 3,
            ..Options::default()
        };
        // Products are behind, but a hazard in another plane goes first.
        let behind = Balance {
            working: planes::Counts {
                product: 0,
                dev: 3,
                shared: 2,
            },
            ..Balance::default()
        };
        let picks = pick_balanced(&all, &lists(), &opts, Some(behind), &product_side);
        assert_eq!(
            paths(&picks),
            vec![
                "homer/issues/h.md",
                "zeta/issues/hazard.md",
                "sparkhill/webapp/issues/s.md",
            ]
        );
        assert!(
            picks[0]
                .reason
                .contains("first because psy_ents/issues/hazard.md waits for it")
        );
        assert_eq!(picks[1].reason, "user-hazard issue of zeta");
    }

    #[test]
    fn a_pick_brings_the_next_to_dos_of_its_project() {
        let all = vec![
            issue("pane/issues/a.md", "priority", ""),
            issue(
                "pane/issues/b.md",
                "backlog",
                "blocked_by: [pane/issues/a.md]\n",
            ),
            issue("pane/issues/c.md", "backlog", ""),
            issue(
                "pane/issues/d.md",
                "backlog",
                "blocked_by: [homer/issues/h.md]\n",
            ),
            issue("pane/issues/e.md", "polish", ""),
            issue("homer/issues/h.md", "backlog", "tags: [agent-ignore]\n"),
            issue("zeta/issues/hazard.md", "user-hazard", ""),
            issue("zeta/issues/z.md", "backlog", ""),
        ];
        let with = |batch: usize, skip: &[&str]| {
            let opts = Options {
                count: 2,
                batch,
                skip: skip.iter().map(ToString::to_string).collect(),
                ..Options::default()
            };
            let picks = pick(&all, &lists(), &opts);
            let of = |n: usize| -> Vec<String> {
                picks[n].batch.iter().map(|t| t.path.clone()).collect()
            };
            assert_eq!(paths(&picks), ["zeta/issues/hazard.md", "pane/issues/a.md"]);
            assert!(of(0).is_empty(), "a user hazard goes alone");
            of(1)
        };
        assert!(with(0, &[]).is_empty());
        assert!(with(1, &[]).is_empty());
        assert_eq!(with(3, &[]), ["pane/issues/b.md", "pane/issues/c.md"]);
        assert_eq!(
            with(9, &["pane/issues/c.md"]),
            ["pane/issues/b.md", "pane/issues/e.md"]
        );
    }

    #[test]
    fn a_low_project_gives_only_priority_fixes() {
        let fix = issues::parse(
            "psy_ents/issues/f.md",
            "---\nkind: fix\npriority: priority\nadded: 2026-12-08\n---\n\nFix it.\n",
        )
        .expect("front matter");
        let all = vec![
            issue("psy_ents/issues/a.md", "priority", ""),
            issue("psy_ents/issues/b.md", "backlog", ""),
            fix,
        ];
        let opts = Options {
            count: 3,
            ..Options::default()
        };
        assert_eq!(
            paths(&pick(&all, &lists(), &opts)),
            vec!["psy_ents/issues/f.md"]
        );
    }

    #[test]
    fn earliest_phase_and_lowest_order_first() {
        let all = vec![
            issue(
                "issues/b.md",
                "priority",
                "epic: \"Cost / Phase 2: x\"\norder: 10\n",
            ),
            issue(
                "issues/a.md",
                "priority",
                "epic: \"Cost / Phase 1: y\"\norder: 20\n",
            ),
            issue(
                "issues/c.md",
                "priority",
                "epic: \"Cost / Phase 1: y\"\norder: 10\n",
            ),
        ];
        let picks = pick(&all, &lists(), &Options::default());
        assert_eq!(paths(&picks), vec!["issues/c.md"]);
        assert_eq!(picks[0].key, "epic:Cost");
    }

    #[test]
    fn unnumbered_phase_comes_after_numbered_ones() {
        let all = vec![
            issue(
                "pane/issues/rate.md",
                "priority",
                "epic: \"Review / Eval engine: feedback\"\norder: 260\n",
            ),
            issue(
                "pane/issues/access.md",
                "priority",
                "epic: \"Review / Phase 3: live data\"\norder: 110\n",
            ),
        ];
        let picks = pick(&all, &lists(), &Options::default());
        assert_eq!(paths(&picks), vec!["pane/issues/access.md"]);
    }

    #[test]
    fn one_pick_per_project_and_exclusions() {
        let mut all = all();
        all.push(issue("cookbook/web/issues/w.md", "priority", ""));
        let opts = Options {
            count: 3,
            exclude: vec!["sparkhill".into()],
            ..Options::default()
        };
        assert_eq!(
            paths(&pick(&all, &lists(), &opts)),
            vec!["issues/r.md", "cookbook/issues/c.md", "pane/issues/p.md"]
        );
    }

    #[test]
    fn scoped_to_a_project_and_skips() {
        let opts = Options {
            projects: vec!["cookbook".into()],
            ..Options::default()
        };
        assert_eq!(
            paths(&pick(&all(), &lists(), &opts)),
            vec!["cookbook/issues/c.md"]
        );
        let opts = Options {
            projects: vec!["cookbook".into()],
            skip: vec!["cookbook/issues/c.md".into()],
            ..Options::default()
        };
        assert!(pick(&all(), &lists(), &opts).is_empty());
        let opts = Options {
            projects: vec!["repo".into()],
            exclude: vec!["epic:Nope".into()],
            ..Options::default()
        };
        assert_eq!(paths(&pick(&all(), &lists(), &opts)), vec!["issues/r.md"]);
    }

    #[test]
    fn holds_back_what_waits_and_lifts_what_it_waits_for() {
        let mut all = all();
        all.push(issue(
            "sparkhill/issues/fix.md",
            "priority",
            "replaced_by: [zeta/issues/move-2.md]\n",
        ));
        all.push(issue(
            "zeta/issues/move-2.md",
            "backlog",
            "blocked_by: [zeta/issues/move-1.md]\n",
        ));
        all.push(issue("zeta/issues/move-1.md", "backlog", ""));
        // A held project lifts nothing.
        all.push(issue(
            "luggage/issues/l2.md",
            "priority",
            "blocked_by: [homer/issues/h.md]\n",
        ));
        let opts = Options {
            count: 10,
            ..Options::default()
        };
        let picks = pick(&all, &lists(), &opts);
        assert_eq!(
            paths(&picks),
            vec![
                "issues/r.md",
                "sparkhill/webapp/issues/s.md",
                "zeta/issues/move-1.md",
                "cookbook/issues/c.md",
                "pane/issues/p.md",
                "issues/b.md",
                "homer/issues/h.md",
            ]
        );
        assert!(
            picks[2]
                .reason
                .contains("first because sparkhill/issues/fix.md waits for it")
        );
        assert_eq!(picks[2].links, vec!["unblocks zeta/issues/move-2.md"]);
        let held = held(&all, &lists(), &opts);
        assert_eq!(
            held.iter().map(describe_held).collect::<Vec<_>>(),
            vec![
                "sparkhill/issues/fix.md is replaced by zeta/issues/move-2.md",
                "zeta/issues/move-2.md waits for zeta/issues/move-1.md",
            ]
        );

        // Once the first step closes, the migration is next, and once that
        // closes, the fix comes back to be checked and deleted.
        all.retain(|i| i.path != "zeta/issues/move-1.md");
        let picks = pick(&all, &lists(), &opts);
        assert_eq!(picks[2].issue.path, "zeta/issues/move-2.md");
        assert!(picks[2].links[0].starts_with("replaces sparkhill/issues/fix.md"));
        all.retain(|i| i.path != "zeta/issues/move-2.md");
        let picks = pick(&all, &lists(), &opts);
        assert_eq!(picks[1].issue.path, "sparkhill/issues/fix.md");
        assert!(picks[1].links[0].starts_with("its replacement is finished"));
    }

    #[test]
    fn says_what_is_held_when_nothing_is_left() {
        let outcome = Outcome {
            picks: Vec::new(),
            held: vec![Held {
                path: "a/issues/x.md".into(),
                blocked_by: vec!["issues/human/h.md".into()],
                replaced_by: Vec::new(),
            }],
            balance: None,
            todos: Vec::new(),
        };
        let text = render(&outcome);
        assert!(text.starts_with("Held back: a/issues/x.md waits for issues/human/h.md\n"));
        assert!(text.contains("No issue qualifies."));
    }

    fn product_side(i: &Issue) -> Plane {
        match i.project() {
            Some("cookbook" | "sparkhill" | "homer") => Plane::Product,
            _ => Plane::Dev,
        }
    }

    #[test]
    fn prefers_product_while_products_are_under_half() {
        let opts = Options {
            count: 4,
            ..Options::default()
        };
        // 1 product thread and 3 dev-plane ones: 25%.
        let balance = Balance {
            working: planes::Counts {
                product: 1,
                dev: 3,
                shared: 0,
            },
            ..Balance::default()
        };
        let picks = pick_balanced(&all(), &lists(), &opts, Some(balance), &product_side);
        // Products first until the share reaches half (3 of 6), then the
        // plain order resumes with the root priority issue.
        assert_eq!(
            paths(&picks),
            vec![
                "sparkhill/webapp/issues/s.md",
                "cookbook/issues/c.md",
                "issues/r.md",
                "homer/issues/h.md",
            ]
        );
        assert!(
            picks[0]
                .reason
                .contains("product preferred over issues/r.md")
        );
        assert_eq!(picks[2].plane, Plane::Dev);
    }

    #[test]
    fn plain_order_when_products_are_at_half_or_unknown() {
        let opts = Options {
            count: 2,
            ..Options::default()
        };
        let even = Balance {
            working: planes::Counts {
                product: 2,
                dev: 1,
                shared: 1,
            },
            ..Balance::default()
        };
        let plain = vec!["issues/r.md", "sparkhill/webapp/issues/s.md"];
        assert_eq!(
            paths(&pick_balanced(
                &all(),
                &lists(),
                &opts,
                Some(even),
                &product_side
            )),
            plain
        );
        assert_eq!(
            paths(&pick_balanced(
                &all(),
                &lists(),
                &opts,
                Some(Balance::default()),
                &product_side
            )),
            plain
        );
    }

    #[test]
    fn falls_back_to_other_planes_when_no_product_issue_is_left() {
        let only_other = vec![
            issue("issues/r.md", "priority", ""),
            issue("pane/issues/p.md", "backlog", ""),
        ];
        let behind = Balance {
            working: planes::Counts {
                product: 0,
                dev: 3,
                shared: 2,
            },
            ..Balance::default()
        };
        let opts = Options {
            count: 2,
            ..Options::default()
        };
        let picks = pick_balanced(&only_other, &lists(), &opts, Some(behind), &product_side);
        assert_eq!(paths(&picks), vec!["issues/r.md", "pane/issues/p.md"]);
        assert!(picks[0].reason.contains("no product issue left"));
    }

    #[test]
    fn product_polish_never_goes_ahead_of_valuable_work() {
        let mut all = vec![
            issue("cookbook/issues/spacing.md", "polish", ""),
            issue("pane/issues/p.md", "backlog", ""),
        ];
        let behind = Balance {
            working: planes::Counts {
                product: 0,
                dev: 3,
                shared: 2,
            },
            ..Balance::default()
        };
        let first = |all: &[Issue]| {
            let opts = Options::default();
            let picks = pick_balanced(all, &lists(), &opts, Some(behind.clone()), &product_side);
            picks[0].issue.path.clone()
        };
        assert_eq!(first(&all), "pane/issues/p.md");
        // Among polish alone, products still come first.
        all[1] = issue("issues/z.md", "polish", "");
        assert_eq!(first(&all), "cookbook/issues/spacing.md");
    }

    #[test]
    fn falls_back_to_todo_comments() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let root = dir.path();
        fs::create_dir_all(root.join("issues"))?;
        fs::write(root.join("issues/README.md"), "# Issues\n")?;
        fs::create_dir_all(root.join("genai"))?;
        fs::write(
            root.join("genai/priorities.toml"),
            "[split]\nproduct = 50\n[spikes]\nproduct = 5\nother = 5\n[[project]]\nname = \"luggage\"\nstatus = \"hold\"\n",
        )?;
        fs::create_dir_all(root.join("homer/src"))?;
        fs::create_dir_all(root.join("luggage/src"))?;
        fs::write(
            root.join("homer/src/lib.rs"),
            "fn a() {}\n// TODO (agent-generated): validate input\n// TODO (agent-ignore): leave\nlet todo = 1;\n",
        )?;
        fs::write(root.join("luggage/src/lib.rs"), "// FIX: on hold\n")?;
        let outcome = run(root, &Options::default())?;
        assert!(outcome.picks.is_empty());
        assert_eq!(outcome.todos.len(), 1);
        assert_eq!(outcome.todos[0].path, "homer/src/lib.rs");
        assert_eq!(outcome.todos[0].line, 2);
        assert!(render(&outcome).contains("homer/src/lib.rs:2"));
        Ok(())
    }

    #[test]
    fn reads_epic_notes_from_the_folder_readme() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let root = dir.path();
        fs::create_dir_all(root.join("issues"))?;
        fs::write(
            root.join("issues/README.md"),
            "# Issues\n\n# Epic notes\n\n## Cost check\n\nSee the plan.\n",
        )?;
        fs::write(
            root.join("issues/x.md"),
            "---\nkind: fix\npriority: priority\nepic: \"Cost check / Phase 3: strict\"\norder: 10\nadded: 2026-11-27\n---\n\nMake it strict.\n",
        )?;
        let outcome = run(root, &Options::default())?;
        assert_eq!(outcome.picks.len(), 1);
        assert_eq!(
            outcome.picks[0].epic_notes.as_deref(),
            Some("See the plan.")
        );
        let text = render(&outcome);
        assert!(text.contains("1. issues/x.md"));
        assert!(text.contains("priority FIX | dev | priority issue in the root issues/ folder"));
        assert!(text.contains("   Make it strict."));
        assert!(text.contains("   > See the plan."));
        Ok(())
    }
}
