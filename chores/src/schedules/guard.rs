//! SCH-004: a file that defines a schedule the inventory can't read yet
//! fails the check, so a new kind of scheduled process can't slip in
//! undocumented. Today that is a Worker configured in `wrangler.json` or
//! `wrangler.jsonc` with crons, and a GitLab CI file with jobs for
//! pipeline schedules (the schedule itself lives in GitLab's settings).

use std::fs;
use std::path::Path;

use anyhow::Result;

/// How deep the walk goes below the repo root.
const MAX_DEPTH: usize = 6;

/// The SCH-004 problems under `root`, sorted by path.
pub fn unread(root: &Path) -> Result<Vec<String>> {
    let mut out = Vec::new();
    walk(root, root, 0, &mut out)?;
    out.sort();
    Ok(out)
}

fn walk(root: &Path, dir: &Path, depth: usize, out: &mut Vec<String>) -> Result<()> {
    if depth > MAX_DEPTH {
        return Ok(());
    }
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().to_string();
        if entry.file_type()?.is_dir() {
            if name.starts_with('.') || name == "node_modules" || name == "target" {
                continue;
            }
            walk(root, &path, depth + 1, out)?;
            continue;
        }
        let rel = path
            .strip_prefix(root)
            .unwrap_or(&path)
            .to_string_lossy()
            .replace('\\', "/");
        if !is_candidate(&rel, &name) {
            continue;
        }
        let Ok(text) = fs::read_to_string(&path) else {
            continue;
        };
        if let Some(why) = defines_schedule(&name, &text) {
            out.push(format!(
                "error[SCH-004] {rel}: {why}, which `chores schedules` can't read; add its reader in the same PR (standards/docs/scheduled-tasks/README.md)"
            ));
        }
    }
    Ok(())
}

fn is_candidate(rel: &str, name: &str) -> bool {
    name == "wrangler.json"
        || name == "wrangler.jsonc"
        || name == ".gitlab-ci.yml"
        || (Path::new(name)
            .extension()
            .is_some_and(|x| x.eq_ignore_ascii_case("yml") || x.eq_ignore_ascii_case("yaml"))
            && (rel.contains("gitlab") || rel.contains("/ci/")))
}

/// Why a candidate file defines a schedule, or `None`.
pub fn defines_schedule(name: &str, text: &str) -> Option<&'static str> {
    if name.starts_with("wrangler.json") {
        return text
            .contains("\"crons\"")
            .then_some("a Worker cron trigger in JSON config");
    }
    let compact: String = text.chars().filter(|c| !c.is_whitespace()).collect();
    let gitlab = [
        "$CI_PIPELINE_SOURCE==\"schedule\"",
        "$CI_PIPELINE_SOURCE=='schedule'",
    ];
    gitlab
        .iter()
        .any(|p| compact.contains(p))
        .then_some("jobs for a GitLab pipeline schedule")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spots_unread_schedules() {
        assert!(
            defines_schedule(
                "wrangler.jsonc",
                "{ \"triggers\": { \"crons\": [\"* * * * *\"] } }"
            )
            .is_some()
        );
        assert!(defines_schedule("wrangler.json", "{ \"name\": \"x\" }").is_none());
        assert!(
            defines_schedule(
                ".gitlab-ci.yml",
                "rules:\n  - if: $CI_PIPELINE_SOURCE == \"schedule\"\n"
            )
            .is_some()
        );
        assert!(
            defines_schedule(
                "checks.yml",
                "rules:\n  - if: $CI_PIPELINE_SOURCE == \"parent_pipeline\"\n"
            )
            .is_none()
        );
    }

    #[test]
    fn walks_a_repo() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let root = dir.path();
        fs::create_dir_all(root.join("web"))?;
        fs::write(
            root.join("web/wrangler.jsonc"),
            "{\"triggers\":{\"crons\":[\"0 1 * * *\"]}}",
        )?;
        fs::write(
            root.join(".gitlab-ci.yml"),
            "x:\n  rules:\n    - if: $CI_PIPELINE_SOURCE == 'schedule'\n",
        )?;
        fs::create_dir_all(root.join("web/node_modules/y"))?;
        fs::write(
            root.join("web/node_modules/y/wrangler.json"),
            "{\"crons\":[]}",
        )?;
        let problems = unread(root)?;
        assert_eq!(problems.len(), 2, "{problems:?}");
        assert!(problems[0].contains(".gitlab-ci.yml"));
        assert!(problems[1].contains("web/wrangler.jsonc"));
        Ok(())
    }
}
