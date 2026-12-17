//! The odds API's Workers side (Bear Down decision 0019 point 4): serves
//! `GET /v1/odds/<team>.json` (current key) and
//! `GET /v1/odds/<team>/<inputs>.json` (past key) from Bear Down's own D1
//! database (`ProductDb`) for a valid site pass only, with `ETag`,
//! `If-None-Match` (304) and `Cache-Control`. Never serves a `provisional`
//! row (decision 0019 point 5).

use bear_down_core::Team;
use product_db::ProductDb;
use worker::{Env, Request, Response, Result, console_log};

use crate::odds::{self, CurrentRow, GuideRow};

use super::{cors, from_board, headers, json_status, site_only};

/// Reads the current computation's inputs key from D1, or `None` when none
/// is set or D1 can't be read. Used by `/infoz` so the game-day workflow's
/// `bear_down stale --current` can verify D1 without a Cloudflare token.
pub async fn current_inputs(env: &Env) -> Option<String> {
    let db = ProductDb::open(env).ok()?;
    match db.first::<CurrentRow>(&odds::current_key()).await {
        Ok(Some(row)) => Some(row.inputs),
        Ok(None) => None,
        Err(e) => {
            console_log!("odds current_key read failed: {e}");
            None
        }
    }
}

/// Checks the site pass via the `Scoreboard` Durable Object's `/check`
/// route (constant-time MAC + per-pass rate limit, no scoreboard budget
/// spent). Returns `Some(response)` when refused (403 or 429).
async fn check_pass(req: &Request, env: &Env) -> Result<Option<Response>> {
    let header = req.headers().get("Authorization")?;
    let Some(token) = pay_gate::bearer(header.as_deref()) else {
        return Ok(Some(site_only(req, env)?));
    };
    let check = from_board(req, env, "/check", Some(token), "no-store").await?;
    if check.status_code() == 200 {
        Ok(None)
    } else {
        Ok(Some(check))
    }
}

fn not_found(req: &Request, env: &Env) -> Result<Response> {
    json_status(
        serde_json::json!({ "error": "not_found" }).to_string(),
        404,
        req,
        env,
    )
}

fn unavailable(req: &Request, env: &Env) -> Result<Response> {
    json_status(
        serde_json::json!({ "error": "odds_unavailable" }).to_string(),
        503,
        req,
        env,
    )
}

/// Serves one team's guide for `inputs` with `ETag`, `If-None-Match` (304)
/// and `cache` (`Cache-Control`).
async fn serve_guide(
    req: &Request,
    env: &Env,
    db: &ProductDb,
    inputs: &str,
    team: Team,
    cache: &str,
) -> Result<Response> {
    let row = match db.first::<GuideRow>(&odds::guide_query(inputs, team)).await {
        Ok(row) => row.and_then(odds::non_provisional),
        Err(e) => {
            console_log!("odds guide read failed: {e}");
            return unavailable(req, env);
        }
    };
    let Some(row) = row else {
        return not_found(req, env);
    };
    let h = headers("application/json", cache)?;
    h.set("ETag", &odds::etag(&row.inputs))?;
    cors(&h, req, env)?;
    let if_none_match = req.headers().get("If-None-Match")?;
    if odds::etag_matches(if_none_match.as_deref(), &row.inputs) {
        return Ok(Response::empty()?.with_status(304).with_headers(h));
    }
    Ok(Response::ok(row.guide)?.with_headers(h))
}

/// `GET /v1/odds/<team>.json`: the current computation's guide for `team`.
pub async fn serve_current(req: &Request, env: &Env, team: Team) -> Result<Response> {
    if let Some(refusal) = check_pass(req, env).await? {
        return Ok(refusal);
    }
    let Ok(db) = ProductDb::open(env) else {
        return unavailable(req, env);
    };
    let current = match db.first::<CurrentRow>(&odds::current_key()).await {
        Ok(row) => row,
        Err(e) => {
            console_log!("odds current_key read failed: {e}");
            return unavailable(req, env);
        }
    };
    let Some(current) = current else {
        return not_found(req, env);
    };
    serve_guide(req, env, &db, &current.inputs, team, odds::CURRENT_CACHE).await
}

/// `GET /v1/odds/<team>/<inputs>.json`: a past computation's guide for `team`.
pub async fn serve_at(req: &Request, env: &Env, team: Team, inputs: &str) -> Result<Response> {
    if let Some(refusal) = check_pass(req, env).await? {
        return Ok(refusal);
    }
    let Ok(db) = ProductDb::open(env) else {
        return unavailable(req, env);
    };
    serve_guide(req, env, &db, inputs, team, odds::IMMUTABLE_CACHE).await
}
