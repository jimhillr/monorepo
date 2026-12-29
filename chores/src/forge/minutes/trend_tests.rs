use super::JobRun;
use super::trend::{read_dir, render, trends};

fn job(workflow: &str, branch: &str, run_id: u64, started: &str, billed: f64) -> JobRun {
    JobRun {
        forge: "github".into(),
        workflow: workflow.into(),
        job: format!("ci ({branch})"),
        run_id,
        attempt: 1,
        event: "pull_request".into(),
        branch: branch.into(),
        conclusion: "success".into(),
        started: started.into(),
        seconds: 60,
        queued_seconds: 0,
        runner: "ubuntu-24.04".into(),
        billed_minutes: billed,
    }
}

const PR: &str = "Pull Request CI";
const MAIN: &str = "Push Main CI/CD";

#[test]
fn a_day_counts_each_pull_request_and_landing_once() {
    let jobs = [
        // Two pushes of pull request a, one of b.
        job(PR, "claude/a", 1, "2026-12-01T10:00:00Z", 4.0),
        job(PR, "claude/a", 2, "2026-12-01T11:00:00Z", 2.0),
        job(PR, "claude/b", 3, "2026-12-01T23:59:59Z", 6.0),
        job(MAIN, "main", 4, "2026-12-01T12:00:00Z", 5.0),
        // The next day has no pull request.
        job("Nightly CI", "main", 5, "2026-12-02T00:00:00Z", 7.0),
    ];
    let t = trends(&jobs);
    assert_eq!(t.len(), 1);
    let days = &t[0].days;
    assert_eq!(days.len(), 2);
    assert_eq!(days[0].day, "2026-12-01");
    assert_eq!((days[0].pull_requests, days[0].landings), (2, 1));
    assert_eq!(days[0].pr_minutes_each, Some(6.0));
    assert_eq!(days[0].landing_minutes_each, Some(5.0));
    assert_eq!(days[1].pr_minutes_each, None);
    let text = render(&t, 1);
    assert!(
        text.contains("| 2026-12-01 | 17 | 2 | 6.0 | 1 | 5.0 |"),
        "{text}"
    );
    assert!(
        text.contains("| 2026-12-02 | 7 | 0 | - | 0 | - |"),
        "{text}"
    );
    // Only the biggest job, since top is 1.
    assert!(
        text.contains("| Nightly CI / ci (main) | 1 | 7 |"),
        "{text}"
    );
    assert!(!text.contains("ci (claude/b)"), "{text}");
}

#[test]
fn the_slowest_jobs_come_from_the_newest_days_only() {
    let mut jobs = vec![job(PR, "old", 1, "2026-12-01T10:00:00Z", 900.0)];
    for d in 2..=8 {
        jobs.push(job(PR, "new", d, &format!("2026-12-0{d}T10:00:00Z"), 1.0));
    }
    let t = trends(&jobs);
    assert_eq!(t[0].days.len(), 8);
    assert_eq!(t[0].slowest.len(), 1);
    assert_eq!(t[0].slowest[0].name, "Pull Request CI / ci (new)");
}

#[test]
fn a_day_kept_twice_is_counted_once() {
    let t = tempfile::tempdir().unwrap();
    let jobs = [job(PR, "a", 1, "2026-12-01T10:00:00Z", 4.0)];
    super::write_jsonl(&t.path().join("1.jsonl"), &jobs).unwrap();
    super::write_jsonl(&t.path().join("2.jsonl"), &jobs).unwrap();
    std::fs::write(t.path().join("notes.md"), "not jobs").unwrap();
    assert_eq!(read_dir(t.path()).unwrap(), jobs);
}

#[test]
fn a_folder_without_job_files_is_an_error() {
    let t = tempfile::tempdir().unwrap();
    let error = read_dir(t.path()).unwrap_err().to_string();
    assert!(error.contains("no .jsonl"), "{error}");
    assert!(read_dir(&t.path().join("missing")).is_err());
}
