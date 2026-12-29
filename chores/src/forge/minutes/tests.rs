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
    // Two jobs are too few for a p90, so only the forge total warns.
    assert_eq!(
        c.iter().map(|(l, _)| *l).collect::<Vec<_>>(),
        [Level::Ok, Level::Warn]
    );
    assert!(c[0].1.contains("not checked, only 2 jobs"));
}

#[test]
fn a_p90_is_checked_from_ten_jobs() {
    let mut jobs: Vec<JobRun> = (0..8)
        .map(|_| job("Pane redeploy", "ci", 300, 5.0))
        .collect();
    jobs.push(job("Pane redeploy", "ci", 900, 15.0));
    jobs.push(job("Pane redeploy", "ci", 900, 15.0));
    let budgets: Budgets = toml::from_str(
        r#"
        [[workflow]]
        forge = "github"
        name = "Pane redeploy"
        p90_seconds = 400
        "#,
    )
    .unwrap();
    let few = summarize("github", 1, &jobs[1..]);
    assert_eq!(check(&budgets, &[few])[0].0, Level::Ok);
    let enough = summarize("github", 1, &jobs);
    let c = check(&budgets, &[enough]);
    assert_eq!(c[0].0, Level::Over);
    assert_eq!(
        super::annotations(&c, true),
        [
            "::error::github Pane redeploy: p90 job 900 s (budget 400 s) (budgets in forge/ci-budgets.toml)"
        ]
    );
    assert_eq!(
        super::annotations(&c, false),
        [
            "OVER: github Pane redeploy: p90 job 900 s (budget 400 s) (budgets in forge/ci-budgets.toml)"
        ]
    );
}

fn args(from: Option<std::path::PathBuf>, out: Option<std::path::PathBuf>) -> super::Args {
    super::Args {
        repo: Vec::new(),
        days: 3,
        month: false,
        trend: None,
        from,
        out,
        top: 5,
        threads: 1,
        check: true,
        json: false,
    }
}

/// The repo root, where the real `forge/ci-budgets.toml` lives.
fn root() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .to_path_buf()
}

fn no_token(host: &str) -> anyhow::Result<String> {
    anyhow::bail!("no token for {host} in a --from run")
}

#[test]
fn a_saved_run_is_read_back_written_out_and_checked() {
    let t = tempfile::tempdir().unwrap();
    let (saved, out) = (t.path().join("jobs.jsonl"), t.path().join("out.jsonl"));
    let jobs = vec![
        job("Pull Request CI", "ci (a)", 120, 2.0),
        job("Nightly CI", "all", 60, 1.0),
    ];
    super::write_jsonl(&saved, &jobs).unwrap();
    // A blank line in a saved file is skipped.
    std::fs::write(&saved, std::fs::read_to_string(&saved).unwrap() + "\n").unwrap();
    let within = super::run_with(
        &root(),
        &args(Some(saved), Some(out.clone())),
        &super::Curl,
        &no_token,
    )
    .unwrap();
    assert!(within, "a few short jobs stay within the real budgets");
    assert_eq!(super::read_jsonl(&out).unwrap(), jobs);
}

#[test]
fn a_run_needs_a_whole_day_and_readable_jobs() {
    let t = tempfile::tempdir().unwrap();
    let mut a = args(None, None);
    a.days = 0;
    let err = super::run_with(&root(), &a, &super::Curl, &no_token).unwrap_err();
    assert!(err.to_string().contains("--days"), "{err}");
    let bad = t.path().join("bad.jsonl");
    std::fs::write(&bad, "not a job\n").unwrap();
    assert!(super::run_with(&root(), &args(Some(bad), None), &super::Curl, &no_token).is_err());
    let missing = t.path().join("missing.jsonl");
    assert!(super::run_with(&root(), &args(Some(missing), None), &super::Curl, &no_token).is_err());
}

#[test]
fn a_check_without_a_budgets_file_is_an_error() {
    let t = tempfile::tempdir().unwrap();
    let saved = t.path().join("jobs.jsonl");
    super::write_jsonl(&saved, &[job("Nightly CI", "all", 60, 1.0)]).unwrap();
    let err =
        super::run_with(t.path(), &args(Some(saved), None), &super::Curl, &no_token).unwrap_err();
    assert!(err.to_string().contains("ci-budgets.toml"), "{err}");
}

#[test]
fn a_trend_reads_a_folder_and_needs_no_token_or_budgets() {
    let t = tempfile::tempdir().unwrap();
    super::write_jsonl(
        &t.path().join("day.jsonl"),
        &[job("Nightly CI", "all", 60, 1.0)],
    )
    .unwrap();
    for json in [false, true] {
        let mut a = args(None, None);
        a.trend = Some(t.path().to_path_buf());
        a.json = json;
        assert!(super::run_with(t.path(), &a, &super::Curl, &no_token).unwrap());
    }
}

#[test]
fn counts_convert_both_ways() {
    assert!((super::float(90) - 90.0).abs() < f64::EPSILON);
    assert_eq!(super::whole(2.5), 3);
    assert_eq!(super::whole(-4.0), 0);
    assert_eq!(super::whole(1e20), u64::from(u32::MAX));
}
