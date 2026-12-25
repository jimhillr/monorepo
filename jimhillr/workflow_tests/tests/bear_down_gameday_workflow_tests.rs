//! Tests for .github/workflows/bear-down-gameday.yml, which redeploys
//! bear_down from main every 10 minutes at most on NFL game days (bear_down decision 0015).

use serde_yaml::Value;
use std::fs;
use workflow_tests::*;

fn workflow() -> Value {
    let text = fs::read_to_string(get_workflow_path("bear-down-gameday.yml"))
        .expect("read bear-down-gameday.yml");
    serde_yaml::from_str(&text).expect("parse bear-down-gameday.yml")
}

#[test]
fn test_it_deploys_only_bear_down_through_the_shared_workflow() {
    let job = &workflow()["jobs"]["redeploy"];
    assert_eq!(
        job["uses"].as_str(),
        Some("./.github/workflows/mise-projects.yml")
    );
    assert_eq!(
        job["with"]["project"].as_str(),
        Some("bear_down/cloudflare")
    );
    assert_eq!(job["with"]["deploy"].as_bool(), Some(true));
    assert!(
        job["with"]["ref"].is_null(),
        "the deploy must come from main, the triggering commit of a schedule"
    );
}

#[test]
fn test_it_runs_every_10_minutes_at_most_and_only_in_season() {
    let wf = workflow();
    let crons: Vec<&str> = wf["on"]["schedule"]
        .as_sequence()
        .expect("a schedule")
        .iter()
        .filter_map(|entry| entry["cron"].as_str())
        .collect();
    assert!(!crons.is_empty(), "the workflow should have a schedule");
    for cron in crons {
        let fields: Vec<&str> = cron.split_whitespace().collect();
        assert_eq!(fields.len(), 5, "{cron} should have five fields");
        let (range, step) = fields[0]
            .split_once('/')
            .expect("the minute field should be a range with a step");
        let step: u8 = step.parse().expect("a numeric step");
        assert!(
            step >= 10,
            "{cron} should run every 10 minutes at most, so a check never overlaps the next"
        );
        assert!(
            !range.starts_with('0') && range != "*",
            "{cron} should start off the top of the hour, GitHub's busiest time"
        );
        assert_ne!(fields[1], "*", "{cron} should name its game-window hours");
        // A weekday all season, or the dates of the Christmas games.
        let weekdays = fields[2] == "*" && fields[3] == "9-12,1,2" && fields[4] != "*";
        let christmas = matches!(fields[2], "25" | "26") && fields[3] == "12" && fields[4] == "*";
        assert!(
            weekdays || christmas,
            "{cron} should name its game days and run only in season"
        );
    }
}

/// Friday 2026-12-25 has three games, final near 21:15, 00:45 and 04:30 UTC.
#[test]
fn test_each_christmas_final_has_runs_after_it() {
    let wf = workflow();
    let runs: Vec<(&str, Vec<u8>)> = wf["on"]["schedule"]
        .as_sequence()
        .expect("a schedule")
        .iter()
        .filter_map(|entry| entry["cron"].as_str())
        .map(|cron| cron.split_whitespace().collect::<Vec<_>>())
        .filter(|fields| fields[3] == "12")
        .map(|fields| {
            let hours = match fields[1].split_once('-') {
                Some((from, to)) => (from.parse().unwrap()..=to.parse().unwrap()).collect(),
                None => fields[1].split(',').map(|h| h.parse().unwrap()).collect(),
            };
            (fields[2], hours)
        })
        .collect();
    for (day, hour) in [("25", 22), ("26", 1), ("26", 5)] {
        assert!(
            runs.iter()
                .any(|(d, hours)| *d == day && hours.contains(&hour)),
            "no run on December {day} at {hour}:00 UTC"
        );
    }
}

#[test]
fn test_it_reads_only_and_never_cancels_a_running_deploy() {
    let wf = workflow();
    assert_eq!(wf["permissions"]["contents"].as_str(), Some("read"));
    assert_eq!(
        wf["concurrency"]["group"].as_str(),
        Some("bear-down-gameday")
    );
    assert_eq!(
        wf["concurrency"]["cancel-in-progress"].as_bool(),
        Some(false)
    );
    assert!(
        wf["on"].get("workflow_dispatch").is_some(),
        "a person can start a rebuild by hand"
    );
}

#[test]
fn test_it_rebuilds_only_when_the_check_says_the_guide_is_stale() {
    let wf = workflow();
    let check = &wf["jobs"]["check"];
    assert_eq!(
        check["outputs"]["rebuild"].as_str(),
        Some("${{ steps.stale.outputs.rebuild }}")
    );
    let steps = check["steps"].as_sequence().expect("check has steps");
    let stale = steps
        .iter()
        .find(|step| step["id"].as_str() == Some("stale"))
        .expect("a step with id stale");
    let run = stale["run"]
        .as_str()
        .expect("the stale step runs a command");
    assert!(
        run.contains("bear_down_cli -- stale --live \"$LIVE_GUIDE\""),
        "the check is the bear_down CLI's stale subcommand, not an inline script: {run}"
    );
    assert!(
        run.ends_with(">> \"$GITHUB_OUTPUT\""),
        "its one stdout line is the job's output: {run}"
    );
    assert!(
        stale["env"]["LIVE_GUIDE"]
            .as_str()
            .is_some_and(|url| url.starts_with("https://bear-down.jimhillr.com/")),
        "it reads the guide the live site serves"
    );

    let redeploy = &wf["jobs"]["redeploy"];
    assert_eq!(redeploy["needs"].as_str(), Some("check"));
    let condition = redeploy["if"].as_str().expect("redeploy has a condition");
    assert!(condition.contains("needs.check.outputs.rebuild == 'true'"));
    assert!(
        condition.contains("github.event_name == 'workflow_dispatch'"),
        "a run started by hand always rebuilds"
    );
}
