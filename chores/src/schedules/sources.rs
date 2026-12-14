//! Reading scheduled processes from the files that define them: agent
//! scheduled task docs, GitHub workflows and Cloudflare Worker crons.

use std::fs;
use std::path::Path;

use anyhow::{Context, Result};

use super::{DOCS_DIR, Entry};

/// The front matter of one agent scheduled task doc.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaskDoc {
    pub name: String,
    /// The agent vendor that runs it, such as `claude`.
    pub runner: String,
    pub schedule: String,
    pub timezone: String,
    /// `live` or `off`.
    pub state: String,
    /// The vendor's id for the task; required when `live`.
    pub trigger: Option<String>,
    /// The task switches itself off at times (the weekly credit pacer at
    /// 90% of the week), so a `live` doc may find it disabled.
    pub pauses_itself: bool,
}

impl TaskDoc {
    pub fn entry(&self, source: &str) -> Entry {
        Entry {
            kind: format!("agent:{}", self.runner),
            name: self.name.clone(),
            schedule: self.schedule.clone(),
            timezone: self.timezone.clone(),
            state: self.state.clone(),
            source: source.to_string(),
        }
    }
}

/// Every `*.md` doc in the scheduled tasks folder except its README, as
/// (path from the root, text), sorted by path.
pub fn read_docs(root: &Path) -> Result<Vec<(String, String)>> {
    let dir = root.join(DOCS_DIR);
    let mut out = Vec::new();
    if !dir.is_dir() {
        return Ok(out);
    }
    for entry in fs::read_dir(&dir).with_context(|| format!("reading {}", dir.display()))? {
        let path = entry?.path();
        let Some(file) = path.file_name().and_then(|f| f.to_str()) else {
            continue;
        };
        if !Path::new(file)
            .extension()
            .is_some_and(|x| x.eq_ignore_ascii_case("md"))
            || file == "README.md"
        {
            continue;
        }
        let text =
            fs::read_to_string(&path).with_context(|| format!("reading {}", path.display()))?;
        out.push((format!("{DOCS_DIR}/{file}"), text));
    }
    out.sort();
    Ok(out)
}

/// Parses and validates a doc's front matter (SCH-001).
pub fn parse_doc(text: &str) -> std::result::Result<TaskDoc, String> {
    let text = text.replace('\r', "");
    let mut lines = text.lines();
    if lines.next() != Some("---") {
        return Err("no front matter (name, runner, schedule, timezone, state)".into());
    }
    let mut doc = TaskDoc {
        name: String::new(),
        runner: String::new(),
        schedule: String::new(),
        timezone: String::new(),
        state: String::new(),
        trigger: None,
        pauses_itself: false,
    };
    let mut closed = false;
    for line in lines {
        if line == "---" {
            closed = true;
            break;
        }
        let Some((key, value)) = line.split_once(':') else {
            continue;
        };
        let value = unquote(value.trim());
        match key.trim() {
            "name" => doc.name = value,
            "runner" => doc.runner = value,
            "schedule" => doc.schedule = value,
            "timezone" => doc.timezone = value,
            "state" => doc.state = value,
            "trigger" => doc.trigger = Some(value).filter(|v| !v.is_empty()),
            "pauses_itself" => doc.pauses_itself = value == "true",
            _ => {}
        }
    }
    if !closed {
        return Err("front matter is not closed with `---`".into());
    }
    let missing: Vec<&str> = [
        ("name", &doc.name),
        ("runner", &doc.runner),
        ("schedule", &doc.schedule),
        ("timezone", &doc.timezone),
        ("state", &doc.state),
    ]
    .iter()
    .filter(|(_, v)| v.is_empty())
    .map(|(k, _)| *k)
    .collect();
    if !missing.is_empty() {
        return Err(format!("missing {}", missing.join(", ")));
    }
    if doc.schedule.split_whitespace().count() != 5 {
        return Err(format!(
            "schedule `{}` is not a five-field cron expression",
            doc.schedule
        ));
    }
    if doc.state != "live" && doc.state != "off" {
        return Err(format!("state `{}` is not `live` or `off`", doc.state));
    }
    if doc.state == "live" && doc.trigger.is_none() {
        return Err("a live task names its `trigger`".into());
    }
    Ok(doc)
}

fn unquote(value: &str) -> String {
    let v = value.trim();
    for q in ['"', '\''] {
        if v.len() >= 2 && v.starts_with(q) && v.ends_with(q) {
            return v[1..v.len() - 1].to_string();
        }
    }
    v.to_string()
}

/// Scheduled GitHub workflows: each `cron:` line of `.github/workflows/*.yml`.
pub fn workflows(root: &Path) -> Result<Vec<Entry>> {
    let dir = root.join(".github/workflows");
    let mut out = Vec::new();
    if !dir.is_dir() {
        return Ok(out);
    }
    let mut files: Vec<_> = fs::read_dir(&dir)?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().is_some_and(|x| x == "yml" || x == "yaml"))
        .collect();
    files.sort();
    for path in files {
        let text = fs::read_to_string(&path)?;
        let file = path
            .file_name()
            .and_then(|f| f.to_str())
            .unwrap_or_default();
        out.extend(workflow_crons(&format!(".github/workflows/{file}"), &text));
    }
    Ok(out)
}

/// The cron lines of one workflow file.
pub fn workflow_crons(source: &str, text: &str) -> Vec<Entry> {
    let name = text
        .lines()
        .find_map(|l| l.strip_prefix("name:"))
        .map_or_else(|| source.to_string(), unquote);
    text.lines()
        .filter_map(|l| {
            let l = l.trim_start();
            let l = l.strip_prefix("- ").unwrap_or(l);
            l.strip_prefix("cron:")
        })
        .map(|c| Entry {
            kind: "github-actions".into(),
            name: name.clone(),
            schedule: unquote(c.split(" #").next().unwrap_or(c)),
            timezone: "UTC".into(),
            state: "live".into(),
            source: source.to_string(),
        })
        .collect()
}

/// Cloudflare Worker cron triggers from every `wrangler.toml`.
pub fn worker_crons(root: &Path) -> Result<Vec<Entry>> {
    let mut out = Vec::new();
    for rel in wrangler_files(root)? {
        let text = fs::read_to_string(root.join(&rel))?;
        out.extend(wrangler_crons(&rel, &text)?);
    }
    Ok(out)
}

/// Every `wrangler.toml` in the repo, from the root, sorted.
pub fn wrangler_files(root: &Path) -> Result<Vec<String>> {
    let mut files = Vec::new();
    find_wrangler(root, root, 0, &mut files)?;
    files.sort();
    Ok(files)
}

fn find_wrangler(root: &Path, dir: &Path, depth: usize, out: &mut Vec<String>) -> Result<()> {
    if depth > 5 {
        return Ok(());
    }
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if entry.file_type()?.is_dir() {
            if name.starts_with('.') || name == "node_modules" || name == "target" {
                continue;
            }
            find_wrangler(root, &path, depth + 1, out)?;
        } else if name == "wrangler.toml" {
            let rel = path.strip_prefix(root).unwrap_or(&path);
            out.push(rel.to_string_lossy().replace('\\', "/"));
        }
    }
    Ok(())
}

/// The `[triggers] crons` of one `wrangler.toml`, top level and per env.
pub fn wrangler_crons(source: &str, text: &str) -> Result<Vec<Entry>> {
    let value: toml::Value = toml::from_str(text).with_context(|| format!("parsing {source}"))?;
    let worker = value
        .get("name")
        .and_then(toml::Value::as_str)
        .unwrap_or(source)
        .to_string();
    let mut tables = vec![(worker.clone(), &value)];
    if let Some(envs) = value.get("env").and_then(toml::Value::as_table) {
        for (env, v) in envs {
            tables.push((format!("{worker} ({env})"), v));
        }
    }
    let mut out = Vec::new();
    for (name, table) in tables {
        let crons = table
            .get("triggers")
            .and_then(|t| t.get("crons"))
            .and_then(toml::Value::as_array);
        for cron in crons.into_iter().flatten().filter_map(toml::Value::as_str) {
            out.push(Entry {
                kind: "cloudflare-cron".into(),
                name: name.clone(),
                schedule: cron.to_string(),
                timezone: "UTC".into(),
                state: "live".into(),
                source: source.to_string(),
            });
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    const DOC: &str = "---\nname: Credit window check\nrunner: claude\nschedule: \"53 * * * *\"\ntimezone: UTC\nstate: live\ntrigger: trig_1\n---\n\n# Credit window\n";

    #[test]
    fn parses_a_doc() {
        let doc = parse_doc(DOC).expect("valid");
        assert_eq!(doc.name, "Credit window check");
        assert_eq!(doc.schedule, "53 * * * *");
        assert_eq!(doc.trigger.as_deref(), Some("trig_1"));
        assert_eq!(doc.entry("x.md").kind, "agent:claude");
    }

    #[test]
    fn rejects_bad_docs() {
        assert!(parse_doc("# no front matter").is_err());
        let no_trigger = DOC.replace("trigger: trig_1\n", "");
        assert!(parse_doc(&no_trigger).unwrap_err().contains("trigger"));
        let off = no_trigger.replace("state: live", "state: off");
        assert!(parse_doc(&off).is_ok());
        let paused = DOC.replace("state: live", "state: paused");
        assert!(parse_doc(&paused).unwrap_err().contains("state"));
        let bad_cron = DOC.replace("53 * * * *", "hourly");
        assert!(parse_doc(&bad_cron).unwrap_err().contains("cron"));
        let missing = DOC.replace("runner: claude\n", "");
        assert!(parse_doc(&missing).unwrap_err().contains("runner"));
    }

    #[test]
    fn reads_workflow_crons() {
        let yml = "name: Nightly CI\non:\n  schedule:\n    - cron: '0 10 * * *'\n    - cron: \"30 11 * * 1\" # Mondays\n  push:\n";
        let entries = workflow_crons(".github/workflows/n.yml", yml);
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].name, "Nightly CI");
        assert_eq!(entries[0].schedule, "0 10 * * *");
        assert_eq!(entries[1].schedule, "30 11 * * 1");
        assert!(workflow_crons("a.yml", "name: X\non: push\n").is_empty());
    }

    #[test]
    fn reads_wrangler_crons() -> Result<()> {
        let text = "name = \"gate\"\n[triggers]\ncrons = [\"*/5 * * * *\"]\n[env.staging.triggers]\ncrons = [\"0 * * * *\"]\n";
        let entries = wrangler_crons("forge/gate/wrangler.toml", text)?;
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].name, "gate");
        assert_eq!(entries[1].name, "gate (staging)");
        assert!(wrangler_crons("w.toml", "name = \"x\"\n")?.is_empty());
        Ok(())
    }

    #[test]
    fn reads_a_repo() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let root = dir.path();
        fs::create_dir_all(root.join(DOCS_DIR))?;
        fs::write(root.join(DOCS_DIR).join("credit-window.md"), DOC)?;
        fs::write(root.join(DOCS_DIR).join("README.md"), "# Scheduled tasks\n")?;
        fs::write(root.join(DOCS_DIR).join("broken.md"), "# no front matter\n")?;
        fs::create_dir_all(root.join(".github/workflows"))?;
        fs::write(
            root.join(".github/workflows/a.yml"),
            "name: A\non:\n  schedule:\n    - cron: '0 1 * * *'\n",
        )?;
        fs::create_dir_all(root.join("forge/gate"))?;
        fs::write(
            root.join("forge/gate/wrangler.toml"),
            "name = \"gate\"\n[triggers]\ncrons = [\"*/5 * * * *\"]\n",
        )?;
        fs::create_dir_all(root.join("web/node_modules/x"))?;
        fs::write(
            root.join("web/node_modules/x/wrangler.toml"),
            "name = \"vendored\"\n[triggers]\ncrons = [\"* * * * *\"]\n",
        )?;
        let inv = super::super::inventory(root)?;
        let kinds: Vec<&str> = inv.entries.iter().map(|e| e.kind.as_str()).collect();
        assert_eq!(kinds, ["agent:claude", "github-actions", "cloudflare-cron"]);
        assert_eq!(inv.problems.len(), 1);
        assert!(inv.problems[0].contains("broken.md"));
        Ok(())
    }
}
