//! Walks a checkout of the repo and builds a [`Snapshot`] with the parsers
//! in [`crate::parse`].

use std::fs;
use std::path::{Path, PathBuf};

use cost_model::{COST_FILE, CostFile, LimitsFile, Month, Radar};
use pane_model::backlog::Backlog;
use pane_model::costs::{
    Costs, ProjectCosts, build_costs, build_history, months_ending, shared_cents,
};
use pane_model::repo_health::RepoHealth;
use pane_model::signoff::{self, SignOff};
use pane_model::{DeliverableKind, Project, Snapshot, WorkKind, WorkSource};

use crate::{blame, halves, merged, parse, resources};

/// pane's traffic-light thresholds, from the repo root.
pub const HEALTH_TOML: &str = "pane/health.toml";

/// The vendor blips and their monthly budgets.
pub const RADAR: &str = "standards/radar/radar.json";
/// The free limits and our budgets inside them.
pub const LIMITS: &str = "standards/radar/limits.toml";

/// Directories never walked: build output, dependencies and git's own.
const SKIP_DIRS: &[&str] = &["target", "node_modules", "dist"];

/// The plane of the top-level project `path` is in, from that project's
/// `docs/project.toml`; `None` when it has no such file or names no plane.
fn plane_of(root: &Path, path: &str) -> Option<String> {
    #[derive(serde::Deserialize)]
    struct ProjectToml {
        plane: Option<String>,
    }
    let top = path.split('/').next().unwrap_or(path);
    let text = fs::read_to_string(root.join(top).join("docs/project.toml")).ok()?;
    toml::from_str::<ProjectToml>(&text).ok()?.plane
}

/// Build a snapshot of the checkout at `root`.
pub fn build(root: &Path, commit: &str, taken_at: &str) -> Result<Snapshot, String> {
    let root_mise = read(&root.join("mise.toml"))?;
    let roots = parse::config_roots(&root_mise)?;
    let lists = parse::root_lists(
        &read_optional(&root.join("genai/priorities.toml")),
        taken_at.get(..10).unwrap_or(taken_at),
    );

    let mut snapshot = Snapshot::new(commit, taken_at);
    let health = root.join(HEALTH_TOML);
    if health.exists() {
        snapshot.thresholds = parse::health_thresholds(&read(&health)?)?;
    }
    for path in &roots {
        let dir = root.join(path);
        let mise = read_optional(&dir.join("mise.toml"));
        let deploy_url = parse::deploy_url(&mise);
        if let Some(url) = &deploy_url {
            snapshot.deliverables.push(parse::live_site(path, url));
        }
        if let Some(tag) = parse::release_tag(&mise) {
            let top = path.split('/').next().unwrap_or(path);
            snapshot.resources.declare(
                "release",
                &tag,
                pane_model::resources::Declared::Iac,
                (top, &format!("{path}/mise.toml")),
            );
            // Asset names start with the Cargo package name; fall back to
            // the folder name for a project without one.
            let package = parse::package_name(&read_optional(&dir.join("Cargo.toml")))
                .unwrap_or_else(|| path.rsplit('/').next().unwrap_or(path).to_owned());
            snapshot
                .deliverables
                .push(parse::release(path, &tag, &package));
        }
        snapshot.projects.push(Project {
            path: path.clone(),
            kind: parse::project_kind(&mise).unwrap_or_else(|| "unknown".to_owned()),
            deploy_url,
            summary: parse::readme_summary(&read_optional(&dir.join("README.md"))),
            status: lists.status_of(path),
            plane: plane_of(root, path),
        });
    }

    for file in all_files(root)? {
        let rel = relative(root, &file)?;
        let project = parse::owning_project(&rel, &roots);
        let name = rel.rsplit('/').next().unwrap_or(&rel);
        let ext = name.rsplit_once('.').map(|(_, e)| e).unwrap_or("");
        if name == "wrangler.toml" {
            let top = rel.split('/').next().unwrap_or_default();
            resources::wrangler(&mut snapshot.resources, &rel, top, &read(&file)?)?;
        } else if resources::is_infra_stack(&rel) {
            resources::infra_stack(&mut snapshot.resources, &rel, &read(&file)?)?;
        }
        let issue_kind = parse::issue_file_kind(&rel);
        if issue_kind == Some(parse::IssueFile::Work) {
            snapshot
                .work_items
                .extend(parse::issue_file(&rel, project, &read(&file)?));
        } else if issue_kind == Some(parse::IssueFile::Human) {
            let mut issue = parse::human_issue_file(&rel, &read(&file)?);
            if let Some(issue) = &mut issue {
                // The filter offers only the snapshot's projects, so a task
                // naming any other is Repo-wide rather than never shown.
                issue.project = issue
                    .project
                    .take()
                    .filter(|p| roots.iter().any(|r| pane_model::scope::top_level(r) == p));
            }
            snapshot.human_issues.extend(issue);
        } else if let Some(kind) = parse::doc_kind(&rel) {
            let contents = read(&file)?;
            if kind == DeliverableKind::Retro {
                snapshot.retros.push(parse::retro(&rel, project, &contents));
            }
            snapshot
                .deliverables
                .push(parse::doc_deliverable(kind, &rel, project, &contents));
        } else if parse::CODE_EXTENSIONS.contains(&ext) {
            // Skip files that aren't UTF-8 rather than failing the snapshot.
            if let Ok(contents) = fs::read_to_string(&file) {
                snapshot
                    .work_items
                    .extend(parse::code_comments(&rel, project, &contents));
            }
        }
    }

    // Age each FIX comment by the commit that added its line. TODOs don't
    // need an age, and there are few FIXes, so this stays cheap. A shallow
    // clone can't date old lines, so they stay unknown there.
    let blame = !blame::is_shallow(root);
    for item in &mut snapshot.work_items {
        if blame && item.kind == WorkKind::Fix && item.source == WorkSource::CodeComment {
            item.added = blame::line_date(root, &item.file, item.line);
        }
    }

    let rotation = read_optional(&root.join(parse::REVIEWS_DIR).join("README.md"));
    snapshot.reviews = parse::reviews(&rotation);
    for review in &mut snapshot.reviews {
        // A deck that isn't there yet (its PR not merged) has no scorecard.
        review.scorecard = parse::scorecard(&read_optional(&root.join(&review.path)));
        review.signoffs = signoffs(root, review.folder())?;
    }
    snapshot
        .deliverables
        .extend(snapshot.reviews.iter().map(parse::review_deliverable));
    snapshot.backlog = Backlog::build(
        &snapshot.work_items,
        snapshot.human_issues.len(),
        |p| halves::half(root, p),
        |p| lists.status_of(p),
    );
    snapshot.priorities = crate::priorities::page(
        root,
        read_if_exists(&root.join(pane_model::priorities::PATH))?.as_deref(),
        &snapshot.backlog,
        |p| halves::half(root, p),
    );
    if let Some(text) = read_if_exists(&root.join(resources::RESOURCES_TOML))? {
        resources::entries(&mut snapshot.resources, &text)?;
    }
    snapshot.resources.sort();
    snapshot.costs = costs(root, &roots, taken_at)?;
    snapshot.scale = crate::scale::page(root, &roots)?;
    let month = taken_month(taken_at)?;
    if let Some(&since) = months_ending(month, HISTORY_MONTHS).first() {
        snapshot.landed = merged::folders(root, since).unwrap_or_default();
    }
    snapshot.repo_health = repo_health(root)?;
    snapshot.settings = crate::settings::all(root)?;
    Ok(snapshot)
}

/// The sign-offs in `docs/reviews/<folder>/signoffs/`, oldest first, each
/// feedback item open while its issue file is still there. A sign-off that
/// doesn't parse fails the snapshot, so a bad one is caught in CI rather
/// than shown as unreviewed.
pub fn signoffs(root: &Path, folder: &str) -> Result<Vec<SignOff>, String> {
    let dir = root
        .join(parse::REVIEWS_DIR)
        .join(folder)
        .join(signoff::SIGNOFFS_DIR);
    if !dir.is_dir() {
        return Ok(Vec::new());
    }
    let mut found = Vec::new();
    for entry in fs::read_dir(&dir).map_err(|e| format!("{}: {e}", dir.display()))? {
        let file = entry.map_err(|e| format!("{}: {e}", dir.display()))?.path();
        let rel = relative(root, &file)?;
        if signoff::signoff_folder(&rel).is_none() {
            continue;
        }
        let mut s = signoff::parse(&rel, &read(&file)?)?;
        for item in &mut s.feedback {
            item.open = item.issue.as_ref().is_some_and(|i| root.join(i).is_file());
        }
        found.push(s);
    }
    found.sort_by(|a, b| a.path.cmp(&b.path));
    Ok(found)
}

/// The repo health badges, the same file the README's tables are written
/// from. A checkout without it (a test fixture) has none; one that doesn't
/// parse fails the snapshot, so pane never shows fewer badges than the
/// README.
pub fn repo_health(root: &Path) -> Result<RepoHealth, String> {
    let path = root.join(pane_model::repo_health::SOURCE);
    if !path.exists() {
        return Ok(RepoHealth::default());
    }
    toml::from_str(&read(&path)?).map_err(|e| format!("{}: {e}", path.display()))
}

/// Every project's `docs/cost.toml` with the radar's budgets and the free
/// limits, for the month of `taken_at`. A project without a cost file is
/// left out; one that doesn't parse, or a radar or limits file that doesn't,
/// fails the snapshot, so a bad file never reaches pane as missing money. A
/// checkout without `standards/radar/` (a test fixture) gets no budgets or
/// limits.
pub fn costs(root: &Path, roots: &[String], taken_at: &str) -> Result<Costs, String> {
    let month = taken_month(taken_at)?;
    let radar = match read_if_exists(&root.join(RADAR))? {
        Some(text) => cost_model::parse_radar(&text).map_err(|e| format!("{RADAR}: {e}"))?,
        None => Radar::default(),
    };
    let limits = match read_if_exists(&root.join(LIMITS))? {
        Some(text) => cost_model::parse_limits(&text).map_err(|e| format!("{LIMITS}: {e}"))?,
        None => LimitsFile::default(),
    };
    let mut files: Vec<(&str, CostFile, String)> = Vec::new();
    for project in roots {
        let rel = format!("{project}/{COST_FILE}");
        if let Some(text) = read_if_exists(&root.join(&rel))? {
            let file = cost_model::parse_cost_file(&text).map_err(|e| format!("{rel}: {e}"))?;
            files.push((project, file, text));
        }
    }
    let parsed: Vec<(&str, &CostFile)> = files.iter().map(|(p, f, _)| (*p, f)).collect();
    let mut costs = build_costs(month, &parsed, &radar, &limits);
    for (project, (_, _, text)) in costs.projects.iter_mut().zip(&files) {
        set_lines(project, text);
    }

    // The Money page's twelve months, for the top-level projects.
    let months = months_ending(month, HISTORY_MONTHS);
    let top: Vec<&str> = roots
        .iter()
        .map(String::as_str)
        .filter(|r| !r.contains('/'))
        .collect();
    let merged = months
        .first()
        .and_then(|&since| merged::by_month(root, since, &top.iter().copied().collect()));
    let rows: Vec<(&str, Option<&CostFile>)> = top
        .iter()
        .map(|&p| (p, parsed.iter().find(|(q, _)| *q == p).map(|(_, f)| *f)))
        .collect();
    costs.history_from_git = merged.is_some();
    costs.history = build_history(
        &months,
        &rows,
        shared_cents(&radar),
        &merged.unwrap_or_default(),
    );
    Ok(costs)
}

/// The month of `taken_at`.
fn taken_month(taken_at: &str) -> Result<Month, String> {
    taken_at
        .get(..7)
        .ok_or_else(|| format!("taken at `{taken_at}` doesn't start with YYYY-MM"))?
        .parse()
        .map_err(|e| format!("taken at `{taken_at}`: {e}"))
}

/// How many months the Money page charts.
pub const HISTORY_MONTHS: u32 = 12;

/// Give each service, cost and revenue line of `project` the line of its
/// header in `text`, its `docs/cost.toml`, so pane links to it.
fn set_lines(project: &mut ProjectCosts, text: &str) {
    let services = parse::table_lines(text, "service");
    for (s, line) in project.services.iter_mut().zip(services) {
        s.line = line;
    }
    let costs = parse::table_lines(text, "cost");
    for (c, line) in project.costs.iter_mut().zip(costs) {
        c.line = line;
    }
    let revenue = parse::table_lines(text, "revenue");
    for (r, line) in project.revenue.iter_mut().zip(revenue) {
        r.line = line;
    }
}

/// Every file under `root`, sorted, skipping hidden directories and
/// [`SKIP_DIRS`].
pub fn all_files(root: &Path) -> Result<Vec<PathBuf>, String> {
    let mut found = Vec::new();
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let entries = fs::read_dir(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
        for entry in entries {
            let entry = entry.map_err(|e| format!("{}: {e}", dir.display()))?;
            let path = entry.path();
            let name = entry.file_name();
            let name = name.to_string_lossy();
            let file_type = entry
                .file_type()
                .map_err(|e| format!("{}: {e}", path.display()))?;
            if file_type.is_dir() {
                if !name.starts_with('.') && !SKIP_DIRS.contains(&name.as_ref()) {
                    stack.push(path);
                }
            } else if file_type.is_file() {
                found.push(path);
            }
        }
    }
    found.sort();
    Ok(found)
}

pub(crate) fn relative(root: &Path, path: &Path) -> Result<String, String> {
    let rel = path
        .strip_prefix(root)
        .map_err(|_| format!("{} is outside {}", path.display(), root.display()))?;
    Ok(rel
        .components()
        .map(|c| c.as_os_str().to_string_lossy())
        .collect::<Vec<_>>()
        .join("/"))
}

fn read(path: &Path) -> Result<String, String> {
    fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))
}

/// The file's contents, `None` when it doesn't exist, an error otherwise.
pub(crate) fn read_if_exists(path: &Path) -> Result<Option<String>, String> {
    match fs::read_to_string(path) {
        Ok(text) => Ok(Some(text)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(format!("{}: {e}", path.display())),
    }
}

fn read_optional(path: &Path) -> String {
    fs::read_to_string(path).unwrap_or_default()
}

/// The audit findings in `file` (the saved output of `mise run //:audit`),
/// each given its project from the snapshot's config roots. `None`, with a
/// warning, when the audit didn't finish (no closing `audit: ...` line), so
/// pane shows Standards as not run rather than clean. A file that can't be
/// read fails the snapshot.
pub fn audit(file: &Path, snapshot: &Snapshot) -> Result<Option<pane_model::audit::Audit>, String> {
    let output = read(file)?;
    let roots: Vec<String> = snapshot.projects.iter().map(|p| p.path.clone()).collect();
    let audit = pane_model::audit::parse(&output, &roots);
    if audit.is_none() {
        eprintln!(
            "pane_snapshot: {} has no closing `audit:` line; Standards stays grey",
            file.display()
        );
    }
    Ok(audit)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_sub_project_has_its_top_level_projects_plane() -> Result<(), Box<dyn std::error::Error>> {
        let root = std::env::temp_dir().join(format!("pane-plane-of-{}", std::process::id()));
        fs::create_dir_all(root.join("bear_down/docs"))?;
        fs::create_dir_all(root.join("old/docs"))?;
        fs::write(
            root.join("bear_down/docs/project.toml"),
            "name = \"bear_down\"\nplane = \"product\"\nkind = \"app\"\n",
        )?;
        fs::write(root.join("old/docs/project.toml"), "name = \"old\"\n")?;
        assert_eq!(plane_of(&root, "bear_down").as_deref(), Some("product"));
        assert_eq!(plane_of(&root, "bear_down/web").as_deref(), Some("product"));
        assert_eq!(plane_of(&root, "old"), None);
        assert_eq!(plane_of(&root, "missing"), None);
        fs::remove_dir_all(&root)?;
        Ok(())
    }
}
