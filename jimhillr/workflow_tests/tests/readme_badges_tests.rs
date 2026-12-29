//! The README's "Repo health" table has a badge for every workflow that runs
//! on `main` by itself (a push to `main` or a schedule), so a new check can't
//! go red without anyone seeing it. PR triage reads the same list
//! (standards/docs/repo-health.md). The table is written from
//! standards/repo-health.toml, which pane reads too.

use std::fs;
use workflow_tests::*;

/// Workflows that run on a push to `main` or on a schedule.
fn main_workflows() -> Vec<String> {
    let dir = get_repo_root().join(".github/workflows");
    let mut found = Vec::new();
    for entry in fs::read_dir(&dir).unwrap_or_else(|e| panic!("read_dir: {e}")) {
        let path = entry.unwrap_or_else(|e| panic!("entry: {e}")).path();
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or_default()
            .to_string();
        if !name.ends_with(".yml") {
            continue;
        }
        let content = fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {name}: {e}"));
        let parsed: serde_yaml::Value =
            serde_yaml::from_str(&content).unwrap_or_else(|e| panic!("parse {name}: {e}"));
        let on = &parsed["on"];
        let scheduled = !on["schedule"].is_null();
        let on_main_push = on["push"]["branches"]
            .as_sequence()
            .is_some_and(|b| b.iter().any(|v| v.as_str() == Some("main")));
        if scheduled || on_main_push {
            found.push(name);
        }
    }
    found.sort();
    found
}

#[test]
fn test_main_workflows_are_found() {
    let workflows = main_workflows();
    for expected in ["push-main.yml", "nightly-ci.yml", "infra-mint.yml"] {
        assert!(
            workflows.iter().any(|w| w == expected),
            "{expected} should count as a workflow that runs on main, got {workflows:?}"
        );
    }
}

#[test]
fn test_readme_has_a_health_badge_for_every_main_workflow() {
    let readme = fs::read_to_string(get_repo_root().join("README.md"))
        .unwrap_or_else(|e| panic!("read README.md: {e}"));
    let health = readme
        .split("## Repo health")
        .nth(1)
        .unwrap_or_else(|| panic!("README.md should have a \"## Repo health\" section"));
    for file in main_workflows() {
        let badge =
            format!("https://github.com/jimhillr/monorepo/actions/workflows/{file}/badge.svg");
        assert!(
            health.contains(&badge),
            "README.md's Repo health table should have a badge for {file} ({badge}): add it to standards/repo-health.toml and run `chores repo-health --write`"
        );
    }
}

#[test]
fn test_health_badges_point_at_existing_workflows() {
    let readme = fs::read_to_string(get_repo_root().join("README.md"))
        .unwrap_or_else(|e| panic!("read README.md: {e}"));
    let marker = "https://github.com/jimhillr/monorepo/actions/workflows/";
    for part in readme.split(marker).skip(1) {
        let Some((file, _)) = part.split_once("/badge.svg") else {
            continue;
        };
        if file.starts_with("dynamic/") || file.contains(')') {
            continue;
        }
        assert!(
            get_workflow_path(file).exists(),
            "README.md has a badge for {file}, which doesn't exist"
        );
    }
}

/// How often a cron expression runs, as the health table's `runs` words:
/// one month is yearly, some months quarterly, every month monthly, a weekday
/// weekly, anything else daily or more often.
fn cadence(cron: &str) -> &'static str {
    let fields: Vec<&str> = cron.split_whitespace().collect();
    let [_, _, day, month, weekday] = fields[..] else {
        panic!("cron {cron:?} should have 5 fields");
    };
    match (day, month, weekday) {
        ("*", _, "*") => "daily",
        ("*", _, _) => "weekly",
        (_, "*", _) => "monthly",
        (_, month, _) if month.parse::<u8>().is_ok() => "yearly",
        _ => "quarterly",
    }
}

#[test]
fn test_cadence_of_a_cron() {
    assert_eq!(cadence("43 12 * * *"), "daily");
    assert_eq!(cadence("0 10 * * 0"), "weekly");
    assert_eq!(cadence("5 4 1 * *"), "monthly");
    assert_eq!(cadence("23 14 1 1,4,7,10 *"), "quarterly");
    assert_eq!(cadence("10 8 1 1 *"), "yearly");
}

/// Pane turns a light red as "No report" when its next report is late for
/// the row's `runs` words, so the words must say what the cron does. When
/// Nightly CI moved to Sundays and its row still said "Daily", its light was
/// red five days a week (2026-12-24).
#[test]
fn test_health_rows_say_how_often_their_workflow_runs() {
    let root = get_repo_root();
    let text = fs::read_to_string(root.join("standards/repo-health.toml"))
        .unwrap_or_else(|e| panic!("read repo-health.toml: {e}"));
    let health: toml::Value =
        toml::from_str(&text).unwrap_or_else(|e| panic!("parse repo-health.toml: {e}"));
    let list = |v: &toml::Value, key: &str| -> Vec<toml::Value> {
        v.get(key)
            .and_then(|l| l.as_array())
            .cloned()
            .unwrap_or_default()
    };
    let mut checked = 0;
    for row in list(&health, "domain").iter().flat_map(|d| list(d, "row")) {
        let runs = row["runs"].as_str().unwrap_or_default().to_lowercase();
        // Only during NFL games: many crons, and its own words.
        if runs.starts_with("hourly") {
            continue;
        }
        for badge in list(&row, "badge") {
            let link = badge["link"].as_str().unwrap_or_default();
            let Some((_, file)) = link.split_once("/actions/workflows/") else {
                continue;
            };
            let file = file.split('?').next().unwrap_or_default();
            // Dependabot's dynamic workflow has no file here.
            let Ok(workflow) = fs::read_to_string(root.join(".github/workflows").join(file)) else {
                continue;
            };
            let parsed: serde_yaml::Value =
                serde_yaml::from_str(&workflow).unwrap_or_else(|e| panic!("parse {file}: {e}"));
            for cron in parsed["on"]["schedule"].as_sequence().into_iter().flatten() {
                let cron = cron["cron"].as_str().unwrap_or_default();
                // One more run a year makes no report late (Weekly CD).
                if cadence(cron) == "yearly" {
                    continue;
                }
                assert!(
                    runs.starts_with(cadence(cron)),
                    "{file} runs {} ({cron}), but its row in standards/repo-health.toml says {runs:?}: fix `runs` and run `chores repo-health --write`",
                    cadence(cron)
                );
                checked += 1;
            }
        }
    }
    assert!(checked > 10, "only {checked} schedules checked");
}
