//! `threat live`: the weekly live check's rules, run on what
//! `standards/scripts/threat-live.sh` fetched from Cloudflare and the
//! declared URLs.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use anyhow::{Context as _, Result};
use risk_model::{
    Account, Date, Model, Probe, THREAT_FILE, ThreatFile, check_live, parse_threat_file,
    render_live, targets,
};

use crate::check::projects;

/// Every project's parsed threat model; missing or broken files are the
/// audit's job (THR-001, THR-002), so they are skipped here.
fn models(root: &Path) -> Result<Vec<(String, ThreatFile)>> {
    let mut out = Vec::new();
    for name in projects(root)? {
        let Ok(text) = fs::read_to_string(root.join(&name).join(THREAT_FILE)) else {
            continue;
        };
        if let Ok(file) = parse_threat_file(&text) {
            out.push((name, file));
        }
    }
    Ok(out)
}

fn read_json<T: serde::de::DeserializeOwned>(path: &Path) -> Result<T> {
    let text = fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
    serde_json::from_str(&text).with_context(|| format!("parsing {}", path.display()))
}

/// Where resources given up on purpose are listed (standards/docs/resources.md).
const RESOURCES_FILE: &str = "standards/resources.toml";

#[derive(serde::Deserialize)]
struct Resources {
    #[serde(default)]
    retired: Vec<Retired>,
}

#[derive(serde::Deserialize)]
struct Retired {
    kind: String,
    name: String,
    #[serde(default)]
    deleted: String,
}

/// `(kind, name)` of each `[[retired]]` resource not yet deleted. The
/// resource sweep reports these (`retired-pending`, or `retired-still-live`
/// once `delete_after` passes), so the live check leaves them out rather
/// than report them a second time as unclaimed. No file means none.
fn retired(root: &Path) -> Result<BTreeSet<(String, String)>> {
    let path = root.join(RESOURCES_FILE);
    let Ok(text) = fs::read_to_string(&path) else {
        return Ok(BTreeSet::new());
    };
    let file: Resources =
        toml::from_str(&text).with_context(|| format!("parsing {}", path.display()))?;
    Ok(file
        .retired
        .into_iter()
        .filter(|r| r.deleted.is_empty())
        .map(|r| (r.kind, r.name))
        .collect())
}

/// Drops the retired Pages projects and Workers from the account.
fn without_retired(mut account: Account, retired: &BTreeSet<(String, String)>) -> Account {
    let gone = |kind: &str, name: &str| retired.contains(&(kind.to_string(), name.to_string()));
    account.pages.retain(|p| !gone("pages", &p.name));
    if let Some(workers) = account.workers.as_mut() {
        workers.retain(|w| !gone("worker", w));
    }
    account
}

pub struct Outcome {
    /// The URLs to request (without probes) or the Markdown report.
    pub output: String,
    pub findings: usize,
}

/// Without `probes`, lists the URLs to request, one per line. With them,
/// renders the report and writes an issue file per orphan into
/// `issues_dir` when given.
pub fn live(
    root: &Path,
    account: &Path,
    probes: Option<&Path>,
    issues_dir: Option<&Path>,
    today: &str,
) -> Result<Outcome> {
    let account = without_retired(read_json(account)?, &retired(root)?);
    let parsed = models(root)?;
    let models: Vec<Model> = parsed
        .iter()
        .map(|(project, file)| Model { project, file })
        .collect();
    let targets = targets(&models, &account);
    let Some(probes) = probes else {
        let output = targets.iter().map(|t| format!("{}\n", t.url)).collect();
        return Ok(Outcome {
            output,
            findings: 0,
        });
    };
    let probes: Vec<Probe> = read_json(probes)?;
    let date: Date = today.parse().map_err(|e: String| anyhow::anyhow!(e))?;
    let (findings, orphans) = check_live(&models, &account, &probes, date);
    if let Some(dir) = issues_dir {
        for o in &orphans {
            let path = dir.join(o.issue_path());
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent)?;
            }
            fs::write(&path, o.issue_text(today))
                .with_context(|| format!("writing {}", path.display()))?;
        }
    }
    Ok(Outcome {
        output: render_live(&account, targets.len(), &findings, &orphans, today),
        findings: findings.len(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write(root: &Path, rel: &str, text: &str) {
        let path = root.join(rel);
        fs::create_dir_all(path.parent().expect("parent")).expect("mkdir");
        fs::write(path, text).expect("write");
    }

    fn fixture() -> tempfile::TempDir {
        let dir = tempfile::tempdir().expect("tempdir");
        let root = dir.path();
        write(root, "app/mise.toml", "");
        write(root, "broken/mise.toml", "");
        write(root, "broken/docs/threat.toml", "nope");
        write(
            root,
            "app/docs/threat.toml",
            "reviewed = \"2026-11-27\"\nsummary = \"x\"\n[[surface]]\nname = \"site\"\nkind = \"pages\"\nurl = \"https://jimhillr-app.pages.dev\"\naccess = \"public\"\ndata = \"public\"\npreviews = \"public\"\n",
        );
        write(
            root,
            "account.json",
            r#"{"pages": [{"name": "jimhillr-app", "preview_url": "https://abc.jimhillr-app.pages.dev"}, {"name": "pane-dbc"}], "workers": []}"#,
        );
        write(
            root,
            "probes.json",
            r#"[{"url": "https://jimhillr-app.pages.dev/.well-known/security.txt", "status": 308, "location": "https://www.jimhillr.com/.well-known/security.txt"},
                {"url": "https://jimhillr-app.pages.dev", "status": 200, "headers": {"content-security-policy": "frame-ancestors 'none'", "x-content-type-options": "nosniff", "referrer-policy": "no-referrer", "strict-transport-security": "max-age=1"}},
                {"url": "https://abc.jimhillr-app.pages.dev", "status": 200, "location": null, "headers": {}}]"#,
        );
        dir
    }

    #[test]
    fn test_lists_urls_without_probes() {
        let dir = fixture();
        let root = dir.path();
        let out = live(root, &root.join("account.json"), None, None, "2026-11-30").expect("live");
        assert_eq!(
            out.output,
            "https://jimhillr-app.pages.dev/.well-known/security.txt\nhttps://jimhillr-app.pages.dev\nhttps://abc.jimhillr-app.pages.dev\n"
        );
        assert_eq!(out.findings, 0);
    }

    #[test]
    fn test_reports_and_writes_orphan_issues() {
        let dir = fixture();
        let root = dir.path();
        let issues = root.join("out");
        let out = live(
            root,
            &root.join("account.json"),
            Some(&root.join("probes.json")),
            Some(&issues),
            "2026-11-30",
        )
        .expect("live");
        assert_eq!(out.findings, 2, "{}", out.output);
        assert!(out.output.contains("pane-dbc"), "{}", out.output);
        assert!(
            out.output
                .contains("preview https://abc.jimhillr-app.pages.dev is public but doesn't send"),
            "{}",
            out.output
        );
        let issue = fs::read_to_string(issues.join("issues/claim-or-delete-pages-pane-dbc.md"))
            .expect("issue file");
        assert!(issue.contains("added: 2026-11-30"), "{issue}");
    }

    #[test]
    fn test_retired_resources_are_left_to_the_sweep() {
        let dir = fixture();
        let root = dir.path();
        write(
            root,
            "standards/resources.toml",
            "[[retired]]\nkind = \"pages\"\nname = \"pane-dbc\"\nurl = \"https://pane-dbc.pages.dev\"\ndelete_after = \"2026-12-05\"\ndeleted = \"\"\n\n[[retired]]\nkind = \"worker\"\nname = \"old-worker\"\ndeleted = \"2026-11-01\"\n",
        );
        write(
            root,
            "account.json",
            r#"{"pages": [{"name": "jimhillr-app", "preview_url": "https://abc.jimhillr-app.pages.dev"}, {"name": "pane-dbc"}], "workers": ["old-worker"]}"#,
        );
        let out = live(
            root,
            &root.join("account.json"),
            Some(&root.join("probes.json")),
            None,
            "2026-11-30",
        )
        .expect("live");
        // pane-dbc is retired and not yet deleted, so only the sweep
        // reports it; old-worker says it was deleted, so it is still
        // unclaimed here.
        assert!(!out.output.contains("pane-dbc"), "{}", out.output);
        assert!(out.output.contains("old-worker"), "{}", out.output);
        assert_eq!(out.findings, 2, "{}", out.output);
    }

    #[test]
    fn test_bad_json_is_an_error() {
        let dir = fixture();
        let root = dir.path();
        write(root, "account.json", "{\"pages\": 3}");
        assert!(live(root, &root.join("account.json"), None, None, "2026-11-30").is_err());
    }
}
