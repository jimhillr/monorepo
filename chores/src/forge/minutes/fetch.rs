//! Reads finished CI jobs from a forge's API into [`JobRun`] records: GitHub
//! Actions workflow runs and their jobs, GitLab pipelines (with child
//! pipelines) and their jobs. Reads only; reads don't count against the
//! write budget, but a rate-limit answer still stops the command.

use std::sync::Mutex;

use anyhow::{Context, Result, bail};
use serde_json::Value;

use super::time::{civil, epoch};
use super::{JobRun, float, whole};
use crate::forge::budget::now;
use crate::forge::client::{Flavor, Repo, rate_limited};
use crate::forge::http::{Method, Request, Response, Transport, encode};

/// Pages of 100 jobs `gitlab_jobs_since` reads at most. 10,000 jobs are far
/// over a month's free minutes.
const MAX_JOB_PAGES: u32 = 100;

/// Read-only API access that worker threads can share.
pub struct Reader<'a> {
    pub repo: Repo,
    pub token: String,
    pub transport: &'a (dyn Transport + Sync),
}

impl Reader<'_> {
    /// One GET. A dropped connection is retried with backoff. A rate-limit
    /// answer, or a host about to give one, waits for the reset when it is
    /// at most 20 minutes away (these are reads, which spend no write
    /// budget); a longer wait fails.
    pub fn get(&self, path: &str) -> Result<Value> {
        let mut headers = vec!["User-Agent: jimhillr-chores".to_string()];
        if self.repo.flavor == Flavor::GitHub {
            headers.push("Accept: application/vnd.github+json".to_string());
            headers.push("X-GitHub-Api-Version: 2022-11-28".to_string());
        }
        let request = Request {
            method: Method::Get,
            url: format!("{}{path}", self.repo.api_base()),
            headers,
            body: None,
        };
        for _ in 0..4 {
            let r = self.send_retrying(&request, path)?;
            let at = now();
            let low = r
                .header("x-ratelimit-remaining")
                .or_else(|| r.header("ratelimit-remaining"))
                .and_then(|v| v.parse::<u64>().ok())
                .is_some_and(|left| left < 20);
            let limited = rate_limited(&r, at);
            if limited.is_some() || low {
                let reset = r
                    .header("x-ratelimit-reset")
                    .or_else(|| r.header("ratelimit-reset"))
                    .and_then(|v| v.parse::<u64>().ok());
                let until = limited
                    .as_ref()
                    .and_then(|l| l.until)
                    .or(reset)
                    .unwrap_or(at + 60);
                let wait = until.saturating_sub(at) + 5;
                if wait > 1200 {
                    bail!(
                        "{} rate-limited us on GET {path} for {wait} s; try later",
                        self.repo.host
                    );
                }
                eprintln!("{}: rate limit; waiting {wait} s", self.repo.host);
                std::thread::sleep(std::time::Duration::from_secs(wait));
                if limited.is_some() {
                    continue;
                }
            }
            if !(200..300).contains(&r.status) {
                bail!("GET {} answered {}", request.url, r.status);
            }
            return r.json();
        }
        bail!("{} kept rate-limiting GET {path}", self.repo.host)
    }

    fn send_retrying(&self, request: &Request, path: &str) -> Result<Response> {
        let mut tries = 0;
        loop {
            match self.transport.send(request, &self.token) {
                Ok(r) if r.status < 500 || tries >= 4 => return Ok(r),
                Ok(r) => {
                    tries += 1;
                    eprintln!("retrying GET {path} (HTTP {})", r.status);
                    std::thread::sleep(std::time::Duration::from_secs(2u64.pow(tries)));
                }
                Err(e) if tries < 4 => {
                    tries += 1;
                    eprintln!("retrying GET {path} ({e})");
                    std::thread::sleep(std::time::Duration::from_secs(2u64.pow(tries)));
                }
                Err(e) => return Err(e),
            }
        }
    }

    /// Every finished job of runs created on days `from..to` (days since
    /// 1970, `to` exclusive).
    pub fn jobs(&self, from: i64, to: i64, threads: usize) -> Result<Vec<JobRun>> {
        let runs = match self.repo.flavor {
            Flavor::GitHub => self.github_runs(from, to)?,
            Flavor::GitLab => self.gitlab_pipelines(from, to)?,
        };
        eprintln!(
            "{}: {} runs; reading their jobs",
            self.repo.host,
            runs.len()
        );
        let next = Mutex::new(runs.iter());
        let out = Mutex::new(Vec::new());
        let failed: Mutex<Vec<anyhow::Error>> = Mutex::new(Vec::new());
        std::thread::scope(|s| {
            for _ in 0..threads.max(1) {
                s.spawn(|| {
                    loop {
                        let Some(run) = next.lock().ok().and_then(|mut i| i.next()) else {
                            return;
                        };
                        let got = match self.repo.flavor {
                            Flavor::GitHub => self.github_jobs(run),
                            Flavor::GitLab => self.gitlab_jobs(run),
                        };
                        match got {
                            Ok(mut jobs) => {
                                if let Ok(mut o) = out.lock() {
                                    o.append(&mut jobs);
                                }
                            }
                            Err(e) => {
                                eprintln!("warning: skipped a run: {e:#}");
                                if let Ok(mut f) = failed.lock() {
                                    f.push(e);
                                }
                            }
                        }
                    }
                });
            }
        });
        // A few runs the host won't answer for are reported and left out;
        // more than 2% fails the command.
        let mut failed = failed.into_inner().unwrap_or_default();
        if failed.len() * 50 > runs.len().max(1) {
            return Err(failed.remove(0)).context(format!(
                "{} of {} runs unreadable",
                failed.len() + 1,
                runs.len()
            ));
        }
        let mut all = out.into_inner().unwrap_or_default();
        all.sort_by(|a, b| a.started.cmp(&b.started).then(a.job.cmp(&b.job)));
        Ok(all)
    }

    /// Workflow runs created in the window. GitHub returns at most 1,000
    /// runs for a filtered list, so a window whose `total_count` is over
    /// 1,000 is split in half until it fits (busy days here pass 1,000
    /// runs). Runs whose every job was skipped bill nothing and are left out.
    fn github_runs(&self, from: i64, to: i64) -> Result<Vec<Value>> {
        let mut runs = Vec::new();
        let mut windows = vec![(from * 86_400, to * 86_400)];
        while let Some((start, end)) = windows.pop() {
            let range = format!("{}..{}", stamp(start), stamp(end - 1));
            let mut total = 0;
            for page in 1..=10 {
                let v = self.get(&format!(
                    "/repos/{}/actions/runs?status=completed&created={range}&per_page=100&page={page}",
                    self.repo.path
                ))?;
                if page == 1 {
                    total = v["total_count"].as_u64().unwrap_or(0);
                    if total > 1000 && end - start > 600 {
                        let mid = start + (end - start) / 2;
                        windows.push((start, mid));
                        windows.push((mid, end));
                        break;
                    }
                }
                let got = v["workflow_runs"].as_array().cloned().unwrap_or_default();
                let n = got.len();
                runs.extend(
                    got.into_iter()
                        .filter(|r| r["conclusion"].as_str() != Some("skipped")),
                );
                if n < 100 {
                    break;
                }
            }
            if total > 1000 && end - start <= 600 {
                eprintln!("warning: over 1,000 runs from {range}; the rest are not counted");
            }
        }
        Ok(runs)
    }

    fn github_jobs(&self, run: &Value) -> Result<Vec<JobRun>> {
        let id = run["id"].as_u64().unwrap_or(0);
        let mut out = Vec::new();
        for page in 1..=10 {
            let v = self.get(&format!(
                "/repos/{}/actions/runs/{id}/jobs?filter=all&per_page=100&page={page}",
                self.repo.path
            ))?;
            let jobs = v["jobs"].as_array().cloned().unwrap_or_default();
            out.extend(jobs.iter().filter_map(|j| github_job(run, j)));
            if jobs.len() < 100 {
                break;
            }
        }
        Ok(out)
    }

    /// Every GitLab job that may have started on or after day `first`, from
    /// the project's own job list, newest first: child pipelines and retried
    /// jobs are in it, and 100 come per call, where [`Self::jobs`] makes two
    /// calls per pipeline (1,124 pipelines in December 2026, nearly all
    /// skipped). It has no pipeline names, so `workflow` is the source. A job
    /// can wait for its runner past midnight, so it reads a day further back.
    pub fn gitlab_jobs_since(&self, first: i64) -> Result<Vec<JobRun>> {
        let project = encode(&self.repo.path);
        let oldest = (first - 1) * 86_400;
        let mut out = Vec::new();
        for page in 1..=MAX_JOB_PAGES {
            let v = self.get(&format!(
                "/projects/{project}/jobs?per_page=100&page={page}"
            ))?;
            let batch = v.as_array().context("GitLab's job list isn't a list")?;
            out.extend(batch.iter().filter_map(|j| gitlab_job(&j["pipeline"], j)));
            let past = batch
                .last()
                .and_then(|j| str_of(j, "created_at"))
                .and_then(epoch)
                .is_some_and(|e| e < oldest);
            if past || batch.len() < 100 {
                return Ok(out);
            }
        }
        bail!("over {MAX_JOB_PAGES} pages of GitLab jobs this month; the count would be too low")
    }

    /// Pipelines updated in the window, then kept by creation day.
    fn gitlab_pipelines(&self, from: i64, to: i64) -> Result<Vec<Value>> {
        let project = encode(&self.repo.path);
        let after = format!("{}T00:00:00Z", civil(from));
        let mut out = Vec::new();
        for page in 1..=100 {
            let v = self.get(&format!(
                "/projects/{project}/pipelines?updated_after={after}&per_page=100&page={page}"
            ))?;
            let batch = v.as_array().cloned().unwrap_or_default();
            let n = batch.len();
            out.extend(batch.into_iter().filter(|p| {
                str_of(p, "created_at")
                    .and_then(epoch)
                    .is_some_and(|e| (from * 86_400..to * 86_400).contains(&e))
            }));
            if n < 100 {
                break;
            }
        }
        Ok(out)
    }

    fn gitlab_jobs(&self, pipeline: &Value) -> Result<Vec<JobRun>> {
        let project = encode(&self.repo.path);
        let mut todo = vec![pipeline["id"].as_u64().unwrap_or(0)];
        let mut out = Vec::new();
        while let Some(id) = todo.pop() {
            let jobs = self.get(&format!(
                "/projects/{project}/pipelines/{id}/jobs?include_retried=true&per_page=100"
            ))?;
            for j in jobs.as_array().into_iter().flatten() {
                out.extend(gitlab_job(pipeline, j));
            }
            let bridges = self.get(&format!(
                "/projects/{project}/pipelines/{id}/bridges?per_page=100"
            ))?;
            for b in bridges.as_array().into_iter().flatten() {
                if let Some(child) = b["downstream_pipeline"]["id"].as_u64() {
                    todo.push(child);
                }
            }
        }
        Ok(out)
    }
}

fn str_of<'v>(v: &'v Value, key: &str) -> Option<&'v str> {
    v.get(key).and_then(Value::as_str)
}

fn text(v: &Value, key: &str) -> String {
    str_of(v, key).unwrap_or_default().to_string()
}

/// One GitHub job, or `None` when it never ran (skipped jobs have no
/// runner and bill nothing).
pub fn github_job(run: &Value, j: &Value) -> Option<JobRun> {
    let started = str_of(j, "started_at")?;
    let seconds = (epoch(str_of(j, "completed_at")?)? - epoch(started)?).max(0);
    let labels: Vec<&str> = j["labels"]
        .as_array()
        .map_or_else(Vec::new, |l| l.iter().filter_map(Value::as_str).collect());
    let hosted =
        j["runner_group_name"].as_str() != Some("Default") && !labels.contains(&"self-hosted");
    let label = labels.first().copied().unwrap_or("");
    let factor = if !hosted || str_of(j, "conclusion") == Some("skipped") {
        0.0
    } else if label.contains("macos") {
        10.0
    } else if label.contains("windows") {
        2.0
    } else {
        1.0
    };
    let queued = str_of(j, "created_at")
        .and_then(epoch)
        .map_or(0, |c| (epoch(started).unwrap_or(c) - c).max(0));
    Some(JobRun {
        forge: "github".into(),
        workflow: text(run, "name"),
        job: text(j, "name"),
        run_id: run["id"].as_u64().unwrap_or(0),
        attempt: j["run_attempt"].as_u64().unwrap_or(1),
        event: text(run, "event"),
        branch: text(run, "head_branch"),
        conclusion: text(j, "conclusion"),
        started: started.to_string(),
        seconds: u64::try_from(seconds).unwrap_or(0),
        queued_seconds: u64::try_from(queued).unwrap_or(0),
        runner: label.to_string(),
        // GitHub bills each job rounded up to the whole minute. A hosted job
        // can run at most 6 hours; a longer span is a job that waited on an
        // environment approval, which isn't billed.
        billed_minutes: factor
            * (float(u64::try_from(seconds).unwrap_or(0)) / 60.0)
                .ceil()
                .min(360.0),
    })
}

/// One GitLab job, or `None` when it never started.
pub fn gitlab_job(pipeline: &Value, j: &Value) -> Option<JobRun> {
    let started = str_of(j, "started_at")?;
    let seconds = j["duration"].as_f64().unwrap_or(0.0).max(0.0);
    let shared = j["runner"]["is_shared"].as_bool().unwrap_or(true);
    let runner = j["runner"]["description"]
        .as_str()
        .unwrap_or("")
        .to_string();
    // GitLab.com cost factors: small Linux 1, medium 2, large 3; own
    // runners cost nothing.
    let factor = if !shared {
        0.0
    } else if runner.contains("large") {
        3.0
    } else if runner.contains("medium") {
        2.0
    } else {
        1.0
    };
    let source = text(pipeline, "source");
    let name = str_of(pipeline, "name").map_or_else(|| source.clone(), str::to_string);
    Some(JobRun {
        forge: "gitlab".into(),
        workflow: name,
        job: text(j, "name"),
        run_id: j["pipeline"]["id"].as_u64().unwrap_or(0),
        attempt: 1,
        event: source,
        branch: text(pipeline, "ref"),
        conclusion: text(j, "status"),
        started: started.to_string(),
        seconds: whole(seconds),
        queued_seconds: whole(j["queued_duration"].as_f64().unwrap_or(0.0)),
        runner,
        billed_minutes: factor * seconds / 60.0,
    })
}

/// `2026-12-06T21:24:49Z` for seconds since 1970.
fn stamp(epoch: i64) -> String {
    let secs = epoch.rem_euclid(86_400);
    format!(
        "{}T{:02}:{:02}:{:02}Z",
        civil(epoch.div_euclid(86_400)),
        secs / 3600,
        secs % 3600 / 60,
        secs % 60
    )
}
