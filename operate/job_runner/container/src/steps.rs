//! Runs one checked ask: the checkout, then the step, within the step's
//! timeout, in a folder under `/tmp` that is deleted afterwards.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::time::Duration;

use operate_job_runner::run::{self, ContainerAnswer, ContainerAsk, NOT_RUN, TIMED_OUT};
use operate_job_runner::step::Step;

use crate::{checkout, eval_results, evals, gitleaks, infra_drift, licenses, zizmor};

/// Where runs' folders go: the one writable place on a read-only root
/// (IMG-005).
pub const WORK: &str = "/tmp/runs";

/// Checks `ask` again, runs it under `work`, and answers. Never panics on
/// a bad ask or a failed step: those are answers too.
#[must_use]
pub fn answer(ask: &ContainerAsk, work: &Path) -> ContainerAnswer {
    let step = match ask.check() {
        Ok(step) => step,
        Err(e) => return not_run(&format!("job-runner: refused: {e}\n")),
    };
    let dir = work.join(&ask.id);
    let (tx, rx) = mpsc::channel();
    let owned = (ask.clone(), dir.clone());
    std::thread::spawn(move || {
        let (ask, dir) = owned;
        let _ = tx.send(run_step(step, &ask, &dir));
    });
    let answer = match rx.recv_timeout(Duration::from_secs(step.timeout_secs())) {
        Ok(answer) => answer,
        // The step's thread is abandoned; the Worker destroys the
        // Container after every run, which ends it.
        Err(_) => ContainerAnswer {
            exit_code: TIMED_OUT,
            timed_out: true,
            commit: String::new(),
            log: format!(
                "job-runner: {} ran past its {} s timeout\n",
                step.name(),
                step.timeout_secs()
            ),
            found: Vec::new(),
            output: None,
        },
    };
    remove(&dir);
    ContainerAnswer {
        log: run::clean_log(&answer.log, &ask.secrets()),
        ..answer
    }
}

fn not_run(log: &str) -> ContainerAnswer {
    ContainerAnswer {
        exit_code: NOT_RUN,
        timed_out: false,
        commit: String::new(),
        log: log.to_string(),
        found: Vec::new(),
        output: None,
    }
}

fn run_step(step: Step, ask: &ContainerAsk, dir: &Path) -> ContainerAnswer {
    let mut log = format!(
        "job-runner: run {} step {} on {}\n",
        ask.id,
        step.name(),
        ask.sha
    );
    let (repo, id) = match checkout::fetch(
        &ask.source,
        &ask.sha,
        step.depth(),
        ask.token.as_deref(),
        &repo_dir(dir),
    ) {
        Ok(fetched) => fetched,
        Err(e) => {
            let _ = writeln!(log, "job-runner: checkout failed: {e}");
            return not_run(&log);
        }
    };
    let _ = writeln!(log, "job-runner: checked out {id}");
    let mut output = None;
    let mut found = Vec::new();
    let (exit_code, out) = match step {
        Step::GitLog => match checkout::log_one(&repo, id) {
            Ok(text) => (0, text),
            Err(e) => (1, format!("job-runner: git-log failed: {e}\n")),
        },
        Step::Zizmor => zizmor::run(&repo, id, &dir.join("files"), Path::new(zizmor::PROGRAM))
            .unwrap_or_else(|e| (NOT_RUN, format!("job-runner: zizmor didn't run: {e}\n"))),
        Step::EvalResults | Step::EvalsObserve => match make(step, ask, (&repo, id), dir) {
            Ok((made, said)) => {
                output = Some(made);
                (0, said)
            }
            Err(e) => (1, format!("job-runner: {} failed: {e}\n", step.name())),
        },
        Step::Licenses => match licenses::run(&repo, id) {
            Ok(said) => {
                found = said.found;
                (said.exit_code, said.log)
            }
            Err(e) => (1, format!("job-runner: licenses failed: {e}\n")),
        },
        Step::SecretsHistory => {
            let said = std::env::current_exe()
                .map_err(|e| format!("finding this program: {e}"))
                .and_then(|git| {
                    let programs = (Path::new(gitleaks::PROGRAM), git.as_path());
                    gitleaks::run(&repo, id, &dir.join("files"), programs)
                });
            match said {
                Ok(said) => {
                    found = said.found;
                    (said.exit_code, said.log)
                }
                Err(e) => (1, format!("job-runner: secrets-history failed: {e}\n")),
            }
        }
        Step::InfraDrift => {
            match infra_drift::run(
                &repo,
                id,
                ask,
                &dir.join("tofu"),
                Path::new(infra_drift::PROGRAM),
            ) {
                Ok(said) => {
                    found = said.found;
                    (said.exit_code, said.log)
                }
                Err(e) => (1, format!("job-runner: infra-drift failed: {e}\n")),
            }
        }
    };
    log.push_str(&out);
    let _ = writeln!(log, "job-runner: exit {exit_code}");
    ContainerAnswer {
        exit_code,
        timed_out: false,
        commit: id.to_string(),
        log,
        found,
        output,
    }
}

/// The file one of the two eval steps makes, and what it said. The verdicts
/// need the requirements on `main` as well as the results' own branch.
fn make(
    step: Step,
    ask: &ContainerAsk,
    (repo, id): (&gix::Repository, gix::ObjectId),
    dir: &Path,
) -> Result<(String, String), String> {
    let program = Path::new(evals::PROGRAM);
    let earlier = ask.earlier.as_deref();
    let files = dir.join("files");
    if step == Step::EvalsObserve {
        return evals::observe(repo, id, earlier, &files, program);
    }
    let (main, main_id) = checkout::fetch(
        &ask.source,
        run::MAIN,
        step.depth(),
        ask.token.as_deref(),
        &dir.join("main"),
    )
    .map_err(|e| format!("checking out {}: {e}", run::MAIN))?;
    let earlier = earlier.unwrap_or_default();
    eval_results::run((repo, id), (&main, main_id), earlier, &files, program)
}

fn repo_dir(dir: &Path) -> PathBuf {
    dir.join("repo")
}

#[expect(
    clippy::disallowed_methods,
    reason = "deletes the run's own folder under /tmp/runs after the run"
)]
fn remove(dir: &Path) {
    let _ = std::fs::remove_dir_all(dir);
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::*;

    fn ask(step: &str, sha: &str, source: &str) -> ContainerAsk {
        ContainerAsk {
            id: run::run_id(0, Step::GitLog, sha),
            step: step.to_string(),
            sha: sha.to_string(),
            inputs: BTreeMap::new(),
            source: source.to_string(),
            token: Some("tok_secret".to_string()),
            tofu: None,
            earlier: None,
        }
    }

    fn work() -> PathBuf {
        std::env::temp_dir().join(format!("job-runner-test-{}", std::process::id()))
    }

    #[test]
    fn a_step_off_the_list_runs_nothing() {
        let a = answer(&ask("sh", run::MAIN, "https://127.0.0.1:9/x.git"), &work());
        assert_eq!(a.exit_code, NOT_RUN);
        assert!(a.log.contains("refused"), "{}", a.log);
    }

    #[test]
    fn a_credential_in_the_source_is_refused() {
        let a = answer(
            &ask(
                "git-log",
                run::MAIN,
                "https://u:tok_secret@127.0.0.1:9/x.git",
            ),
            &work(),
        );
        assert_eq!(a.exit_code, NOT_RUN);
        assert!(!a.log.contains("tok_secret"), "{}", a.log);
    }

    #[test]
    fn git_log_answers_the_commit_and_its_log() {
        let (origin, head) = checkout::tests::origin("step");
        let dir = work().join("git-log");
        remove(&dir);
        let mut ask = ask("git-log", &head, origin.to_str().unwrap());
        ask.token = None;
        let a = run_step(Step::GitLog, &ask, &dir);
        remove(&dir);
        remove(&origin);
        assert_eq!((a.exit_code, a.timed_out), (0, false), "{}", a.log);
        assert_eq!(a.commit, head);
        assert!(a.log.contains(&format!("checked out {head}")), "{}", a.log);
        assert!(a.log.contains("    second\n"), "{}", a.log);
        assert!(a.log.ends_with("job-runner: exit 0\n"), "{}", a.log);
    }

    #[test]
    fn a_failed_checkout_is_an_answer_without_the_token() {
        let a = answer(
            &ask("git-log", run::MAIN, "https://127.0.0.1:9/x.git"),
            &work(),
        );
        assert_eq!(a.exit_code, NOT_RUN);
        assert!(a.log.contains("checkout failed"), "{}", a.log);
        assert!(!a.log.contains("tok_secret"));
        assert!(
            !work()
                .join(run::run_id(0, Step::GitLog, run::MAIN))
                .exists()
        );
    }
}
