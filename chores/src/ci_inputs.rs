//! Which projects' inputs differ between two commits, for
//! [`ci_passes`](crate::ci_passes): which files changed, which projects
//! they reach, and when a change reaches every project.

use std::collections::BTreeSet;
use std::io::Write as _;
use std::path::Path;
use std::process::{Command, Stdio};

use anyhow::{Context, Result, bail};

use crate::ci_passes::{PROJECTS_WORKFLOW, Target, WORKFLOW, git};

/// Files that decide what CI runs or whether a pass is reused. A change to
/// one makes every earlier pass stale.
const DEFINITION: &[&str] = &[
    WORKFLOW,
    PROJECTS_WORKFLOW,
    ".github/workflows/push-main.yml",
    "chores/src/ci_inputs.rs",
    "chores/src/ci_passes.rs",
    "chores/src/ci_reuse.rs",
    "chores/src/main_deploy.rs",
];

/// Paths outside every project that no project's `mise run ci` reads: the
/// audit, the hooks, editors and the other forge use them. A project that
/// does read one says so on an `# affected-by:` line. Anything else outside
/// a project makes every pass stale.
const OUTSIDE_CI: &[&str] = &[
    ".agents/",
    ".claude/",
    ".github/",
    ".gitignore",
    ".gitlab-ci.yml",
    ".gitleaks.toml",
    ".gitleaksignore",
    ".typos.toml",
    ".vscode/",
    "docs/",
    "issues/",
    "lefthook.yml",
];

/// Projects whose inputs differ.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Stale {
    /// Every one, and why.
    All(String),
    Projects(BTreeSet<String>),
}

impl Stale {
    pub fn has(&self, project: &str) -> bool {
        match self {
            Self::All(_) => true,
            Self::Projects(p) => p.contains(project),
        }
    }
}

/// What changed between what a run tested and the target.
pub struct Changed {
    pub files: BTreeSet<String>,
    /// The commit the target is compared with.
    pub from: String,
}

/// Whether a change touches CI's own definition, by the files it changes.
/// Such a change never reuses an earlier push's pass.
pub fn defines_ci(root: &Path, from: &str, to: &str) -> Result<bool> {
    let files = diff(root, from, to)?;
    Ok(files.iter().any(|f| defines(root, f)))
}

/// A definition file, or a script the project jobs' workflow names.
fn defines(root: &Path, file: &str) -> bool {
    if DEFINITION.contains(&file) {
        return true;
    }
    let Some(script) = file.strip_prefix("standards/scripts/") else {
        return false;
    };
    // An unreadable workflow counts as naming every script.
    std::fs::read_to_string(root.join(PROJECTS_WORKFLOW)).map_or(true, |w| w.contains(script))
}

/// Projects the changed files touch, by `affected.sh --changed-only
/// --deploy` (sites built from the whole repo are always stale), after the
/// cases that make every project stale.
pub fn stale(target: &Target<'_>, changed: &Changed) -> Result<Stale> {
    let root = target.root;
    let projects = project_dirs(root)?;
    for file in &changed.files {
        if defines(root, file) {
            return Ok(Stale::All(format!("`{file}` changed")));
        }
        let outside = !projects.iter().any(|p| inside(file, p));
        let known = OUTSIDE_CI.iter().any(|k| inside(file, k)) || file.ends_with(".md");
        let list_only = file == "mise.toml" && only_project_list(root, &changed.from, target)?;
        if outside && !known && !list_only {
            return Ok(Stale::All(format!(
                "`{file}`, outside every project, changed"
            )));
        }
    }
    let mut files = changed.files.clone();
    files.extend(scripts_naming(root, &files)?);
    files.extend(under_manifests(&files, &projects));
    let hit = affected(root, &files)?;
    // Every project's job runs the evals CLI (`mise run perf`).
    if hit.contains("evals") {
        return Ok(Stale::All("the evals CLI changed".to_string()));
    }
    Ok(Stale::Projects(hit))
}

/// Whether `file` is `dir` or in it.
fn inside(file: &str, dir: &str) -> bool {
    let dir = dir.trim_end_matches('/');
    file == dir || file.strip_prefix(dir).is_some_and(|r| r.starts_with('/'))
}

/// Whether the root `mise.toml` differs only in its list of projects, which
/// a new project adds a line to and no project's own tasks read.
fn only_project_list(root: &Path, from: &str, target: &Target<'_>) -> Result<bool> {
    let read = |rev: &str| -> Result<toml::Table> {
        let text = git(root, &["show", &format!("{rev}:mise.toml")])?;
        let mut table: toml::Table = toml::from_str(&text).context("parsing mise.toml")?;
        if let Some(toml::Value::Table(list)) = table.get_mut("monorepo") {
            list.remove("config_roots");
        }
        Ok(table)
    };
    Ok(match (read(from), read(target.commit)) {
        (Ok(a), Ok(b)) => a == b,
        _ => false,
    })
}

/// A changed Cargo, toolchain or `evals.toml` file also reaches the projects
/// in folders below it (a workspace's members share its lockfile, and
/// `mise run perf` reads a product's budgets), which `affected.sh`
/// doesn't follow: name a file in each.
fn under_manifests(files: &BTreeSet<String>, projects: &BTreeSet<String>) -> Vec<String> {
    let names = [
        "Cargo.toml",
        "Cargo.lock",
        "rust-toolchain.toml",
        "config.toml",
        "evals.toml",
    ];
    files
        .iter()
        .filter_map(|f| f.rsplit_once('/'))
        .filter(|(_, name)| names.contains(name))
        .map(|(dir, _)| dir.strip_suffix("/.cargo").unwrap_or(dir))
        .flat_map(|dir| projects.iter().filter(move |p| inside(p, dir)))
        .map(|p| format!("{p}/Cargo.toml"))
        .collect()
}

/// Shared scripts that name a changed one, over and over: a project runs
/// the changed script through them.
fn scripts_naming(root: &Path, files: &BTreeSet<String>) -> Result<BTreeSet<String>> {
    const DIR: &str = "standards/scripts/";
    let mut open: Vec<String> = files
        .iter()
        .filter_map(|f| f.strip_prefix(DIR).map(str::to_string))
        .collect();
    let mut found = BTreeSet::new();
    if open.is_empty() {
        return Ok(found);
    }
    let mut texts = Vec::new();
    for entry in std::fs::read_dir(root.join(DIR)).context("reading standards/scripts")? {
        let path = entry?.path();
        if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
            let text = std::fs::read_to_string(&path).unwrap_or_default();
            texts.push((name.to_string(), text));
        }
    }
    while let Some(script) = open.pop() {
        for (name, text) in &texts {
            if text.contains(&script) && found.insert(format!("{DIR}{name}")) {
                open.push(name.clone());
            }
        }
    }
    Ok(found)
}

fn affected(root: &Path, files: &BTreeSet<String>) -> Result<BTreeSet<String>> {
    let mut child = Command::new("bash")
        .arg("standards/scripts/affected.sh")
        .args(["--changed-only", "--deploy", "--files"])
        .current_dir(root)
        .env_remove("AFFECTED_WITH_DOCS")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .context("running affected.sh")?;
    let list: String = files.iter().map(|f| format!("{f}\n")).collect();
    child
        .stdin
        .take()
        .context("affected.sh stdin")?
        .write_all(list.as_bytes())?;
    let out = child.wait_with_output().context("running affected.sh")?;
    if !out.status.success() {
        bail!("affected.sh failed");
    }
    serde_json::from_slice(&out.stdout).context("reading affected.sh output")
}

fn project_dirs(root: &Path) -> Result<BTreeSet<String>> {
    let files = git(root, &["ls-files", "-z", "--", "*/mise.toml"])?;
    Ok(paths(&files)
        .filter_map(|f| f.strip_suffix("/mise.toml").map(str::to_string))
        .collect())
}

/// Changed paths, both sides of a move included.
pub fn diff(root: &Path, from: &str, to: &str) -> Result<BTreeSet<String>> {
    let args = ["diff", "--no-renames", "--name-only", "-z", from, to];
    Ok(paths(&git(root, &args)?).collect())
}

/// The paths of a `-z` listing.
pub fn paths(text: &str) -> impl Iterator<Item = String> + '_ {
    text.split(['\0', '\n'])
        .filter(|p| !p.is_empty())
        .map(str::to_string)
}
