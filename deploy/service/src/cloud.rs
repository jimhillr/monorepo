//! What a deploy does outside. Phase 0 has one implementation: the
//! stand-in the end-to-end test serves at `STAND_IN_CLOUD`. Cloudflare's API
//! takes its place in `deploy/docs/issues/deploy-phase-2-service-live.md`.

use std::pin::pin;
use std::time::Duration;

use futures_util::future::{Either, select};
use serde::Deserialize;
use worker::{Delay, Env, Fetch, Method, Request, RequestInit, Response};

use crate::name::VersionId;
use crate::run::{Action, Report};

/// How long one call may take. Far shorter than a lease, so a call that
/// started under a lease ends under it.
const PATIENCE: Duration = Duration::from_secs(30);

#[derive(Deserialize)]
struct Version {
    version: Option<VersionId>,
}

pub async fn act(env: &Env, target: &str, action: &Action) -> Report {
    match select(pin!(call(env, target, action)), Delay::from(PATIENCE)).await {
        Either::Left((Ok(report), _)) => report,
        Either::Left((Err(e), _)) => Report::Failed(e.to_string()),
        Either::Right(_) => Report::Failed("no answer in time".into()),
    }
}

async fn call(env: &Env, target: &str, action: &Action) -> worker::Result<Report> {
    let base = env.var("STAND_IN_CLOUD")?.to_string();
    Ok(match action {
        Action::ReadLive => {
            let found: Version = send(Method::Get, &format!("{base}/live/{target}"))
                .await?
                .json()
                .await?;
            Report::Live(found.version)
        }
        Action::Upload { seq, commit } => {
            let url = format!("{base}/upload/{target}?seq={seq}&commit={commit}");
            let made: Version = send(Method::Post, &url).await?.json().await?;
            made.version.map_or_else(
                || Report::Failed("the upload gave no version".into()),
                Report::Uploaded,
            )
        }
        Action::Switch(version) => {
            let url = format!("{base}/switch/{target}?version={version}");
            send(Method::Post, &url).await?;
            Report::Switched
        }
        Action::Smoke(version) => {
            let url = format!("{base}/smoke/{target}?version={version}");
            send(Method::Get, &url).await?;
            Report::Healthy
        }
    })
}

#[expect(
    clippy::disallowed_methods,
    reason = "the service's one way out: only to the stand-in this machine serves"
)]
async fn send(method: Method, url: &str) -> worker::Result<Response> {
    let mut init = RequestInit::new();
    init.with_method(method);
    let answer = Fetch::Request(Request::new_with_init(url, &init)?)
        .send()
        .await?;
    match answer.status_code() {
        200..300 => Ok(answer),
        status => Err(format!("answered {status}").into()),
    }
}
