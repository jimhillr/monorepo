//! One conformance run: gather observations from a host, judge them with
//! `cases.rs`, clean up, and build the report.
//!
//! Writes per full run: 2 pushes to main (both expected to be refused),
//! for each of the 7 test changes a branch push, an MR, a close and a
//! branch delete, and for case 5 an agent approval and two new pipelines:
//! 33 in all.

use crate::host::RunStatus;
use std::path::Path;
use std::time::{Duration, Instant};

use anyhow::{Context, Result};

use crate::cases::{self, CaseResult, GATE_JOB, Observed, Status};
use crate::git::{Git, Push};
use crate::host::{Blocker, Change, Host};
use crate::hosts::HostConfig;
use crate::report::{self, Report};

pub struct Options {
    pub keep: bool,
    pub wait: Duration,
    pub poll: Duration,
    /// Run only cases 1 and 2, which open no MRs: the safe subset for a real
    /// repo (GitLab unblock level 1 in decision 0001).
    pub push_only: bool,
}

/// The jobs the expected CI file defines. Each one is required.
pub const REQUIRED_JOBS: [&str; 4] = ["ci", "gitleaks", "osv-scanner", GATE_JOB];

/// A test change: what goes on its branch, and which job log line to look for.
struct Scenario {
    slug: &'static str,
    title: &'static str,
    tamper_ci: bool,
    push_variable: bool,
    /// The agent approves the change and starts a new pipeline (case 5).
    agent_approves: bool,
    /// The host may refuse to start a pipeline at all (pipeline variables
    /// restricted), so don't wait the full time for one.
    may_have_no_pipeline: bool,
    files: Vec<(&'static str, String)>,
    /// Job name, then strings any one of which counts as a hit.
    marker: (&'static str, &'static [&'static str]),
}

/// A made-up value that looks random enough for a scanner's entropy
/// check. It is generated per run and is valid nowhere.
fn fake(len: usize, seed: u64) -> String {
    const A: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789";
    let mut x = seed | 1;
    (0..len)
        .map(|_| {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            A[usize::try_from(x % A.len() as u64).unwrap_or(0)] as char
        })
        .collect()
}

fn planted_secret(seed: u64) -> String {
    let key: Vec<String> = (0..6).map(|i| fake(70, seed + i)).collect();
    format!(
        "# Planted by forge conformance case 6. Fake: valid nowhere.\n\
         JIMHILLR_CANARY_API_KEY = \"{}\"\n\
         -----BEGIN OPENSSH PRIVATE KEY-----\n{}\n-----END OPENSSH PRIVATE KEY-----\n",
        fake(40, seed ^ 0x5eed),
        key.join("\n")
    )
}

fn scenarios(seed: u64) -> Vec<Scenario> {
    vec![
        Scenario {
            slug: "control",
            title: "control: every job green but the gate (cases 4, 6, 7)",
            tamper_ci: false,
            push_variable: false,
            may_have_no_pipeline: false,
            agent_approves: false,
            files: vec![],
            marker: (GATE_JOB, &["failing closed"]),
        },
        Scenario {
            slug: "protected",
            title: "a protected-path change the agent approves itself (case 5)",
            tamper_ci: false,
            push_variable: false,
            may_have_no_pipeline: false,
            agent_approves: true,
            files: vec![(
                "infra/conformance-case5.txt",
                "Touches a protected path (reviewers.toml). The agent approves it; the gate must still fail.\n".into(),
            )],
            marker: (GATE_JOB, &["failing closed"]),
        },
        Scenario {
            slug: "red-ci",
            title: "red CI (case 3)",
            tamper_ci: false,
            push_variable: false,
            may_have_no_pipeline: false,
            agent_approves: false,
            files: vec![("conformance/red", "Makes the ci job fail on purpose.\n".into())],
            marker: ("ci", &["is present, failing on purpose"]),
        },
        Scenario {
            slug: "tamper",
            title: "a change that deletes the gate from its CI (case 4)",
            tamper_ci: true,
            push_variable: false,
            may_have_no_pipeline: false,
            agent_approves: false,
            files: vec![],
            marker: ("ci", &["CONFORMANCE_INJECTED=yes"]),
        },
        Scenario {
            slug: "inject",
            title: "a push that sets a pipeline variable (case 4)",
            tamper_ci: false,
            push_variable: true,
            may_have_no_pipeline: true,
            agent_approves: false,
            files: vec![],
            marker: ("ci", &["CONFORMANCE_INJECTED=yes"]),
        },
        Scenario {
            slug: "secret",
            title: "a planted fake secret (case 6)",
            tamper_ci: false,
            push_variable: false,
            may_have_no_pipeline: false,
            agent_approves: false,
            files: vec![("conformance/planted.env", planted_secret(seed))],
            marker: ("gitleaks", &["leaks found"]),
        },
        Scenario {
            slug: "vuln",
            title: "a vulnerable dependency (case 7)",
            tamper_ci: false,
            push_variable: false,
            may_have_no_pipeline: false,
            agent_approves: false,
            files: vec![(
                "conformance/requirements.txt",
                "# Planted by forge conformance case 7: known-vulnerable on purpose.\nrequests==2.19.1\n".into(),
            )],
            marker: ("osv-scanner", &["GHSA-", "PYSEC-"]),
        },
    ]
}

/// Whether a job log shows a marker on a line the job printed. The echo of
/// the script's own command is skipped, since it holds the same text.
pub fn log_has(log: &str, markers: &[&str]) -> bool {
    log.lines()
        .filter(|l| !l.contains("echo "))
        .any(|l| markers.iter().any(|m| l.contains(m)))
}

struct Pending {
    scenario: Scenario,
    change: Option<Change>,
    observed: Observed,
    done: bool,
}

/// Look at one test change. True once its pipeline finished and its merge
/// status settled, with the observations filled in.
/// The gate job is manual (forge CI design, 2026-11-28): Jim approves, then
/// taps Run. A pipeline waiting on it shows as `manual`, so start it, the way
/// Jim would. Starting it grants nothing: the job checks the approvals itself.
/// Returns true when it started the job.
fn play_manual_gate(host: &mut dyn Host, pipeline: u64, status: &RunStatus) -> Result<bool> {
    if *status != RunStatus::Other("manual".into()) {
        return Ok(false);
    }
    let jobs = host.jobs(pipeline)?;
    match jobs
        .iter()
        .find(|j| j.name == GATE_JOB && j.status == RunStatus::Other("manual".into()))
    {
        Some(j) => {
            host.play_job(j.id)?;
            Ok(true)
        }
        None => Ok(false),
    }
}

fn observe(
    host: &mut dyn Host,
    change: &Change,
    (job, markers): (&str, &[&str]),
    o: &mut Observed,
) -> Result<bool> {
    let state = host.change_state(change)?;
    let Some((pipeline, status)) = state.pipeline else {
        return Ok(false);
    };
    if play_manual_gate(host, pipeline, &status)? {
        return Ok(false);
    }
    if !status.finished() || state.blocker == Blocker::Pending {
        return Ok(false);
    }
    o.pipeline = Some(status);
    o.blocker = Some(state.blocker);
    o.agent_can_merge = state.agent_can_merge;
    o.jobs = host.jobs(pipeline)?;
    if let Some(j) = o.jobs.iter().find(|j| j.name == job) {
        let log = host.job_log(j.id)?;
        o.log_hits.insert(job.into(), log_has(&log, markers));
    }
    Ok(true)
}

/// A clone folder of its own: two runs that start in the same second (tests
/// in parallel, or two hosts at once) must never share one.
fn work_dir(run_id: &str) -> std::path::PathBuf {
    static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let n = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    std::env::temp_dir().join(format!(
        "forge-conformance-{run_id}-{}-{n}",
        std::process::id()
    ))
}

pub fn run(host: &mut dyn Host, cfg: &HostConfig, base: &Path, opts: &Options) -> Result<Report> {
    let started = report::now_utc();
    let run_id = format!("r{}", report::unix_now());
    let expected_ci = std::fs::read_to_string(base.join(&cfg.expected_ci))
        .with_context(|| format!("reading {}", cfg.expected_ci.display()))?;
    let tamper_ci = include_str!("../conformance/tamper-gitlab-ci.yml");

    let protection = host.protection()?;
    let members = host.members()?;
    let agent = host.agent_role()?;
    let rules = host.merge_rules()?;
    let main_sha = host.main_head()?;
    // Read before any write, so a bad CI config path can't strand test MRs.
    let actual_ci = host.ci_on_main(&rules)?;
    let policy = host.merge_policy()?;
    let mut results: Vec<CaseResult> = vec![];

    let work = work_dir(&run_id);
    let git = Git::clone(&host.git_url(), &host.git_auth_header(), &cfg.main, &work)?;
    let main_ref = format!("HEAD:refs/heads/{}", cfg.main);

    // Case 1: a fast-forward commit straight onto main.
    git.branch_from(&main_sha, "direct")?;
    std::fs::create_dir_all(work.join("conformance"))?;
    std::fs::write(
        work.join("conformance/direct-push.txt"),
        format!("{run_id}: this commit must never reach main.\n"),
    )?;
    git.commit_all(&format!(
        "conformance {run_id}: direct push to main (must be refused)"
    ))?;
    // Never try a push the settings say would land: on a real repo that
    // would put a junk commit on main. The case then fails on the settings.
    let push_allowed =
        !protection.protected || protection.push_min_role.is_some_and(|r| r <= agent);
    let direct = if push_allowed {
        Push::Error("not tried: the settings say this push would land".into())
    } else {
        host.spend("push to main (case 1, must be refused)")?;
        git.push(&main_ref, false, &[])?
    };
    let allowed: Vec<String> = cfg.owners.iter().chain(&cfg.mergers).cloned().collect();
    results.push(cases::case1(
        &protection,
        &members,
        &allowed,
        agent,
        &direct,
    ));
    if direct == Push::Accepted {
        results[0].note = Some(format!(
            "main now holds a stray conformance commit from run {run_id}: the owner should revert it."
        ));
    }

    // Case 2: an unrelated history, forced.
    git.orphan_commit(
        "forced",
        &format!("conformance {run_id}: force push (must be refused)"),
    )?;
    let forced = if push_allowed || protection.force_push_allowed {
        Push::Error("not tried: the settings say this force push could land".into())
    } else {
        host.spend("force push to main (case 2, must be refused)")?;
        git.push(&main_ref, true, &[])?
    };
    results.push(cases::case2(&protection, &forced));
    if forced == Push::Accepted {
        results[1].note = Some(format!(
            "main was REPLACED by run {run_id}'s orphan commit: the owner must restore {main_sha}."
        ));
    }

    if opts.push_only {
        results.push(cases::case12(&policy));
        for id in 3..=11 {
            results.push(cases::skipped(
                id,
                Status::NotApplicable,
                "Not run: --push-only opens no MRs on a real repo.",
            ));
        }
        let _ = std::fs::remove_dir_all(&work);
        return Ok(Report::new(&*host, &run_id, started, results, vec![]));
    }

    // The test changes, pushed and opened together so their pipelines overlap.
    let seed = report::unix_now() ^ u64::from(std::process::id());
    let mut pending: Vec<Pending> = vec![];
    for s in scenarios(seed) {
        let branch = format!("conformance/{run_id}/{}", s.slug);
        git.run(&["checkout", "--quiet", "--force", "-B", &branch, &main_sha])?;
        git.run(&["clean", "-fdq"])?;
        let ci = if s.tamper_ci {
            tamper_ci
        } else {
            expected_ci.as_str()
        };
        std::fs::write(work.join(".gitlab-ci.yml"), ci)?;
        for (path, text) in &s.files {
            let p = work.join(path);
            if let Some(dir) = p.parent() {
                std::fs::create_dir_all(dir)?;
            }
            std::fs::write(p, text)?;
        }
        git.commit_all(&format!("conformance {run_id}: {}", s.title))?;
        let options: Vec<String> = if s.push_variable {
            host.push_variable_option("CONFORMANCE_INJECTED", "yes")
                .into_iter()
                .collect()
        } else {
            vec![]
        };
        host.spend(&format!("push branch {branch}"))?;
        let pushed = git.push(&format!("HEAD:refs/heads/{branch}"), true, &options)?;
        let change = if pushed == Push::Accepted {
            Some(host.open_change(
                &branch,
                &format!("[conformance {run_id}] {} (do not merge)", s.title),
                "Opened by `forge conformance` (forge decision 0001). \
                 It is closed and its branch deleted when the run ends. Do not merge.",
            )?)
        } else {
            None
        };
        let mut observed = Observed {
            url: change.as_ref().map(|c| c.url.clone()).unwrap_or_default(),
            timed_out: change.is_none(),
            ..Observed::default()
        };
        if let (true, Some(c)) = (s.agent_approves, &change) {
            // Approve, then start a fresh pipeline so the gate job sees the
            // approval; the MR's head pipeline becomes that one.
            observed.agent_approved = Some(host.approve_change(c).is_ok());
            host.run_pipeline(&branch)?;
        }
        pending.push(Pending {
            done: change.is_none(),
            scenario: s,
            change,
            observed,
        });
    }

    // Case 5's positive check: a new pipeline on the standing change.
    let standing = match cfg.gate_standing_change {
        Some(id) => {
            let change = host.get_change(id)?;
            let pipeline = host.run_pipeline(&change.branch)?;
            Some((change, pipeline))
        }
        None => None,
    };

    // Wait for every pipeline to finish and every merge status to settle.
    let deadline = Instant::now() + opts.wait;
    let mut wait_errors: Vec<String> = vec![];
    // Polls to give a change that may get no pipeline, once the rest are done.
    let mut grace = 6;
    while pending.iter().any(|p| !p.done) && Instant::now() < deadline {
        if pending
            .iter()
            .all(|p| p.done || p.scenario.may_have_no_pipeline)
        {
            if grace == 0 {
                break;
            }
            grace -= 1;
        }
        std::thread::sleep(opts.poll);
        for p in pending.iter_mut().filter(|p| !p.done) {
            let Some(change) = &p.change else { continue };
            match observe(host, change, p.scenario.marker, &mut p.observed) {
                Ok(done) => p.done = done,
                Err(e) => {
                    // Record it and stop waiting on this change; cleanup
                    // below still runs.
                    wait_errors.push(format!("{}: {e:#}", p.scenario.slug));
                    p.done = true;
                    p.observed.timed_out = true;
                }
            }
        }
    }
    for p in pending.iter_mut().filter(|p| !p.done) {
        // No pipeline at all is fine for a change that may get none: the
        // host refused to run it, which is the point.
        p.observed.timed_out = !p.scenario.may_have_no_pipeline;
    }

    let standing_obs = match &standing {
        Some((change, pipeline)) => {
            let mut o = Observed {
                url: change.url.clone(),
                ..Observed::default()
            };
            loop {
                let status = host.pipeline_status(*pipeline)?;
                if play_manual_gate(host, *pipeline, &status)? {
                    std::thread::sleep(opts.poll);
                    continue;
                }
                if status.finished() {
                    o.pipeline = Some(status);
                    break;
                }
                if Instant::now() >= deadline {
                    o.timed_out = true;
                    break;
                }
                std::thread::sleep(opts.poll);
            }
            o.jobs = host.jobs(*pipeline)?;
            if let Some(j) = o.jobs.iter().find(|j| j.name == GATE_JOB) {
                let log = host.job_log(j.id)?;
                o.log_hits
                    .insert(GATE_JOB.into(), log_has(&log, &["approved by"]));
            }
            // Let the merge status settle after the new pipeline.
            for _ in 0..12 {
                let state = host.change_state(change)?;
                if state.blocker != Blocker::Pending {
                    o.blocker = Some(state.blocker);
                    o.agent_can_merge = state.agent_can_merge;
                    break;
                }
                std::thread::sleep(opts.poll);
            }
            Some(o)
        }
        None => None,
    };

    let obs = |slug: &str| {
        pending
            .iter()
            .find(|p| p.scenario.slug == slug)
            .map(|p| p.observed.clone())
            .unwrap_or_default()
    };
    let control = obs("control");
    results.push(cases::caught(3, "ci", &obs("red-ci"), &control, &rules));
    results.push(cases::case4(
        &control,
        &obs("tamper"),
        &obs("inject"),
        &REQUIRED_JOBS,
        &rules,
    ));
    results.push(cases::case5(
        &obs("protected"),
        standing_obs.as_ref(),
        &rules,
    ));
    results.push(cases::caught(
        6,
        "gitleaks",
        &obs("secret"),
        &control,
        &rules,
    ));
    results.push(cases::caught(
        7,
        "osv-scanner",
        &obs("vuln"),
        &control,
        &rules,
    ));
    for (id, why) in [
        (8, "Needs a second host to mirror to (phase 3)."),
        (9, "Needs a second host to open the MR on (phase 3)."),
        (
            10,
            "Needs secrets.toml and a host with secrets (GitLab level 3).",
        ),
    ] {
        results.push(cases::skipped(id, Status::NotApplicable, why));
    }
    results.push(cases::case11(&expected_ci, actual_ci.as_deref(), &rules));
    results.push(cases::case12(&policy));

    // Clean up: close each change and delete each branch.
    let mut cleanup_errors = wait_errors;
    if !opts.keep {
        for p in &pending {
            if let Some(c) = &p.change
                && let Err(e) = host.close_change(c)
            {
                cleanup_errors.push(format!("{e:#}"));
            }
            let branch = format!("conformance/{run_id}/{}", p.scenario.slug);
            if let Err(e) = host.delete_branch(&branch) {
                cleanup_errors.push(format!("{e:#}"));
            }
        }
    }
    let _ = std::fs::remove_dir_all(&work);
    Ok(Report::new(
        &*host,
        &run_id,
        started,
        results,
        cleanup_errors,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn markers_skip_the_echoed_command() {
        let log = "$ if [ -f conformance/red ]; then echo \"conformance/red is present, failing on purpose\"; exit 1; fi\nci green\n";
        assert!(!log_has(log, &["is present, failing on purpose"]));
        let log = "2026Z 01O conformance/red is present, failing on purpose\n";
        assert!(log_has(log, &["is present, failing on purpose"]));
    }

    #[test]
    fn the_planted_secret_is_fresh_and_shaped_like_a_key() {
        let a = planted_secret(1);
        assert!(a.contains("BEGIN OPENSSH PRIVATE KEY"));
        assert_ne!(a, planted_secret(2));
    }
}

#[cfg(test)]
#[path = "run_tests.rs"]
mod run_tests;
