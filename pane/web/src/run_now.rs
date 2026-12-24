//! The **Run now** button beside a check's report (pane decision 0006): it
//! starts the job on our own job engine (`POST /api/jobs/<job>/run`), waits
//! for it to write its report, then reloads the section.

use dioxus::prelude::*;
use pane_model::job_runs::{failure, run_url};

/// Starts the job and waits until it is done.
async fn run(job: &str) -> Result<(), String> {
    let response = gloo_net::http::Request::post(&run_url(job))
        .header("Content-Type", "application/json")
        .body("{}")
        .map_err(|e| e.to_string())?
        .send()
        .await
        .map_err(|e| e.to_string())?;
    let body = response.text().await.unwrap_or_default();
    failure(response.status(), &body).map_or(Ok(()), Err)
}

/// `what` names the check for a screen reader, since every button on the
/// page says the same.
#[component]
pub fn RunNow(job: &'static str, what: &'static str, on_done: EventHandler<()>) -> Element {
    let mut busy = use_signal(|| false);
    let mut error = use_signal(|| None::<String>);
    let start = move |_| async move {
        if busy() {
            return;
        }
        busy.set(true);
        error.set(None);
        match run(job).await {
            Ok(()) => on_done.call(()),
            Err(e) => error.set(Some(e)),
        }
        busy.set(false);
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
                    "Running. This can take up to a minute."
                }
            }
        }
        if let Some(e) = error() {
            p { class: "error", role: "alert", "Couldn't run it: {e}" }
        }
    }
}
