//! `--month` answers "may one more MR open on GitLab": a wrong yes spends
//! minutes we don't have, a wrong no idles a forge.

use serde_json::{Value, json};

use super::fetch_tests::{Host, day, ok};
use super::month::{bounds, month};
use super::stats::Budgets;
use super::{Args, JobRun, fetch, this_month};

fn job(started: &str, minutes: f64) -> Value {
    json!({"name": "audit", "status": "success", "duration": minutes * 60.0,
           "created_at": started, "started_at": started,
           "pipeline": {"id": 7, "ref": "b", "source": "merge_request_event"}})
}

fn read(jobs: &[Value]) -> Vec<JobRun> {
    jobs.iter()
        .filter_map(|j| fetch::gitlab_job(&j["pipeline"], j))
        .collect()
}

const BUDGET: &str = "[forge.gitlab]\nmonthly_minutes = 300\n";

fn budgets() -> Budgets {
    toml::from_str(BUDGET).unwrap()
}

#[test]
fn a_month_runs_from_its_first_day_to_the_next_months() {
    for (today, first, next) in [
        ("2026-12-28", "2026-12-01", "2027-01-01"),
        ("2026-12-01", "2026-12-01", "2027-01-01"),
        ("2027-01-31", "2027-01-01", "2027-02-01"),
        ("2027-02-28", "2027-02-01", "2027-03-01"),
        ("2028-02-29", "2028-02-01", "2028-03-01"),
    ] {
        assert_eq!(bounds(day(today)), (day(first), day(next)), "{today}");
    }
}

#[test]
fn only_this_months_jobs_count() {
    let jobs = read(&[
        job("2026-12-28T09:00:00Z", 1.5),
        job("2026-12-01T00:00:00Z", 2.0),
        job("2026-11-30T23:59:59Z", 50.0),
    ]);
    let m = month(day("2026-12-28"), &jobs, &budgets()).unwrap();
    assert_eq!(m.jobs, 2);
    assert_eq!(
        m.line(),
        "gitlab: 3.5 of 300 CI minutes used since 2026-12-01 (UTC), 296.5 left; one more MR fits\n"
    );
}

#[test]
fn no_more_fits_from_the_budget_on() {
    let at = |used: f64| {
        let jobs = read(&[job("2026-12-02T10:00:00Z", used)]);
        month(day("2026-12-28"), &jobs, &budgets()).unwrap()
    };
    assert!(at(299.9).one_more_fits);
    assert!(!at(300.0).one_more_fits);
    assert_eq!(
        at(412.0).line(),
        "gitlab: 412.0 of 300 CI minutes used since 2026-12-01 (UTC), 0.0 left; don't open another MR there before 2027-01-01\n"
    );
}

#[test]
fn no_budget_is_an_error() {
    let err = month(day("2026-12-28"), &[], &Budgets::default()).unwrap_err();
    assert!(err.to_string().contains("[forge.gitlab]"), "{err}");
}

/// Runs `--month` on 2026-12-28 against a GitLab that lists `pages` of jobs,
/// newest first. Answers whether one more fits, and the pages asked for.
fn run(pages: Vec<Vec<Value>>) -> (bool, Vec<String>) {
    let host = Host::new(move |url: &str, _| {
        let page: usize = url.rsplit_once("&page=").unwrap().1.parse().unwrap();
        ok(&json!(pages.get(page - 1).cloned().unwrap_or_default()))
    });
    let t = tempfile::tempdir().unwrap();
    std::fs::create_dir(t.path().join("forge")).unwrap();
    std::fs::write(t.path().join(super::BUDGETS), BUDGET).unwrap();
    let args = Args {
        trend: None,
        repo: Vec::new(),
        days: 7,
        month: true,
        from: None,
        out: None,
        top: 5,
        threads: 1,
        check: false,
        json: false,
    };
    let token = |_: &str| Ok("t0ken".to_string());
    let fits = this_month(t.path(), &args, day("2026-12-28"), &host, &token).unwrap();
    (fits, host.asked())
}

#[test]
fn every_page_back_to_the_first_is_added_up() {
    let full = |date: &str, minutes: f64| vec![job(date, minutes); 100];
    let last_month = || full("2026-11-29T10:00:00Z", 9.0);
    // 100 + 199 minutes this month; 900 more in November don't count, and
    // nothing older is read.
    let (fits, asked) = run(vec![
        full("2026-12-20T10:00:00Z", 1.0),
        full("2026-12-02T10:00:00Z", 1.99),
        last_month(),
        last_month(),
    ]);
    assert!(fits);
    assert_eq!(asked.len(), 3, "{asked:?}");
    let (fits, _) = run(vec![
        full("2026-12-20T10:00:00Z", 1.0),
        full("2026-12-02T10:00:00Z", 2.0),
        last_month(),
    ]);
    assert!(!fits);
}

#[test]
fn a_job_that_waited_past_midnight_counts() {
    let mut waited = job("2026-12-01T00:01:00Z", 300.0);
    waited["created_at"] = json!("2026-11-30T23:50:00Z");
    assert!(!run(vec![vec![waited]]).0);
}
