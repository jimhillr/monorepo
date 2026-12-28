//! Reading CI jobs from a forge: a job missed or counted twice here is a
//! wrong CI minutes budget.

use std::sync::Mutex;

use anyhow::Result;
use serde_json::{Value, json};

use super::JobRun;
use super::fetch::Reader;
use super::time::epoch;
use crate::forge::client::Repo;
use crate::forge::http::{Request, Response, Transport};

/// A forge that answers each URL with `answer`, and keeps what was asked.
pub(super) struct Host<F> {
    answer: F,
    asked: Mutex<Vec<String>>,
}

impl<F: Fn(&str, usize) -> Result<Response> + Sync> Host<F> {
    pub(super) fn new(answer: F) -> Self {
        Host {
            answer,
            asked: Mutex::new(Vec::new()),
        }
    }

    fn reader(&self, forge: &str) -> Reader<'_> {
        Reader {
            repo: Repo::parse(forge).unwrap(),
            token: "t0ken".into(),
            transport: self,
        }
    }

    pub(super) fn asked(&self) -> Vec<String> {
        self.asked.lock().unwrap().clone()
    }
}

impl<F: Fn(&str, usize) -> Result<Response> + Sync> Transport for Host<F> {
    /// `answer` gets the URL and how often it was asked before.
    fn send(&self, request: &Request, token: &str) -> Result<Response> {
        assert_eq!(token, "t0ken");
        let mut asked = self.asked.lock().unwrap();
        let before = asked.iter().filter(|u| **u == request.url).count();
        asked.push(request.url.clone());
        drop(asked);
        (self.answer)(&request.url, before)
    }
}

fn reply(status: u16, body: &Value) -> Response {
    Response {
        status,
        headers: Vec::new(),
        body: body.to_string(),
    }
}

pub(super) fn ok(body: &Value) -> Result<Response> {
    Ok(reply(200, body))
}

pub(super) fn day(date: &str) -> i64 {
    epoch(&format!("{date}T00:00:00Z")).unwrap() / 86_400
}

fn github_run(id: u64, conclusion: &str) -> Value {
    json!({"id": id, "name": "CI", "conclusion": conclusion})
}

fn github_jobs(names: &[String]) -> Value {
    let jobs: Vec<Value> = names
        .iter()
        .map(|name| {
            json!({
                "name": name, "conclusion": "success", "labels": ["ubuntu-24.04"],
                "started_at": "2026-12-01T10:00:00Z", "completed_at": "2026-12-01T10:01:00Z",
            })
        })
        .collect();
    json!({"jobs": jobs})
}

fn names(jobs: &[JobRun]) -> Vec<&str> {
    jobs.iter().map(|j| j.job.as_str()).collect()
}

/// The run ID in a `.../actions/runs/<id>/jobs` URL.
fn run_of(url: &str) -> Option<u64> {
    let (_, rest) = url.split_once("/actions/runs/")?;
    rest.split_once("/jobs")?.0.parse().ok()
}

#[test]
fn a_busy_window_is_split_so_no_run_is_lost() {
    // GitHub lists at most 1,000 runs for one search.
    let host = Host::new(|url: &str, _| {
        if let Some(id) = run_of(url) {
            return ok(&github_jobs(&[format!("job of {id}")]));
        }
        let first = "created=2026-12-01T00:00:00Z..2026-12-01T23:59:59Z";
        let second = "created=2026-12-02T00:00:00Z..2026-12-02T23:59:59Z";
        if url.contains(first) {
            let runs = [github_run(1, "success"), github_run(2, "skipped")];
            ok(&json!({"total_count": 700, "workflow_runs": runs}))
        } else if url.contains(second) {
            ok(&json!({"total_count": 800, "workflow_runs": [github_run(3, "failure")]}))
        } else {
            ok(&json!({"total_count": 1500, "workflow_runs": [github_run(1, "success")]}))
        }
    });
    let jobs = host
        .reader("github")
        .jobs(day("2026-12-01"), day("2026-12-03"), 2)
        .unwrap();
    // Run 1 once, though both searches show it; run 2 was skipped.
    assert_eq!(names(&jobs), ["job of 1", "job of 3"]);
}

#[test]
fn every_page_of_a_runs_jobs_is_read() {
    let host = Host::new(|url: &str, _| {
        if run_of(url).is_none() {
            return ok(&json!({"total_count": 1, "workflow_runs": [github_run(1, "success")]}));
        }
        let page = if url.ends_with("&page=1") {
            0..100
        } else {
            100..130
        };
        ok(&github_jobs(
            &page.map(|i| format!("job {i}")).collect::<Vec<_>>(),
        ))
    });
    let from = day("2026-12-01");
    let jobs = host.reader("github").jobs(from, from + 1, 1).unwrap();
    assert_eq!(jobs.len(), 130);
}

#[test]
fn a_few_unreadable_runs_are_left_out_but_more_fail() {
    let read = |runs: u64| {
        let host = Host::new(move |url: &str, _| match run_of(url) {
            Some(1) => Ok(reply(404, &json!({}))),
            Some(id) => ok(&github_jobs(&[format!("job of {id}")])),
            None => {
                let list: Vec<Value> = (1..=runs).map(|i| github_run(i, "success")).collect();
                ok(&json!({"total_count": runs, "workflow_runs": list}))
            }
        });
        let from = day("2026-12-01");
        host.reader("github").jobs(from, from + 1, 4)
    };
    assert_eq!(read(60).unwrap().len(), 59);
    let error = format!("{:#}", read(10).unwrap_err());
    assert!(error.contains("1 of 10 runs unreadable"), "{error}");
    assert!(error.contains("404"), "{error}");
}

#[test]
fn gitlab_counts_child_pipelines_and_only_the_days_asked_for() {
    let host = Host::new(|url: &str, _| {
        let job = |name: &str| {
            json!([{"name": name, "status": "success", "duration": 60.0,
                    "started_at": "2026-12-01T10:00:00Z"}])
        };
        if url.contains("/pipelines?") {
            // Updated in the window, but 8 was created before it.
            ok(&json!([
                {"id": 7, "created_at": "2026-12-01T09:00:00Z", "source": "push"},
                {"id": 8, "created_at": "2026-11-30T23:59:59Z", "source": "push"},
            ]))
        } else if url.contains("/pipelines/7/jobs") {
            ok(&job("parent"))
        } else if url.contains("/pipelines/7/bridges") {
            ok(&json!([{"downstream_pipeline": {"id": 70}}, {"downstream_pipeline": null}]))
        } else if url.contains("/pipelines/70/jobs") {
            ok(&job("child"))
        } else {
            ok(&json!([]))
        }
    });
    let from = day("2026-12-01");
    let jobs = host.reader("gitlab").jobs(from, from + 1, 1).unwrap();
    assert_eq!(names(&jobs), ["child", "parent"]);
    let asked = host.asked();
    assert!(
        asked.iter().all(|u| !u.contains("/pipelines/8/")),
        "{asked:?}"
    );
    // Retried jobs used minutes too.
    assert!(
        asked
            .iter()
            .filter(|u| u.contains("/jobs?"))
            .all(|u| u.contains("include_retried=true")),
        "{asked:?}"
    );
}

#[test]
fn a_long_rate_limit_stops_at_once_instead_of_asking_again() {
    let host = Host::new(|_: &str, _| {
        Ok(Response {
            headers: vec![("retry-after".into(), "3600".into())],
            ..reply(429, &json!({}))
        })
    });
    let error = host.reader("github").get("/rate_limit").unwrap_err();
    assert!(error.to_string().contains("rate-limited us"), "{error}");
    assert_eq!(host.asked().len(), 1);
}

#[test]
fn a_server_error_is_retried() {
    let host = Host::new(|_: &str, before| {
        if before == 0 {
            Ok(reply(502, &json!({})))
        } else {
            ok(&json!({"fine": true}))
        }
    });
    let got = host.reader("gitlab").get("/version").unwrap();
    assert_eq!(got["fine"], true);
    assert_eq!(host.asked().len(), 2);
}
