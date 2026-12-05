//! Claude memory is short-term (Jim, 2026-11-29): what agents learn during a
//! day is pushed into the repo's docs at least once a day, and a memory file
//! is removed once the repo covers it. These commands do the bookkeeping;
//! deciding where a fact belongs stays with the agent (the `memory-harvest`
//! skill).
//!
//! Each memory file is Markdown with front matter. Two optional fields under
//! `metadata:` say how it relates to the repo:
//!
//! - `repo: a.md, b/docs/c.md#section`: the repo files that hold what the
//!   memory says. Once every one exists on `--rev` (normally `origin/main`),
//!   the memory is covered and `prune` shrinks it to a pointer line (a
//!   delete made in a session comes back on the next memory sync).
//! - `keep: <reason>`: the memory stays, such as a pointer the coordinator
//!   reads every wake. It is never pruned.
//!
//! A file with neither still has to be harvested. It is overdue once it was
//! last changed before today, because the harvest runs once a day.
//!
//! It reads the memory folder and `git ls-tree`; it never uses the network.

use std::collections::{BTreeMap, HashSet};
use std::fmt::Write as _;
use std::fs;
use std::path::Path;
use std::process::Command;
use std::time::UNIX_EPOCH;

use anyhow::{Context, Result, bail};
use serde::Serialize;

/// The index file the memory tool keeps; it is never a memory of its own.
pub const INDEX: &str = "MEMORY.md";

/// One memory file and what its front matter says.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Memory {
    pub file: String,
    pub description: String,
    /// The day it last changed, YYYY-MM-DD (`metadata.modified`, else the
    /// file's modification time).
    pub changed: String,
    pub repo: Vec<String>,
    pub keep: Option<String>,
}

/// Where a memory stands against the repo.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "status", rename_all = "lowercase")]
pub enum Status {
    /// Marked `keep`: stays in memory.
    Keep,
    /// Every `repo` path exists: delete it from memory.
    Covered,
    /// Some `repo` paths aren't on the revision yet (their PR hasn't merged).
    Pending { missing: Vec<String> },
    /// Not in the repo yet: write it into the docs.
    Harvest { overdue: bool },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Entry {
    #[serde(flatten)]
    pub memory: Memory,
    #[serde(flatten)]
    pub status: Status,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Report {
    pub rev: String,
    pub entries: Vec<Entry>,
}

impl Report {
    fn count(&self, f: impl Fn(&Status) -> bool) -> usize {
        self.entries.iter().filter(|e| f(&e.status)).count()
    }

    /// Memories past their harvest day.
    pub fn overdue(&self) -> usize {
        self.count(|s| matches!(s, Status::Harvest { overdue: true }))
    }

    pub fn covered(&self) -> impl Iterator<Item = &Entry> {
        self.entries
            .iter()
            .filter(|e| matches!(e.status, Status::Covered))
    }
}

/// The front matter's fields, flattened: `name`, `metadata.type`, ...
pub fn front_matter(text: &str) -> BTreeMap<String, String> {
    let mut fields = BTreeMap::new();
    let mut lines = text.lines();
    if lines.next().map(str::trim_end) != Some("---") {
        return fields;
    }
    let mut parent: Option<String> = None;
    for line in lines {
        if line.trim_end() == "---" {
            break;
        }
        let nested = line.starts_with(' ') || line.starts_with('\t');
        let Some((key, value)) = line.trim().split_once(':') else {
            continue;
        };
        let (key, value) = (key.trim(), unquote(value.trim()));
        if nested {
            if let Some(p) = &parent {
                fields.insert(format!("{p}.{key}"), value);
            }
        } else {
            if value.is_empty() {
                parent = Some(key.to_string());
            } else {
                parent = None;
            }
            fields.insert(key.to_string(), value);
        }
    }
    fields
}

fn unquote(v: &str) -> String {
    let v = v.trim();
    for q in ['"', '\''] {
        if let Some(inner) = v.strip_prefix(q).and_then(|s| s.strip_suffix(q)) {
            return inner.to_string();
        }
    }
    v.to_string()
}

/// Split a `repo` value into paths: comma separated, anchors and leading
/// `./` or `/` dropped.
pub fn repo_paths(value: &str) -> Vec<String> {
    value
        .split(',')
        .map(|p| {
            let p = p.trim();
            let p = p.split('#').next().unwrap_or(p);
            p.trim_start_matches("./")
                .trim_start_matches('/')
                .trim_end_matches('/')
                .to_string()
        })
        .filter(|p| !p.is_empty())
        .collect()
}

/// Set (or with `None`, remove) fields under `metadata:` in a memory file's
/// front matter, adding the block when it is missing. The body is untouched.
pub fn set_metadata(text: &str, fields: &[(&str, Option<&str>)]) -> Result<String> {
    let lines: Vec<&str> = text.split_inclusive('\n').collect();
    if lines.first().map(|l| l.trim_end()) != Some("---") {
        bail!("no front matter (the file must start with ---)");
    }
    let Some(close) = lines
        .iter()
        .skip(1)
        .position(|l| l.trim_end() == "---")
        .map(|i| i + 1)
    else {
        bail!("front matter is not closed with ---");
    };
    let names: HashSet<&str> = fields.iter().map(|(k, _)| *k).collect();
    let mut head: Vec<String> = Vec::new();
    let mut in_metadata = false;
    let mut metadata_end: Option<usize> = None;
    for line in &lines[1..close] {
        let nested = line.starts_with(' ') || line.starts_with('\t');
        if !nested {
            if in_metadata {
                metadata_end = Some(head.len());
            }
            in_metadata = line.trim_end() == "metadata:";
        } else if in_metadata {
            let key = line.trim().split(':').next().unwrap_or("").trim();
            if names.contains(key) {
                continue;
            }
        }
        head.push(line.trim_end_matches(['\r', '\n']).to_string());
    }
    let had_metadata = head.iter().any(|l| l == "metadata:");
    let end = match (had_metadata, metadata_end) {
        (true, Some(end)) => end,
        (true, None) => head.len(),
        (false, _) => {
            head.push("metadata:".to_string());
            head.len()
        }
    };
    let new: Vec<String> = fields
        .iter()
        .filter_map(|(k, v)| v.map(|v| format!("  {k}: {}", v.trim())))
        .collect();
    head.splice(end..end, new);
    let mut out = String::from("---\n");
    for l in head {
        out.push_str(&l);
        out.push('\n');
    }
    for l in &lines[close..] {
        out.push_str(l);
    }
    Ok(out)
}

/// The memory files in `dir` (every `*.md` but the index), by name.
pub fn load(dir: &Path) -> Result<Vec<Memory>> {
    let mut out = Vec::new();
    let read = fs::read_dir(dir).with_context(|| format!("reading {}", dir.display()))?;
    for entry in read {
        let entry = entry?;
        let file = entry.file_name().to_string_lossy().to_string();
        if !file.ends_with(".md") || file == INDEX || !entry.file_type()?.is_file() {
            continue;
        }
        let text = fs::read_to_string(entry.path())?;
        let fields = front_matter(&text);
        let changed = fields
            .get("metadata.modified")
            .and_then(|m| m.get(..10))
            .map(str::to_string)
            .unwrap_or_else(|| mtime_day(&entry.path()));
        out.push(Memory {
            file,
            description: fields.get("description").cloned().unwrap_or_default(),
            changed,
            repo: fields
                .get("metadata.repo")
                .map(|v| repo_paths(v))
                .unwrap_or_default(),
            keep: fields
                .get("metadata.keep")
                .filter(|k| !k.is_empty())
                .cloned(),
        });
    }
    out.sort_by(|a, b| a.file.cmp(&b.file));
    Ok(out)
}

fn mtime_day(path: &Path) -> String {
    let secs = fs::metadata(path)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map_or(0, |d| d.as_secs());
    crate::new_issue::day_string(secs / 86_400)
}

/// Every file on `rev`, and every folder above one.
pub fn tree(root: &Path, rev: &str) -> Result<HashSet<String>> {
    let out = Command::new("git")
        .args(["ls-tree", "-r", "--name-only", "-z", rev])
        .current_dir(root)
        .output()
        .context("running git ls-tree")?;
    if !out.status.success() {
        bail!(
            "git ls-tree {rev} failed (fetch it first?): {}",
            String::from_utf8_lossy(&out.stderr).trim()
        );
    }
    let mut paths = HashSet::new();
    for p in out.stdout.split(|&b| b == 0).filter(|p| !p.is_empty()) {
        let p = String::from_utf8_lossy(p).to_string();
        let mut dir = p.as_str();
        while let Some((parent, _)) = dir.rsplit_once('/') {
            paths.insert(parent.to_string());
            dir = parent;
        }
        paths.insert(p);
    }
    Ok(paths)
}

/// Sort the memories against the paths on the revision.
pub fn classify(memories: Vec<Memory>, paths: &HashSet<String>, today: &str) -> Vec<Entry> {
    memories
        .into_iter()
        .map(|m| {
            let status = if m.keep.is_some() {
                Status::Keep
            } else if m.repo.is_empty() {
                Status::Harvest {
                    overdue: m.changed.as_str() < today,
                }
            } else {
                let missing: Vec<String> = m
                    .repo
                    .iter()
                    .filter(|p| !paths.contains(p.as_str()))
                    .cloned()
                    .collect();
                if missing.is_empty() {
                    Status::Covered
                } else {
                    Status::Pending { missing }
                }
            };
            Entry { memory: m, status }
        })
        .collect()
}

pub fn check(root: &Path, dir: &Path, rev: &str, today: &str) -> Result<Report> {
    let paths = tree(root, rev)?;
    Ok(Report {
        rev: rev.to_string(),
        entries: classify(load(dir)?, &paths, today),
    })
}

/// The report as one line per memory, harvest first, then a summary.
pub fn render(report: &Report) -> String {
    let mut out = String::new();
    let rank = |s: &Status| match s {
        Status::Harvest { overdue: true } => 0,
        Status::Harvest { overdue: false } => 1,
        Status::Pending { .. } => 2,
        Status::Covered => 3,
        Status::Keep => 4,
    };
    let mut entries: Vec<&Entry> = report.entries.iter().collect();
    entries.sort_by_key(|e| rank(&e.status));
    for e in entries {
        let m = &e.memory;
        let _ = match &e.status {
            Status::Harvest { overdue } => writeln!(
                out,
                "harvest{} {} ({}): {}",
                if *overdue { " overdue" } else { "" },
                m.file,
                m.changed,
                m.description
            ),
            Status::Pending { missing } => writeln!(
                out,
                "pending {}: not on {} yet: {}",
                m.file,
                report.rev,
                missing.join(", ")
            ),
            Status::Covered => writeln!(out, "covered {} -> {}", m.file, m.repo.join(", ")),
            Status::Keep => writeln!(
                out,
                "keep    {}: {}",
                m.file,
                m.keep.as_deref().unwrap_or("")
            ),
        };
    }
    let n = |f: fn(&Status) -> bool| report.count(f);
    let _ = writeln!(
        out,
        "memory: {} files: {} to harvest ({} overdue), {} pending, {} covered, {} kept",
        report.entries.len(),
        n(|s| matches!(s, Status::Harvest { .. })),
        report.overdue(),
        n(|s| matches!(s, Status::Pending { .. })),
        n(|s| matches!(s, Status::Covered)),
        n(|s| matches!(s, Status::Keep)),
    );
    out
}

/// The body a pruned memory keeps: deleting a memory file from a session
/// doesn't reach the memory store (the sync brings it back), but an edit
/// does, so a covered memory shrinks to its front matter and this line.
pub const STUB: &str = "Moved into the repo (\"Claude memory is short-term\" in AGENTS.md): read the files in metadata.repo.";

/// Whether a memory's body is already the pruned stub.
pub fn is_stub(text: &str) -> bool {
    body(text).trim() == STUB
}

/// The text after the front matter (all of it when there is none).
fn body(text: &str) -> &str {
    let Some(rest) = text.strip_prefix("---\n") else {
        return text;
    };
    rest.find("\n---\n").map_or("", |i| &rest[i + 5..])
}

/// Prune the covered memories (with `apply`), returning the file names
/// changed: each shrinks to its front matter and [`STUB`], or with `delete`
/// the file goes. Memories already stubbed are left alone.
pub fn prune(dir: &Path, report: &Report, apply: bool, delete: bool) -> Result<Vec<String>> {
    let mut files = Vec::new();
    for e in report.covered() {
        let f = &e.memory.file;
        let path = dir.join(f);
        let text = fs::read_to_string(&path).with_context(|| format!("reading {f}"))?;
        if !delete && is_stub(&text) {
            continue;
        }
        if apply {
            if delete {
                fs::remove_file(&path).with_context(|| format!("deleting {f}"))?;
            } else {
                let head = &text[..text.len() - body(&text).len()];
                fs::write(&path, format!("{head}\n{STUB}\n"))?;
            }
        }
        files.push(f.clone());
    }
    Ok(files)
}

/// Write `repo` or `keep` into each named memory file. Marking one clears
/// the other; `clear` removes both.
pub fn mark(
    dir: &Path,
    files: &[String],
    repo: Option<&str>,
    keep: Option<&str>,
    clear: bool,
) -> Result<()> {
    let fields: [(&str, Option<&str>); 2] = if clear {
        [("repo", None), ("keep", None)]
    } else {
        match (repo, keep) {
            (Some(r), None) => {
                if repo_paths(r).is_empty() {
                    bail!("--repo names no path");
                }
                [("repo", Some(r)), ("keep", None)]
            }
            (None, Some(k)) => [("keep", Some(k)), ("repo", None)],
            _ => bail!("give exactly one of --repo, --keep or --clear"),
        }
    };
    for f in files {
        let name = Path::new(f)
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_default();
        if name == INDEX {
            bail!("{INDEX} is the index, not a memory");
        }
        let path = dir.join(&name);
        let text =
            fs::read_to_string(&path).with_context(|| format!("reading {}", path.display()))?;
        let new = set_metadata(&text, &fields).with_context(|| name.clone())?;
        fs::write(&path, new)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const MEM: &str = "---\nname: x\ndescription: \"A fact\"\nmetadata:\n  type: project\n  modified: 2026-11-28T19:56:05.222Z\n---\n\nBody line.\n";

    fn mem(file: &str, changed: &str, repo: &[&str], keep: Option<&str>) -> Memory {
        Memory {
            file: file.into(),
            description: String::new(),
            changed: changed.into(),
            repo: repo.iter().map(|s| (*s).to_string()).collect(),
            keep: keep.map(str::to_string),
        }
    }

    #[test]
    fn reads_nested_front_matter() {
        let f = front_matter(MEM);
        assert_eq!(f["name"], "x");
        assert_eq!(f["description"], "A fact");
        assert_eq!(f["metadata.type"], "project");
        assert_eq!(f["metadata.modified"], "2026-11-28T19:56:05.222Z");
        assert!(front_matter("no front matter").is_empty());
    }

    #[test]
    fn repo_paths_drop_anchors_and_slashes() {
        assert_eq!(
            repo_paths(" AGENTS.md#memory, ./forge/docs/ ,, /a/b.md"),
            vec!["AGENTS.md", "forge/docs", "a/b.md"]
        );
    }

    #[test]
    fn set_metadata_adds_replaces_and_removes() {
        let once = set_metadata(MEM, &[("repo", Some("AGENTS.md")), ("keep", None)]).unwrap();
        assert!(once.contains("  modified: 2026-11-28T19:56:05.222Z\n  repo: AGENTS.md\n---\n"));
        assert!(once.ends_with("\n\nBody line.\n"));
        let twice = set_metadata(&once, &[("keep", Some("pointer")), ("repo", None)]).unwrap();
        assert!(!twice.contains("repo:"));
        assert!(twice.contains("  keep: pointer\n---\n"));
        assert_eq!(front_matter(&twice)["metadata.keep"], "pointer");
    }

    #[test]
    fn set_metadata_adds_the_block_when_missing() {
        let text = "---\nname: y\ndescription: d\n---\nbody\n";
        let out = set_metadata(text, &[("repo", Some("a.md"))]).unwrap();
        assert_eq!(
            out,
            "---\nname: y\ndescription: d\nmetadata:\n  repo: a.md\n---\nbody\n"
        );
        assert!(set_metadata("body only", &[("repo", Some("a.md"))]).is_err());
    }

    #[test]
    fn set_metadata_keeps_later_top_level_keys() {
        let text = "---\nmetadata:\n  type: user\nname: z\n---\nb\n";
        let out = set_metadata(text, &[("repo", Some("a.md"))]).unwrap();
        assert_eq!(
            out,
            "---\nmetadata:\n  type: user\n  repo: a.md\nname: z\n---\nb\n"
        );
    }

    #[test]
    fn classifies_against_the_tree() {
        let paths: HashSet<String> = ["AGENTS.md", "forge", "forge/docs", "forge/docs/a.md"]
            .iter()
            .map(|s| (*s).to_string())
            .collect();
        let entries = classify(
            vec![
                mem(
                    "a.md",
                    "2026-11-29",
                    &["AGENTS.md", "forge/docs/a.md"],
                    None,
                ),
                mem(
                    "b.md",
                    "2026-11-29",
                    &["AGENTS.md", "forge/docs/new.md"],
                    None,
                ),
                mem("c.md", "2026-11-28", &[], None),
                mem("d.md", "2026-11-29", &[], None),
                mem("e.md", "2026-11-01", &["gone.md"], Some("read every wake")),
            ],
            &paths,
            "2026-11-29",
        );
        let s: Vec<&Status> = entries.iter().map(|e| &e.status).collect();
        assert_eq!(s[0], &Status::Covered);
        assert_eq!(
            s[1],
            &Status::Pending {
                missing: vec!["forge/docs/new.md".into()]
            }
        );
        assert_eq!(s[2], &Status::Harvest { overdue: true });
        assert_eq!(s[3], &Status::Harvest { overdue: false });
        assert_eq!(s[4], &Status::Keep);
        let report = Report {
            rev: "origin/main".into(),
            entries,
        };
        assert_eq!(report.overdue(), 1);
        let text = render(&report);
        assert!(text.starts_with("harvest overdue c.md (2026-11-28): \n"));
        assert!(text.ends_with(
            "memory: 5 files: 2 to harvest (1 overdue), 1 pending, 1 covered, 1 kept\n"
        ));
    }

    #[test]
    fn mark_and_prune_work_on_a_folder() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("a.md"), MEM).unwrap();
        fs::write(dir.path().join(INDEX), "# index\n").unwrap();
        mark(dir.path(), &["a.md".into()], Some("AGENTS.md"), None, false).unwrap();
        assert!(mark(dir.path(), &[INDEX.into()], Some("AGENTS.md"), None, false).is_err());
        assert!(mark(dir.path(), &["a.md".into()], None, None, false).is_err());
        let memories = load(dir.path()).unwrap();
        assert_eq!(memories.len(), 1);
        assert_eq!(memories[0].changed, "2026-11-28");
        assert_eq!(memories[0].repo, vec!["AGENTS.md"]);
        let paths: HashSet<String> = std::iter::once("AGENTS.md".to_string()).collect();
        let report = Report {
            rev: "main".into(),
            entries: classify(memories, &paths, "2026-11-29"),
        };
        assert_eq!(
            prune(dir.path(), &report, false, false).unwrap(),
            vec!["a.md"]
        );
        assert!(!is_stub(
            &fs::read_to_string(dir.path().join("a.md")).unwrap()
        ));
        prune(dir.path(), &report, true, false).unwrap();
        let stubbed = fs::read_to_string(dir.path().join("a.md")).unwrap();
        assert!(is_stub(&stubbed));
        assert!(stubbed.contains("  repo: AGENTS.md\n---\n\n"));
        assert!(prune(dir.path(), &report, true, false).unwrap().is_empty());
        prune(dir.path(), &report, true, true).unwrap();
        assert!(!dir.path().join("a.md").exists());
        assert!(dir.path().join(INDEX).exists());
    }

    #[test]
    fn the_repo_tree_lists_files_and_folders() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        let paths = tree(&root, "HEAD").expect("git ls-tree");
        assert!(paths.contains("AGENTS.md"));
        assert!(paths.contains("chores/src"));
    }
}
