//! `risk check`: reads the files and runs the rules in `risk_model`.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use std::process::Command;

use anyhow::{Context as _, Result};
use cost_model::{Detectors, SourceFile, parse_detectors};
use risk_model::{
    Code, Context, Date, Deployable, Finding, ThreatFile, Workflow, check_drift, check_project,
    parse_setting_ids, security_txt,
};

pub const SETTINGS: &str = "standards/settings.toml";
pub const WORKFLOWS: &str = ".github/workflows";
/// The cost check's detectors, shared with THR-004.
pub const DETECTORS: &str = "standards/radar/detectors.toml";

pub struct Report {
    pub findings: Vec<Finding>,
    /// How many projects the rules ran on.
    pub checked: usize,
}

/// Every top-level directory with a `mise.toml`, sorted.
pub fn projects(root: &Path) -> Result<Vec<String>> {
    let mut names = Vec::new();
    for entry in fs::read_dir(root).with_context(|| format!("reading {}", root.display()))? {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.starts_with('.') || !entry.path().join("mise.toml").is_file() {
            continue;
        }
        names.push(name);
    }
    names.sort();
    Ok(names)
}

/// The top-level projects `selected` names, or every project.
fn selection(all: &[String], selected: Option<&[String]>) -> BTreeSet<String> {
    let Some(selected) = selected else {
        return all.iter().cloned().collect();
    };
    selected
        .iter()
        .filter_map(|s| {
            let top = s.trim().trim_start_matches("./").split('/').next()?;
            all.iter().find(|p| p.as_str() == top).cloned()
        })
        .collect()
}

/// The `.yml` and `.yaml` files in `.github/workflows/`, sorted.
fn workflows(root: &Path) -> Result<Vec<Workflow>> {
    let dir = root.join(WORKFLOWS);
    let Ok(entries) = fs::read_dir(&dir) else {
        return Ok(Vec::new());
    };
    let mut found = Vec::new();
    for entry in entries {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().into_owned();
        if !(name.ends_with(".yml") || name.ends_with(".yaml")) {
            continue;
        }
        let text = fs::read_to_string(entry.path())
            .with_context(|| format!("reading {WORKFLOWS}/{name}"))?;
        found.push(Workflow {
            path: format!("{WORKFLOWS}/{name}"),
            text,
        });
    }
    found.sort_by(|a, b| a.path.cmp(&b.path));
    Ok(found)
}

/// The detectors, or `None` when the repo has no detectors.toml (THR-004
/// is then skipped).
fn load_detectors(root: &Path) -> Result<Option<Detectors>> {
    let Ok(text) = fs::read_to_string(root.join(DETECTORS)) else {
        return Ok(None);
    };
    parse_detectors(&text)
        .map(Some)
        .map_err(|e| anyhow::anyhow!("{DETECTORS}: {e}"))
}

/// Files under `prefix` that git tracks, or every file under it (hidden
/// directories skipped) outside a git repo.
pub fn tracked(root: &Path, prefix: &str) -> Vec<String> {
    let out = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(["ls-files", "-z", "--", prefix])
        .env_remove("GIT_DIR")
        .env_remove("GIT_INDEX_FILE")
        .env_remove("GIT_WORK_TREE")
        .output();
    if let Ok(out) = out
        && out.status.success()
    {
        return String::from_utf8_lossy(&out.stdout)
            .split('\0')
            .filter(|s| !s.is_empty())
            .map(str::to_string)
            .collect();
    }
    let mut found = Vec::new();
    walk(root, prefix, &mut found);
    found.sort();
    found
}

fn walk(root: &Path, rel: &str, out: &mut Vec<String>) {
    let Ok(entries) = fs::read_dir(root.join(rel)) else {
        return;
    };
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        let path = format!("{rel}/{name}");
        match entry.file_type() {
            Ok(t) if t.is_dir() && !name.starts_with('.') => walk(root, &path, out),
            Ok(t) if t.is_file() => out.push(path),
            _ => {}
        }
    }
}

/// THR-004 for one project: runs the shared detectors over its tracked
/// files.
fn drift(
    root: &Path,
    name: &str,
    model: Option<&ThreatFile>,
    detectors: &Detectors,
    workflows: &[SourceFile],
) -> Vec<Finding> {
    let files: Vec<SourceFile> = tracked(root, name)
        .into_iter()
        .filter(|p| detectors.scans(p))
        .filter_map(|path| {
            let text = fs::read_to_string(root.join(&path)).ok()?;
            Some(SourceFile { path, text })
        })
        .collect();
    let detection = detectors.detect(name, &files, workflows);
    check_drift(name, model, detectors, &detection)
}

pub fn check(root: &Path, selected: Option<&[String]>, today: Date) -> Result<Report> {
    let settings =
        fs::read_to_string(root.join(SETTINGS)).with_context(|| format!("reading {SETTINGS}"))?;
    let settings = parse_setting_ids(&settings).map_err(|e| anyhow::anyhow!("{SETTINGS}: {e}"))?;
    let workflows = workflows(root)?;
    let read = |rel: &str| fs::read_to_string(root.join(rel)).ok();
    let cx = Context {
        settings: &settings,
        read: &read,
        workflows: &workflows,
        today,
    };
    let detectors = load_detectors(root)?;
    let sources: Vec<SourceFile> = workflows
        .iter()
        .map(|w| SourceFile {
            path: w.path.clone(),
            text: w.text.clone(),
        })
        .collect();
    let chosen = selection(&projects(root)?, selected);
    let mut findings = Vec::new();
    for name in &chosen {
        let model = crate::model_text::read(root, name);
        findings.extend(check_project(name, &model, &cx));
        if let Some(detectors) = &detectors {
            let (file, _) = model.parse(name);
            findings.extend(drift(root, name, file.as_ref(), detectors, &sources));
        }
    }
    // THR-012 and THR-013, from the public surfaces inventory.
    let inventory = crate::surfaces::load(root, None)?;
    findings.extend(
        inventory
            .findings
            .into_iter()
            .filter(|f| chosen.contains(f.path.split('/').next().unwrap_or_default())),
    );
    // THR-014: the one security.txt, and every site's deploy picking it up.
    findings.extend(
        security_txt(root, &crate::surfaces::deployables(root), today)
            .into_iter()
            .filter(|f| chosen.contains(f.path.split('/').next().unwrap_or_default())),
    );
    Ok(Report {
        findings,
        checked: chosen.len(),
    })
}

/// THR-014: `risk/docs/security.txt` follows RFC 9116 and our rules, and
/// every project that deploys static files (a Pages project or a Worker
/// with assets, whose shared deploy task copies the file in) names it on an
/// `# affected-by:` line, so a new `Expires` redeploys every site.
pub fn security_txt(root: &Path, deployables: &[Deployable], today: Date) -> Vec<Finding> {
    let mut out = Vec::new();
    match fs::read_to_string(root.join(security_txt::SOURCE)) {
        Ok(text) => out.extend(
            security_txt::problems(&text, today)
                .into_iter()
                .map(|p| Finding {
                    code: Code::Thr014,
                    path: security_txt::SOURCE.to_string(),
                    message: format!("security.txt {p}"),
                }),
        ),
        Err(_) if deployables.iter().any(Deployable::serves_files) => out.push(Finding {
            code: Code::Thr014,
            path: security_txt::SOURCE.to_string(),
            message: "missing: every site serves it at /.well-known/security.txt".to_string(),
        }),
        Err(_) => {}
    }
    let mut seen = BTreeSet::new();
    for d in deployables.iter().filter(|d| d.serves_files()) {
        let dir = d.config.rsplit_once('/').map_or("", |(dir, _)| dir);
        let mise = if dir.is_empty() {
            "mise.toml".to_string()
        } else {
            format!("{dir}/mise.toml")
        };
        if !seen.insert(mise.clone()) {
            continue;
        }
        let text = fs::read_to_string(root.join(&mise)).unwrap_or_default();
        if !affected_by(&text, dir).any(|p| p == security_txt::SOURCE) {
            out.push(Finding {
                code: Code::Thr014,
                path: mise,
                message: format!(
                    "{} deploys static files, which get {}, but has no `# affected-by:` line naming {}, so a new Expires wouldn't redeploy it",
                    d.config,
                    security_txt::WELL_KNOWN,
                    security_txt::SOURCE
                ),
            });
        }
    }
    out
}

/// The repo-relative paths a `mise.toml` in `dir` names on its
/// `# affected-by:` lines.
fn affected_by<'a>(mise: &'a str, dir: &'a str) -> impl Iterator<Item = String> + 'a {
    mise.lines()
        .filter_map(|l| l.trim().strip_prefix('#'))
        .filter_map(|l| l.trim().strip_prefix("affected-by:"))
        .map(move |entry| normalize(dir, entry.trim()))
}

/// `dir` joined with the relative `path`, with `.` and `..` resolved.
fn normalize(dir: &str, path: &str) -> String {
    let mut parts: Vec<&str> = dir.split('/').filter(|p| !p.is_empty()).collect();
    for part in path.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            p => parts.push(p),
        }
    }
    parts.join("/")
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
        write(root, SETTINGS, "[[setting]]\nid = \"token\"\n");
        for p in ["cookbook", "pane", "homer"] {
            write(root, &format!("{p}/mise.toml"), "");
        }
        write(root, ".github/mise.toml", "");
        write(
            root,
            "cookbook/docs/threat.toml",
            "reviewed = \"2026-11-26\"\nsummary = \"x\"\n",
        );
        write(
            root,
            "pane/docs/threat.toml",
            "reviewed = \"2026-11-26\"\nsummary = \"x\"\n[[secret]]\nname = \"TOKEN\"\nwhere = \"github\"\nscope = \"read\"\nsetting = \"token\"\n",
        );
        write(
            root,
            ".github/workflows/pane-deploy.yml",
            "env:\n  A: ${{ secrets.TOKEN }}\n  B: ${{ secrets.EXTRA }}\n",
        );
        write(root, ".github/workflows/notes.txt", "secrets.NOPE");
        dir
    }

    fn today() -> Date {
        "2026-11-27".parse().expect("date")
    }

    fn codes(report: &Report) -> Vec<(&'static str, String)> {
        report
            .findings
            .iter()
            .map(|f| (f.code.as_str(), f.path.clone()))
            .collect()
    }

    #[test]
    fn test_projects_are_top_level_dirs_with_mise_toml() {
        let dir = fixture();
        assert_eq!(
            projects(dir.path()).expect("projects"),
            ["cookbook", "homer", "pane"]
        );
    }

    #[test]
    fn test_check_reads_files_and_workflows() {
        let dir = fixture();
        let report = check(dir.path(), None, today()).expect("check");
        assert_eq!(report.checked, 3);
        assert_eq!(
            codes(&report),
            [
                ("THR-001", "homer/docs/threat.toml".to_string()),
                ("THR-005", ".github/workflows/pane-deploy.yml:3".to_string()),
            ]
        );
    }

    #[test]
    fn test_check_reads_risk_files() {
        let dir = fixture();
        let threat = "id = \"COOK-T1\"\nstride = \"spoofing\"\nwhat = \"x\"\n";
        write(dir.path(), "cookbook/docs/risks/COOK-T1.toml", threat);
        write(dir.path(), "cookbook/docs/risks/COOK-T2.toml", threat);
        write(dir.path(), "cookbook/docs/risks/README.md", "Notes.");
        let selected = ["cookbook".to_string()];
        let report = check(dir.path(), Some(&selected), today()).expect("check");
        assert_eq!(
            codes(&report),
            [
                ("THR-002", "cookbook/docs/risks/COOK-T2.toml".to_string()),
                ("THR-008", "cookbook/docs/threat.toml".to_string()),
            ]
        );
    }

    #[test]
    fn test_selected_projects_only() {
        let dir = fixture();
        let selected = ["cookbook/web".to_string(), "nope".to_string()];
        let report = check(dir.path(), Some(&selected), today()).expect("check");
        assert_eq!(report.checked, 1);
        assert!(report.findings.is_empty());
        let report = check(dir.path(), Some(&[]), today()).expect("check");
        assert_eq!(report.checked, 0);
    }

    #[test]
    fn test_drift_through_the_shared_detectors() {
        let dir = fixture();
        let root = dir.path();
        write(
            root,
            DETECTORS,
            "[scan]\nextensions = [\"toml\"]\nskip_dirs = [\"docs\"]\nskip_files = []\n[[detector]]\nid = \"pages\"\nblip = \"Cloudflare Pages\"\nwhy = \"x\"\nwrangler = \"pages_build_output_dir\"\nthreat = \"pages\"\n",
        );
        write(
            root,
            "cookbook/wrangler.toml",
            "pages_build_output_dir = \"dist\"\n",
        );
        let selected = ["cookbook".to_string()];
        let report = check(root, Some(&selected), today()).expect("check");
        assert_eq!(
            codes(&report),
            [("THR-004", "cookbook/docs/threat.toml".to_string())]
        );
        assert!(
            report.findings[0]
                .message
                .contains("cookbook/wrangler.toml"),
            "{}",
            report.findings[0].message
        );
    }

    #[test]
    fn test_broken_detectors_is_an_error() {
        let dir = fixture();
        write(dir.path(), DETECTORS, "nope");
        assert!(check(dir.path(), None, today()).is_err());
    }

    fn site(config: &str, pages: bool, assets: bool) -> Deployable {
        Deployable {
            project: config.split('/').next().unwrap_or_default().into(),
            config: config.into(),
            name: "x".into(),
            pages,
            assets,
            workers_dev: Some(false),
            preview_urls: Some(false),
            routes: Vec::new(),
        }
    }

    #[test]
    fn test_security_txt_source_and_affected_by_lines() {
        let dir = tempfile::tempdir().expect("tempdir");
        let root = dir.path();
        let sites = [
            site("cookbook/cloudflare/wrangler.toml", true, false),
            site("pane/wrangler.toml", false, true),
            site("telemetry/wrangler.toml", false, false),
        ];
        let now: Date = "2026-12-23".parse().expect("date");
        let paths = |f: &[Finding]| f.iter().map(|f| f.path.clone()).collect::<Vec<_>>();
        assert_eq!(
            paths(&security_txt(root, &sites, now)),
            [
                security_txt::SOURCE,
                "cookbook/cloudflare/mise.toml",
                "pane/mise.toml"
            ]
        );
        write(
            root,
            security_txt::SOURCE,
            include_str!("../../docs/security.txt"),
        );
        write(
            root,
            "cookbook/cloudflare/mise.toml",
            "# affected-by: ../web\n# affected-by: ../../risk/docs/security.txt\n",
        );
        write(
            root,
            "pane/mise.toml",
            "# affected-by: ../risk/docs/security.txt\n",
        );
        assert!(security_txt(root, &sites, now).is_empty());
        let late: Date = "2028-01-01".parse().expect("date");
        let found = security_txt(root, &sites, late);
        assert_eq!(paths(&found), [security_txt::SOURCE]);
        assert_eq!(found[0].code, Code::Thr014);
        assert!(found[0].message.contains("expired"), "{}", found[0].message);
    }

    #[test]
    fn test_normalize_resolves_relative_paths() {
        assert_eq!(
            normalize("bear_down/cloudflare", "../../risk/docs/security.txt"),
            "risk/docs/security.txt"
        );
        assert_eq!(normalize("", "./risk/x"), "risk/x");
    }

    #[test]
    fn test_missing_settings_is_an_error() {
        let dir = fixture();
        fs::remove_file(dir.path().join(SETTINGS)).expect("rm");
        assert!(check(dir.path(), None, today()).is_err());
    }
}
