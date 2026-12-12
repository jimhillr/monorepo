//! SCH-002: compare an export of the agent vendor's scheduled tasks (the
//! JSON a `list_triggers` call returns) with the docs, so a task that runs
//! without a doc, or a doc that claims a task runs, is found.

use std::path::Path;

use anyhow::{Context, Result};
use serde::Deserialize;

use super::sources::{TaskDoc, parse_doc, read_docs};

#[derive(Debug, Deserialize)]
struct Export {
    data: Vec<Task>,
}

/// One scheduled task as the vendor lists it.
#[derive(Debug, Deserialize)]
struct Task {
    id: String,
    name: String,
    #[serde(default)]
    cron_expression: String,
    #[serde(default)]
    enabled: bool,
}

/// Splits `CRON_TZ=America/New_York 47 14 * * 1` into (time zone, cron).
fn split_tz(expr: &str) -> (String, String) {
    let expr = expr.trim();
    if let Some(rest) = expr.strip_prefix("CRON_TZ=")
        && let Some((tz, cron)) = rest.split_once(char::is_whitespace)
    {
        return (tz.to_string(), cron.trim().to_string());
    }
    ("UTC".to_string(), expr.to_string())
}

/// The SCH-002 problems between the docs under `root` and an export.
pub fn compare_live(root: &Path, export: &str) -> Result<Vec<String>> {
    let docs: Vec<(String, TaskDoc)> = read_docs(root)?
        .into_iter()
        .filter_map(|(path, text)| parse_doc(&text).ok().map(|d| (path, d)))
        .collect();
    compare(&docs, export)
}

fn compare(docs: &[(String, TaskDoc)], export: &str) -> Result<Vec<String>> {
    let tasks: Vec<Task> = match serde_json::from_str::<Export>(export) {
        Ok(e) => e.data,
        Err(_) => serde_json::from_str(export).context(
            "reading the scheduled task export (a list_triggers result or its `data` array)",
        )?,
    };
    let mut problems = Vec::new();
    for task in tasks.iter().filter(|t| !t.cron_expression.is_empty()) {
        let doc = docs
            .iter()
            .find(|(_, d)| d.trigger.as_deref() == Some(task.id.as_str()));
        let Some((path, doc)) = doc else {
            if task.enabled {
                problems.push(format!(
                    "error[SCH-002] scheduled task \"{}\" ({}) runs but no doc in standards/docs/scheduled-tasks/ names its trigger",
                    task.name, task.id
                ));
            }
            continue;
        };
        let (tz, cron) = split_tz(&task.cron_expression);
        if task.enabled && doc.state != "live" {
            problems.push(format!(
                "error[SCH-002] {path}: \"{}\" ({}) is enabled but the doc says `state: {}`",
                task.name, task.id, doc.state
            ));
        }
        if !task.enabled && doc.state == "live" {
            problems.push(format!(
                "error[SCH-002] {path}: the doc says live but \"{}\" ({}) is disabled",
                task.name, task.id
            ));
        }
        let paused = doc.paused_schedule.as_deref() == Some(cron.as_str());
        if (cron != doc.schedule && !paused) || tz != doc.timezone {
            problems.push(format!(
                "error[SCH-002] {path}: \"{}\" runs `{cron}` {tz} but the doc says `{}` {}",
                task.name, doc.schedule, doc.timezone
            ));
        }
    }
    for (path, doc) in docs.iter().filter(|(_, d)| d.state == "live") {
        if !tasks
            .iter()
            .any(|t| Some(t.id.as_str()) == doc.trigger.as_deref())
        {
            problems.push(format!(
                "error[SCH-002] {path}: the doc says live but no scheduled task has trigger {}",
                doc.trigger.as_deref().unwrap_or("?")
            ));
        }
    }
    Ok(problems)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn doc(state: &str, trigger: &str, schedule: &str, tz: &str) -> TaskDoc {
        TaskDoc {
            name: "T".into(),
            runner: "claude".into(),
            schedule: schedule.into(),
            timezone: tz.into(),
            state: state.into(),
            trigger: Some(trigger.into()),
            paused_schedule: None,
        }
    }

    #[test]
    fn splits_the_time_zone() {
        assert_eq!(
            split_tz("CRON_TZ=America/New_York 47 14 * * 1"),
            ("America/New_York".into(), "47 14 * * 1".into())
        );
        assert_eq!(split_tz("53 * * * *"), ("UTC".into(), "53 * * * *".into()));
    }

    #[test]
    fn matching_docs_pass() -> Result<()> {
        let docs = vec![
            ("a.md".into(), doc("live", "trig_a", "53 * * * *", "UTC")),
            (
                "b.md".into(),
                doc("off", "trig_b", "41 5 * * 1", "America/New_York"),
            ),
        ];
        let export = r#"{"data":[
            {"id":"trig_a","name":"A","cron_expression":"53 * * * *","enabled":true},
            {"id":"trig_b","name":"B","cron_expression":"CRON_TZ=America/New_York 41 5 * * 1","enabled":false},
            {"id":"trig_old","name":"Old","cron_expression":"57 * * * *","enabled":false},
            {"id":"trig_once","name":"Reminder","cron_expression":"","enabled":true}
        ]}"#;
        assert!(compare(&docs, export)?.is_empty());
        Ok(())
    }

    #[test]
    fn finds_hidden_and_stale_tasks() -> Result<()> {
        let docs = vec![
            ("a.md".into(), doc("off", "trig_a", "53 * * * *", "UTC")),
            ("b.md".into(), doc("live", "trig_b", "0 1 * * *", "UTC")),
            ("c.md".into(), doc("live", "trig_gone", "0 2 * * *", "UTC")),
        ];
        let export = r#"[
            {"id":"trig_a","name":"A","cron_expression":"53 * * * *","enabled":true},
            {"id":"trig_b","name":"B","cron_expression":"0 3 * * *","enabled":false},
            {"id":"trig_hidden","name":"Hidden","cron_expression":"0 4 * * *","enabled":true}
        ]"#;
        let problems = compare(&docs, export)?;
        let all = problems.join("\n");
        assert!(all.contains("a.md: \"A\" (trig_a) is enabled but the doc says `state: off`"));
        assert!(all.contains("b.md: the doc says live but \"B\" (trig_b) is disabled"));
        assert!(all.contains("b.md: \"B\" runs `0 3 * * *`"));
        assert!(
            all.contains("c.md: the doc says live but no scheduled task has trigger trig_gone")
        );
        assert!(all.contains("\"Hidden\" (trig_hidden) runs but no doc"));
        assert_eq!(problems.len(), 5);
        Ok(())
    }

    #[test]
    fn a_paused_schedule_matches() -> Result<()> {
        let mut pacer = doc("live", "trig_p", "53 * * * *", "UTC");
        pacer.paused_schedule = Some("53 5-8 * * 5".into());
        let docs = vec![("p.md".into(), pacer)];
        let paused =
            r#"[{"id":"trig_p","name":"P","cron_expression":"53 5-8 * * 5","enabled":true}]"#;
        assert!(compare(&docs, paused)?.is_empty());
        let other = r#"[{"id":"trig_p","name":"P","cron_expression":"53 6 * * 5","enabled":true}]"#;
        assert_eq!(compare(&docs, other)?.len(), 1);
        Ok(())
    }

    #[test]
    fn rejects_garbage() {
        assert!(compare(&[], "not json").is_err());
    }
}
