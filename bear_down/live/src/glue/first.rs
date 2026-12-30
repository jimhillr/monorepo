//! `POST /v1/live/first`: the first score, in one round trip
//! (`src/first.rs`).

use pay_gate::client::Client;
use pay_gate::pass;
use worker::{Env, Request, Response, Result, console_log};

use super::{
    ADDRESS_HEADER, MAX_PASS_BODY, ask, ask_board, from_board, json_status, now, pass_keys,
    refused_by_turnstile, site_only, turnstile_seat, var,
};
use crate::deadline::ANSWER_WITHIN;
use crate::first::{self, Ask, First, Kept};
use pay_gate::answer;

/// Answers in time, like `POST /v1/pass`: a silent Turnstile never leaves
/// the page waiting.
pub async fn serve(req: Request, env: &Env) -> Result<Response> {
    let late = json_status(answer::pass_unavailable(), 503, &req, env)?;
    if let Some(answered) = ask::in_time(first(req, env)).await {
        return answered;
    }
    console_log!("no first score in {ANSWER_WITHIN} seconds");
    Ok(late)
}

async fn first(mut req: Request, env: &Env) -> Result<Response> {
    let body = req.text().await.unwrap_or_default();
    let asked = (body.len() <= MAX_PASS_BODY)
        .then(|| Ask::parse(&body))
        .flatten();
    match asked {
        Some(Ask::Passes { passes, unchecked }) => {
            if let Some(answered) = with_a_pass(&req, env, &passes).await? {
                return Ok(answered);
            }
            if unchecked {
                return without_a_pass(&req, env).await;
            }
            site_only(&req, env)
        }
        Some(Ask::Token(token)) => {
            if let Some(refusal) = refused_by_turnstile(&token, &req, env).await? {
                return Ok(refusal);
            }
            // The object makes the pass and answers the scores in one go.
            from_board(&req, env, "/first", None, "no-store").await
        }
        None => site_only(&req, env),
    }
}

/// The scores with no pass and no check, for a page's first look (cost
/// decision 0007): only to what looks like our page, and only while the
/// `Scoreboard` says the address has some left. Else `403 site_only`.
async fn without_a_pass(req: &Request, env: &Env) -> Result<Response> {
    let header = |name: &str| req.headers().get(name).ok().flatten();
    let ours = turnstile_seat(env).sent_from_the_site(header("Origin").as_deref());
    if !first::from_our_page(ours, header("Sec-Fetch-Site").as_deref()) {
        return site_only(req, env);
    }
    // Counted in Cloudflare's rate limiter, never kept by us, so a script
    // past its few answers seldom costs a Durable Object request.
    let client = Client::of(header(ADDRESS_HEADER).as_deref());
    let limiter = env.rate_limiter(first::LIMITER)?;
    if !limiter.limit(client.limiter_key().into()).await?.success {
        return site_only(req, env);
    }
    let mut inner = ask_board(req, env, "/unchecked", None).await?;
    if inner.status_code() != 200 {
        return site_only(req, env);
    }
    json_status(inner.text().await?, 200, req, env)
}

/// The scores for the first of `passes` that is good from here, or `None`,
/// with no Durable Object request but for the keys.
async fn with_a_pass(req: &Request, env: &Env, passes: &[String]) -> Result<Option<Response>> {
    if passes.is_empty() {
        return Ok(None);
    }
    let now = now();
    let keys = match pass_keys(env, now).await {
        Ok(keys) => keys,
        Err(e) => {
            console_log!("reading the pass keys failed: {e}");
            return json_status(answer::pass_unavailable(), 503, req, env).map(Some);
        }
    };
    let client = Client::of(req.headers().get(ADDRESS_HEADER)?.as_deref());
    let aud = var(env, "PASS_AUDIENCE");
    let good = passes.iter().find_map(|token| {
        let valid = pass::check(token, &keys, &aud, &client, now).ok()?;
        Some((token, valid))
    });
    let Some((token, valid)) = good else {
        return Ok(None);
    };
    let mut inner = ask_board(req, env, "/serve", Some(&valid)).await?;
    let status = inner.status_code();
    if status != 200 {
        return json_status(inner.text().await?, status, req, env).map(Some);
    }
    let kept = Kept {
        pass: token.clone(),
        expires_at: valid.exp,
    };
    let first = First::new(Some(kept), inner.json().await?);
    json_status(serde_json::to_string(&first)?, 200, req, env).map(Some)
}
