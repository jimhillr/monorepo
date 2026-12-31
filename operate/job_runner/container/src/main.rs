//! `job-runner`: the job runner Container's one program
//! (operate/docs/plans/2026-12-off-github-actions.md, "Linux steps for the job engine").
//!
//! `job-runner serve [--listen <addr:port>]` listens on one port (8080 by
//! default) and answers `POST /run` for the Worker's `Runner` Durable
//! Object, the only thing that can reach it: it checks the ask, fetches the
//! commit read-only, runs the step from the allow-list and answers its exit
//! code and log. It also serves `/livez`, `/readyz`, `/startupz`,
//! `/healthz`, `/infoz` and `/version.json`, like every deployed thing.
//!
//! `job-runner run <source> <sha> [step]` runs one step once and prints its
//! answer, for trying the image by hand (`docker run`); it takes no token.
//!
//! Started under the name `git`, it is the stand-in that prints history to
//! gitleaks ([`gitleaks::as_git`]).

mod checkout;
mod eval_results;
mod evals;
mod gitleaks;
mod history;
mod http;
mod infra_drift;
mod licenses;
mod steps;
mod zizmor;

use std::collections::BTreeMap;
use std::path::Path;
use std::process::ExitCode;

use operate_job_runner::run::{self, ContainerAsk};
use operate_job_runner::step::Step;

/// Where the Container listens unless told otherwise: every interface,
/// because its Durable Object reaches it from outside the instance.
const LISTEN: &str = "0.0.0.0:8080";

const USAGE: &str = "usage: job-runner serve [--listen <addr:port>] | job-runner run <https source> <sha or main> [step] | job-runner --version";

fn main() -> ExitCode {
    let mut args = std::env::args();
    let name = args.next().unwrap_or_default();
    let args: Vec<String> = args.collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    if Path::new(&name)
        .file_name()
        .is_some_and(|n| n == gitleaks::GIT)
    {
        return gitleaks::as_git(&args);
    }
    // The process default: aws-lc-rs, post-quantum key exchange first
    // (security rule 6, IMG-004). Fails only if one is already installed.
    let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
    match args.as_slice() {
        ["--version"] => {
            println!(
                "job-runner {} ({})",
                env!("CARGO_PKG_VERSION"),
                option_env!("DEPLOY_COMMIT").unwrap_or("local build")
            );
            ExitCode::SUCCESS
        }
        ["serve"] => serve(LISTEN),
        ["serve", "--listen", listen] => serve(listen),
        ["run", source, sha] => once(source, sha, Step::GitLog.name()),
        ["run", source, sha, step] => once(source, sha, step),
        _ => {
            eprintln!("{USAGE}");
            ExitCode::from(2)
        }
    }
}

#[expect(
    clippy::disallowed_types,
    reason = "binds the Container's one listening port"
)]
fn serve(listen: &str) -> ExitCode {
    match std::net::TcpListener::bind(listen) {
        Ok(listener) => {
            eprintln!("job-runner: listening on {listen}");
            http::serve(&listener, Path::new(steps::WORK));
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("job-runner: couldn't listen on {listen}: {error}");
            ExitCode::FAILURE
        }
    }
}

fn once(source: &str, sha: &str, step: &str) -> ExitCode {
    let ask = ContainerAsk {
        id: run::run_id(0, Step::named(step).unwrap_or(Step::GitLog), sha),
        step: step.to_string(),
        sha: sha.to_string(),
        inputs: BTreeMap::new(),
        source: source.to_string(),
        token: None,
        tofu: None,
        earlier: None,
    };
    let answer = steps::answer(&ask, Path::new(steps::WORK));
    print!("{}", answer.log);
    u8::try_from(answer.exit_code).map_or(ExitCode::FAILURE, ExitCode::from)
}
