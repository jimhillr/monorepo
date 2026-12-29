//! The **Run now** button beside a check's report or light (pane decision
//! 0006): it starts the job on our own runner (`POST /api/jobs/<job>/run`),
//! waits until it is done, then reloads what shows it. A check still on
//! GitHub gets [`RunOnGithub`], a link to the page where a person starts it.

use dioxus::prelude::*;
use gloo_timers::future::TimeoutFuture;
use pane_model::job_runs::{Progress, Runs, progress, run_url};

/// How often to ask whether a check that takes minutes is done.
const ASK_EVERY_MS: u32 = 5_000;

/// How many questions in a row may go unanswered (a phone that lost its
/// signal) before the button gives up.
const MISSES: u32 = 12;

/// Asks pane's Worker to start `job`, or with `follow` whether it is still
/// running.
async fn ask(job: &str, follow: bool) -> Result<Progress, String> {
    let url = run_url(job);
    let request = if follow {
        gloo_net::http::Request::get(&url).build()
    } else {
        gloo_net::http::Request::post(&url)
            .header("Content-Type", "application/json")
            .body("{}")
    };
    let response = request
        .map_err(|e| e.to_string())?
        .send()
        .await
        .map_err(|e| e.to_string())?;
    let body = response.text().await.unwrap_or_default();
    Ok(progress(response.status(), &body))
}

/// Starts the job and waits until it is done.
async fn run(job: &str) -> Result<(), String> {
    let mut now = ask(job, false).await?;
    let mut misses = 0;
    loop {
        match now {
            Progress::Done => return Ok(()),
            Progress::Failed(why) => return Err(why),
            Progress::Running => {}
        }
        TimeoutFuture::new(ASK_EVERY_MS).await;
        now = match ask(job, true).await {
            Ok(answer) => {
                misses = 0;
                answer
            }
            Err(_) if misses < MISSES => {
                misses += 1;
                Progress::Running
            }
            Err(why) => return Err(why),
        };
    }
}

/// Starts `jobs` one after the other, the rest too when one fails, and says
/// whether any of them ran and what went wrong.
async fn run_all(jobs: &[(&'static str, Runs)]) -> (bool, Option<String>) {
    let mut ran = false;
    let mut failed = Vec::new();
    for (job, _) in jobs {
        match run(job).await {
            Ok(()) => ran = true,
            Err(why) if failed.contains(&why) => {}
            Err(why) => failed.push(why),
        }
    }
    (ran, (!failed.is_empty()).then(|| failed.join("; ")))
}

/// Starts every one of `jobs`. `what` names the check for a screen reader,
/// since every button on the page says the same.
#[component]
pub fn RunNow(jobs: Vec<(&'static str, Runs)>, what: String, on_done: EventHandler<()>) -> Element {
    // The slowest of them says how long it takes.
    let runs = if jobs.iter().any(|(_, runs)| *runs == Runs::Runner) {
        Runs::Runner
    } else {
        Runs::Engine
    };
    let mut busy = use_signal(|| false);
    let mut error = use_signal(|| None::<String>);
    let start = move |_| {
        let jobs = jobs.clone();
        async move {
            if busy() {
                return;
            }
            busy.set(true);
            error.set(None);
            let (ran, failed) = run_all(&jobs).await;
            if ran {
                on_done.call(());
            }
            error.set(failed);
            busy.set(false);
        }
    };
    rsx! {
        div { class: "run-now", "data-testid": "run-now",
            button {
                r#type: "button",
                "aria-label": "Run {what} now",
                "aria-disabled": busy(),
                onclick: start,
                "Run now"
            }
            span { class: "muted", role: "status",
                if busy() {
                    "Running. {runs.takes()}"
                }
            }
        }
        if let Some(e) = error() {
            p { class: "error", role: "alert", "Couldn't run it: {e}" }
        }
    }
}

/// Where a person starts a check that still runs on GitHub, as themselves,
/// and what that does. Pane has no permission to start it.
#[component]
pub fn RunOnGithub(page: String, what: String, by_hand: String) -> Element {
    rsx! {
        div { class: "run-now", "data-testid": "run-on-github",
            a { href: "{page}", target: "_blank", rel: "noopener", "aria-label": "Run {what} on GitHub",
                "Run on GitHub"
            }
            span { class: "muted", "Press Run workflow there. {by_hand}" }
        }
    }
}
