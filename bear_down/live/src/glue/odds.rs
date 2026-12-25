//! The odds API's Workers side (Bear Down decision 0019 point 4): serves
//! `GET /v1/odds/<team>.json` (current key) and
//! `GET /v1/odds/<team>/<inputs>.json` (past key) from Bear Down's own D1
//! database (`ProductDb`) for a valid site pass only, with `ETag`,
//! `If-None-Match` (304) and `Cache-Control`. Those two never serve a
//! `provisional` row (decision 0019 point 5); `GET /v1/site/odds/<team>.json`,
//! for our own page only, serves the newest provisional computation while
//! nflverse catches up (fast-guide-refresh step 4).

use std::collections::BTreeMap;

use bear_down_core::Team;
use product_db::ProductDb;
use worker::{Env, Request, Response, Result, console_log};

use crate::odds::{self, CurrentRow, GuideRow, Pointer};

use super::{checked_pass, cors, from_board, headers, json_status};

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

/// nflverse's finals of the week, from the current guide in D1, to hold our
/// own against (`src/reply_check.rs`). Empty when they can't be read, so the
/// next look tries again.
pub(super) async fn played(env: &Env) -> BTreeMap<String, (u16, u16)> {
    let read = async {
        let db = ProductDb::open(env).ok()?;
        let current: CurrentRow = db.first(&odds::current_key()).await.ok()??;
        let guide = odds::guide_query(&current.inputs, Team::BEARS);
        let row = db.first::<GuideRow>(&guide).await.ok()??;
        odds::non_provisional(row)
    };
    read.await
        .map_or_else(BTreeMap::new, |row| crate::reply_check::played(&row.guide))
}

/// Checks the site pass in the Worker, then counts the call against the
/// pass's rate with the `Scoreboard` Durable Object's `/check` route, which
/// spends no scoreboard budget. Returns `Some(response)` when refused (403,
/// 429, or 503 when the pass keys can't be read).
async fn check_pass(req: &Request, env: &Env) -> Result<Option<Response>> {
    let pass = match checked_pass(req, env).await? {
        Ok(pass) => pass,
        Err(refusal) => return Ok(Some(refusal)),
    };
    let check = from_board(req, env, "/check", Some(&pass), "no-store").await?;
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
    respond(req, env, &row, cache)
}

/// Answers `row`'s guide with `ETag`, `If-None-Match` (304) and `cache`.
fn respond(req: &Request, env: &Env, row: &GuideRow, cache: &str) -> Result<Response> {
    let h = headers("application/json", cache)?;
    h.set("ETag", &odds::etag(&row.inputs))?;
    cors(&h, req, env)?;
    let if_none_match = req.headers().get("If-None-Match")?;
    if odds::etag_matches(if_none_match.as_deref(), &row.inputs) {
        return Ok(Response::empty()?.with_status(304).with_headers(h));
    }
    Ok(Response::ok(row.guide.clone())?.with_headers(h))
}

/// `GET /v1/site/odds/<team>.json`: the guide our own page shows, the
/// newest provisional computation while it is newer than the current one,
/// else the current one ([`odds::site_pick`], fast-guide-refresh step 4).
/// Site-only, like every odds route today, and it stays so: a provisional
/// final comes from BALLDONTLIE (decision 0019 point 5).
pub async fn serve_site(req: &Request, env: &Env, team: Team) -> Result<Response> {
    if let Some(refusal) = check_pass(req, env).await? {
        return Ok(refusal);
    }
    let Ok(db) = ProductDb::open(env) else {
        return unavailable(req, env);
    };
    let current = db.first::<Pointer>(&odds::pointer(&odds::CURRENT)).await;
    let provisional = db
        .first::<Pointer>(&odds::pointer(&odds::PROVISIONAL))
        .await;
    let current = match current {
        Ok(row) => row,
        Err(e) => {
            console_log!("odds current pointer read failed: {e}");
            return unavailable(req, env);
        }
    };
    // Before the provisional table's migration has run, or when it can't
    // be read, the site gets the current odds.
    let provisional = provisional.unwrap_or_else(|e| {
        console_log!("odds provisional pointer read failed: {e}");
        None
    });
    let Some((inputs, is_provisional)) = odds::site_pick(current, provisional) else {
        return not_found(req, env);
    };
    let query = odds::site_guide_query(&inputs, team, is_provisional);
    let row = match db.first::<GuideRow>(&query).await {
        Ok(row) => row,
        Err(e) => {
            console_log!("odds site guide read failed: {e}");
            return unavailable(req, env);
        }
    };
    let Some(row) = row else {
        return not_found(req, env);
    };
    respond(req, env, &row, odds::CURRENT_CACHE)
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
