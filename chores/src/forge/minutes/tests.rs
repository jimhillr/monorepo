use serde_json::json;

use super::stats::{Budgets, Level, check, summarize};
use super::{JobRun, fetch};

fn job(workflow: &str, name: &str, seconds: u64, billed: f64) -> JobRun {
    JobRun {
        forge: "github".into(),
        workflow: workflow.into(),
        job: name.into(),
        run_id: 1,
        attempt: 1,
        event: "pull_request".into(),
        branch: "b".into(),
        conclusion: "success".into(),
        started: "2026-12-01T10:00:00Z".into(),
        seconds,
        queued_seconds: 0,
        runner: "ubuntu-latest".into(),
        billed_minutes: billed,
    }
}

#[test]
fn github_rounds_each_job_up_and_skips_jobs_that_never_ran() {
    let run =
        json!({"id": 7, "name": "Pull Request CI", "event": "pull_request", "head_branch": "x"});
    let ran = json!({
        "name": "ci (bear_down)", "conclusion": "success", "run_attempt": 2,
        "created_at": "2026-12-01T10:00:00Z", "started_at": "2026-12-01T10:00:30Z",
        "completed_at": "2026-12-01T10:02:31Z", "labels": ["ubuntu-latest"],
        "runner_group_name": "GitHub Actions"
    });
    let j = fetch::github_job(&run, &ran).unwrap();
    assert_eq!((j.seconds, j.queued_seconds, j.attempt), (121, 30, 2));
    assert!((j.billed_minutes - 3.0).abs() < f64::EPSILON);
    let mac = json!({
        "name": "m", "conclusion": "success", "started_at": "2026-12-01T10:00:00Z",
        "completed_at": "2026-12-01T10:00:10Z", "labels": ["macos-15"],
        "runner_group_name": "GitHub Actions"
    });
    assert!((fetch::github_job(&run, &mac).unwrap().billed_minutes - 10.0).abs() < f64::EPSILON);
    let own = json!({
        "name": "o", "conclusion": "success", "started_at": "2026-12-01T10:00:00Z",
        "completed_at": "2026-12-01T10:05:00Z", "labels": ["self-hosted"],
        "runner_group_name": "Default"
    });
    assert!(fetch::github_job(&run, &own).unwrap().billed_minutes.abs() < f64::EPSILON);
    let skipped = json!({"name": "s", "conclusion": "skipped", "started_at": null});
    assert!(fetch::github_job(&run, &skipped).is_none());
}

#[test]
fn gitlab_uses_duration_times_the_cost_factor() {
    let p = json!({"id": 3, "source": "merge_request_event", "ref": "b"});
    let j = json!({
        "name": "audit", "status": "success", "started_at": "2026-12-01T10:00:00Z",
        "duration": 90.0, "queued_duration": 4.2, "pipeline": {"id": 3},
        "runner": {"is_shared": true, "description": "2-blue.saas-linux-medium-amd64"}
    });
    let r = fetch::gitlab_job(&p, &j).unwrap();
    assert_eq!(
        (r.workflow.as_str(), r.seconds, r.queued_seconds),
        ("merge_request_event", 90, 4)
    );
    assert!((r.billed_minutes - 3.0).abs() < f64::EPSILON);
}

#[test]
fn summarizes_and_checks_budgets() {
    let jobs = vec![
        job("Pull Request CI", "ci (a)", 600, 10.0),
        job("Pull Request CI", "ci (b)", 60, 1.0),
        job("Nightly CI", "all", 1200, 20.0),
    ];
    let s = summarize("github", 3, &jobs);
    assert_eq!(s.jobs, 3);
    assert!((s.monthly_minutes - 310.0).abs() < 1e-9);
    assert_eq!(s.by_workflow[0].name, "Nightly CI");
    assert_eq!(s.by_workflow[1].p90_seconds, 600);
    assert_eq!(s.by_week[0].name, "2026-11-30");
    let budgets: Budgets = toml::from_str(
        r#"
        [forge.github]
        monthly_minutes = 350
        [[workflow]]
        forge = "github"
        name = "Pull Request CI"
        p90_seconds = 300
        "#,
    )
    .unwrap();
    let c = check(&budgets, &[s]);
    assert_eq!(
        c.iter().map(|(l, _)| *l).collect::<Vec<_>>(),
        [Level::Warn, Level::Over]
    );
}
