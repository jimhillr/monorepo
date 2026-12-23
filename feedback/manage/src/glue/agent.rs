//! [`handle_agent_admin`]: the **Agent access** page's route in a
//! product's Worker.

use feedback_worker::agent::{self, Decision, GrantRow, RequestRow};
use product_db::ProductDb;
use worker::{Env, Request, Response, Result};

use super::{answer, json, now_ms, refused};
use crate::server::agent::{self as server, Admin, LiveRow};
use crate::wire::agent::{AccessAction, AccessPage, Done};

/// Answers a request to [`AGENT_PATH`](crate::wire::agent::AGENT_PATH).
/// Mount it in the product's `fetch` for that path, after its own sign-in
/// check: `admin` is whether the person with the verified access token is
/// the product's admin (`auth_sdk` decision 0006), not just someone who
/// answers support. Anyone else gets a 403 before the body is read.
///
/// # Errors
/// Only when the Worker can't build a response.
pub async fn handle_agent_admin(mut req: Request, env: &Env, admin: bool) -> Result<Response> {
    let method = req.method().to_string();
    let url = req.url()?;
    let content_type = req.headers().get("content-type").ok().flatten();
    let body = if admin && method == "POST" {
        req.bytes().await?
    } else {
        Vec::new()
    };
    let asked = match server::route(
        admin,
        &method,
        url.path(),
        url.query().unwrap_or_default(),
        content_type.as_deref(),
        &body,
    ) {
        Ok(asked) => asked,
        Err((status, words)) => return answer(status, words),
    };
    let db = match ProductDb::open(env) {
        Ok(db) => db,
        Err(error) => return refused(&error),
    };
    match asked {
        Admin::Read(code) => match page(&db, code.as_deref()).await {
            Ok(page) => json(&page),
            Err(error) => refused(&error),
        },
        Admin::Act(action) => match act(&db, &action).await {
            Ok(Ok(())) => json(&Done {
                code: action.code().to_owned(),
            }),
            Ok(Err((status, words))) => answer(status, words),
            Err(error) => refused(&error),
        },
    }
}

async fn page(
    db: &ProductDb,
    code: Option<&str>,
) -> std::result::Result<AccessPage, product_db::Error> {
    let now = now_ms();
    let request = match code {
        Some(code) => db.first::<RequestRow>(&agent::find_request(code)).await?,
        None => None,
    };
    let grants = db.all::<LiveRow>(&agent::live_grants(now)).await?;
    Ok(AccessPage {
        request: request.map(|request| server::shown(&request, now)),
        grants: grants.iter().map(LiveRow::item).collect(),
    })
}

/// Does `action`: the inner error is the status and words when it can't
/// be done.
async fn act(
    db: &ProductDb,
    action: &AccessAction,
) -> std::result::Result<std::result::Result<(), (u16, &'static str)>, product_db::Error> {
    let decision = match action {
        AccessAction::Approve { .. } => Decision::Approved,
        AccessAction::Deny { .. } => Decision::Denied,
        AccessAction::Revoke { code } => {
            if db
                .first::<GrantRow>(&agent::find_grant(code))
                .await?
                .is_none()
            {
                return Ok(Err((404, "no such grant")));
            }
            db.write(&[agent::revoke(code, now_ms()).into()]).await?;
            return Ok(Ok(()));
        }
    };
    let find = agent::find_request(action.code());
    let now = now_ms();
    let request = db.first::<RequestRow>(&find).await?;
    if let Err(refusal) = server::decidable(request.as_ref(), now) {
        return Ok(Err(refusal));
    }
    db.write(&[agent::decide(action.code(), decision, now).into()])
        .await?;
    // Another tab may have decided first: only the decision that stands
    // counts, and only an approved request gets a grant.
    match db.first::<RequestRow>(&find).await? {
        Some(request) if request.is(decision) => {
            if decision == Decision::Approved {
                db.write(&[agent::grant(&request, now).into()]).await?;
            }
            Ok(Ok(()))
        }
        _ => Ok(Err(server::DECIDED)),
    }
}
