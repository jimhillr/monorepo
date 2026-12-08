//! SCH-003: compare an export of the crons Cloudflare runs with the
//! `wrangler.toml` crons. A cron that runs with no `wrangler.toml`
//! defining it is a hidden cron (an error); a `wrangler.toml` cron whose
//! Worker doesn't run it, such as a Worker that is not deployed yet, is
//! marked `off` in the inventory.

use anyhow::{Context, Result};
use serde::Deserialize;

use super::Entry;

/// One Worker's crons, as exported from Cloudflare's
/// `GET /accounts/{id}/workers/scripts/{name}/schedules`.
#[derive(Debug, Deserialize)]
struct Worker {
    id: String,
    #[serde(default)]
    crons: Vec<String>,
}

/// Marks the `cloudflare-cron` entries Cloudflare doesn't run as `off`,
/// and returns the SCH-003 problems.
pub fn compare(entries: &mut [Entry], export: &str) -> Result<Vec<String>> {
    let workers: Vec<Worker> = serde_json::from_str(export).context(
        "reading the Worker cron export (a JSON array of {\"id\": <script name>, \"crons\": [...]})",
    )?;
    let mut problems = Vec::new();
    for e in entries.iter_mut().filter(|e| e.kind == "cloudflare-cron") {
        let script = e.name.split(" (").next().unwrap_or(&e.name);
        let runs = workers
            .iter()
            .any(|w| w.id == script && w.crons.contains(&e.schedule));
        if !runs {
            e.state = "off".into();
        }
    }
    for w in &workers {
        for cron in &w.crons {
            let defined = entries.iter().any(|e| {
                e.kind == "cloudflare-cron"
                    && e.name.split(" (").next() == Some(w.id.as_str())
                    && &e.schedule == cron
            });
            if !defined {
                problems.push(format!(
                    "error[SCH-003] Worker {} runs cron `{cron}` but no wrangler.toml defines it",
                    w.id
                ));
            }
        }
    }
    Ok(problems)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cron(name: &str, schedule: &str) -> Entry {
        Entry {
            kind: "cloudflare-cron".into(),
            name: name.into(),
            schedule: schedule.into(),
            timezone: "UTC".into(),
            state: "live".into(),
            source: "w/wrangler.toml".into(),
        }
    }

    #[test]
    fn matches_marks_and_flags() -> Result<()> {
        let mut entries = vec![cron("merger", "* * * * *"), cron("gate", "*/5 * * * *")];
        let export = r#"[
            {"id":"merger","crons":["* * * * *","0 3 * * *"]},
            {"id":"pane","crons":[]}
        ]"#;
        let problems = compare(&mut entries, export)?;
        assert_eq!(entries[0].state, "live");
        assert_eq!(entries[1].state, "off");
        assert_eq!(problems.len(), 1);
        assert!(problems[0].contains("merger runs cron `0 3 * * *`"));
        Ok(())
    }

    #[test]
    fn rejects_garbage() {
        assert!(compare(&mut [], "{}").is_err());
    }
}
