//! The workers-rs glue that keeps GitLab holding every head: it sends each
//! push GitHub took on to GitLab, and serves `/git/copy/<branch>.git` for a
//! head GitLab missed. The rules are in [`crate::gitlab_copy`].

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
#[expect(
    clippy::disallowed_types,
    reason = "this module calls GitLab; the call site has its own expect"
)]
use worker::Fetch;
use worker::js_sys::Uint8Array;
use worker::{
    AbortController, Env, Headers, Method, Request, RequestInit, Response, Result, console_log,
};

use crate::changes;
use crate::git_relay::{self, GitRoute, RefUpdate, Service};
use crate::gitlab_copy::{self as gc, COPY_WAIT_SECS};
use crate::glue::{forge_token, json_err, now_secs};
use crate::glue_relay::{send_git, spend_write, stop_forge, stopped_forges};
use crate::routing::Forge;

/// Sends a push GitHub took on to GitLab. Never fails the push: the lines
/// it returns tell the session what happened.
pub async fn copy(env: &Env, branch: &str, u: &RefUpdate, pack: &[u8]) -> Vec<String> {
    match try_copy(env, branch, u, pack).await {
        Ok(()) => vec!["GitLab has the same head".to_string()],
        Err(why) => {
            console_log!("relay: {branch} not copied to GitLab: {why}");
            if u.is_delete() {
                return vec![format!("GitLab's copy wasn't deleted ({why})")];
            }
            gc::missed(branch, &u.new, &why)
        }
    }
}

async fn try_copy(
    env: &Env,
    branch: &str,
    u: &RefUpdate,
    pack: &[u8],
) -> std::result::Result<(), String> {
    let e = |e: worker::Error| e.to_string();
    if stopped_forges(env)
        .await
        .map_err(e)?
        .contains(&Forge::GitLab)
    {
        return Err("GitLab is stopped".to_string());
    }
    let token = forge_token(env, Forge::GitLab).await?;
    // One deadline for both calls. The timer outlives a quick copy by a few
    // seconds and then aborts nothing.
    let ctl = AbortController::default();
    let signal = ctl.signal();
    wasm_bindgen_futures::spawn_local(async move {
        worker::Delay::from(std::time::Duration::from_secs(COPY_WAIT_SECS)).await;
        ctl.abort();
    });
    let refs = call(
        env,
        &token,
        "/info/refs?service=git-receive-pack",
        None,
        &signal,
    )
    .await?;
    let gitlab = gc::read_advertisement(&refs, branch)?;
    let Some(body) = gc::copy_body(u, &gitlab, pack) else {
        return Ok(());
    };
    spend_write(env, Forge::GitLab).await.map_err(e)??;
    let report = call(env, &token, "/git-receive-pack", Some(&body), &signal).await?;
    gc::read_report(&report)?;
    console_log!("relay: {branch} copied to GitLab at {}", u.new);
    Ok(())
}

/// One git smart HTTP call to GitLab.
#[expect(
    clippy::disallowed_methods,
    reason = "the relay's job: send an agent's branch to GitLab"
)]
async fn call(
    env: &Env,
    token: &str,
    path: &str,
    body: Option<&[u8]>,
    signal: &worker::AbortSignal,
) -> std::result::Result<Vec<u8>, String> {
    let run = async {
        let h = Headers::new();
        let basic = STANDARD.encode(format!("{}:{token}", Forge::GitLab.git_user()));
        h.set("Authorization", &format!("Basic {basic}"))?;
        h.set("User-Agent", "git/2 (jimhillr-secrets)")?;
        let mut init = RequestInit::new();
        if let Some(b) = body {
            h.set("Content-Type", "application/x-git-receive-pack-request")?;
            init.with_method(Method::Post)
                .with_body(Some(Uint8Array::from(b).into()));
        }
        init.with_headers(h);
        let url = format!("{}{path}", Forge::GitLab.git_url());
        let mut r = Fetch::Request(Request::new_with_init(&url, &init)?)
            .send_with_signal(signal)
            .await?;
        let status = r.status_code();
        let retry = r.headers().get("retry-after")?;
        Ok::<_, worker::Error>((status, retry, r.bytes().await?))
    };
    let (status, retry, bytes) = run.await.map_err(|e| {
        if signal.aborted() {
            format!("GitLab took over {COPY_WAIT_SECS} s")
        } else {
            format!("gitlab.com: {e}")
        }
    })?;
    if changes::is_rate_limit(status, None, "") {
        let secs = crate::policy::wait_secs(retry.as_deref(), None, now_secs());
        stop_forge(env, Forge::GitLab, "rate limit on a copied push", secs).await;
        return Err(format!("GitLab rate limited the relay for {secs} s"));
    }
    if status != 200 {
        return Err(format!("GitLab answered {status}"));
    }
    Ok(bytes)
}

/// `/git/copy/<branch>.git/...`: the session's git talks to GitLab's copy
/// of a GitHub branch, so git sends whatever GitLab lacks.
pub async fn handle(mut req: Request, env: &Env, route: GitRoute) -> Result<Response> {
    let body = match req.method() {
        Method::Post => Some(req.bytes().await?),
        _ => None,
    };
    if stopped_forges(env).await?.contains(&Forge::GitLab) {
        return json_err(503, "GitLab is stopped; copy the branch when it is back");
    }
    if let (
        Some(b),
        GitRoute::Rpc {
            service: Service::ReceivePack,
            branch: Some(branch),
        },
    ) = (&body, &route)
        && !git_relay::is_probe(b)
    {
        let head = match crate::glue_github_push::branch_head(env, branch).await? {
            Ok(h) => h,
            Err(why) => return json_err(502, &why),
        };
        if let Err(why) = gc::check_copy(branch, b, head.as_deref()) {
            console_log!("relay: refused a copy of {branch}: {why}");
            return json_err(403, &why);
        }
        if let Err(why) = spend_write(env, Forge::GitLab).await? {
            return json_err(429, &why);
        }
    }
    send_git(&req, env, &route, Forge::GitLab, body).await
}
