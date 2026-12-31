//! [`handle_staff`]: the staff routes in a product's Worker (the `worker`
//! feature, wasm32 only).

mod agent;

pub use agent::handle_agent_admin;

use worker::{Env, Headers, Request, Response, Result};

use feedback_worker::support::RequestRow;
use product_db::ProductDb;

use crate::server::{
    self, FeedbackRow, InboxRow, ReplyRow, Staff, find_request, replies_of, thread,
};
use crate::wire::{Action, Query};

/// Answers a request to [`FEEDBACK_PATH`](crate::wire::FEEDBACK_PATH) or
/// [`SUPPORT_PATH`](crate::wire::SUPPORT_PATH). Mount it in the product's
/// `fetch` for both paths, after its own sign-in check: `allowed` is
/// whether the person with the verified access token is staff (the
/// product's admin, or a level it gives support). Anyone else gets a 403
/// before the body is read.
///
/// # Errors
/// Only when the Worker can't build a response.
pub async fn handle_staff(mut req: Request, env: &Env, allowed: bool) -> Result<Response> {
    let method = req.method().to_string();
    let url = req.url()?;
    let path = url.path().to_owned();
    let query = url.query().unwrap_or_default().to_owned();
    let content_type = req.headers().get("content-type").ok().flatten();
    let body = if allowed && method == "POST" {
        req.bytes().await?
    } else {
        Vec::new()
    };
    let staff = match server::route(
        allowed,
        &method,
        &path,
        &query,
        content_type.as_deref(),
        &body,
    ) {
        Ok(staff) => staff,
        Err((status, words)) => return answer(status, words),
    };
    let db = match ProductDb::open(env) {
        Ok(db) => db,
        Err(error) => return refused(&error),
    };
    match staff {
        Staff::Read(Query::Feedback { topic }) => {
            let read_at = now_ms();
            match db
                .all::<FeedbackRow>(&server::feedback_list(topic.as_deref()))
                .await
            {
                Ok(rows) => {
                    // The whole list was opened, not one topic of it.
                    if topic.is_none() {
                        mark_opened(&db, read_at).await;
                    }
                    json(&rows.iter().map(FeedbackRow::item).collect::<Vec<_>>())
                }
                Err(error) => refused(&error),
            }
        }
        Staff::Read(Query::Inbox { state }) => {
            match db.all::<InboxRow>(&server::inbox(state)).await {
                Ok(rows) => json(&rows.iter().map(InboxRow::item).collect::<Vec<_>>()),
                Err(error) => refused(&error),
            }
        }
        Staff::Read(Query::Open { id }) => opened(&db, &id).await,
        Staff::Act(action) => acted(&db, &action).await,
    }
}

/// Keeps that the feedback was opened at `read_at`, for the count of what
/// is new ([`feedback_worker::seen`]). The list is already read, so a mark
/// that can't be kept only leaves the count as it was.
async fn mark_opened(db: &ProductDb, read_at: i64) {
    if let Err(error) = db
        .write(&[feedback_worker::seen::opened(read_at).into()])
        .await
    {
        worker::console_error!("feedback_manage: the feedback's mark wasn't kept: {error}");
    }
}

async fn acted(db: &ProductDb, action: &Action) -> Result<Response> {
    let request = match db.first::<RequestRow>(&find_request(action.id())).await {
        Ok(request) => request,
        Err(error) => return refused(&error),
    };
    let Some(reply_id) = feedback_worker::new_row_id() else {
        return answer(500, "that couldn't be done");
    };
    let writes = match server::act(action, request.as_ref(), &reply_id, now_ms()) {
        Ok(writes) => writes,
        Err((status, words)) => return answer(status, words),
    };
    if !writes.is_empty()
        && let Err(error) = db.write(&writes).await
    {
        return refused(&error);
    }
    opened(db, action.id()).await
}

async fn opened(db: &ProductDb, id: &str) -> Result<Response> {
    let request = match db.first::<RequestRow>(&find_request(id)).await {
        Ok(Some(request)) => request,
        Ok(None) => return answer(404, "no such request"),
        Err(error) => return refused(&error),
    };
    match db.all::<ReplyRow>(&replies_of(id)).await {
        Ok(replies) => json(&thread(&request, &replies)),
        Err(error) => refused(&error),
    }
}

/// A short plain-text answer that no cache keeps.
fn answer(status: u16, text: &str) -> Result<Response> {
    let headers = Headers::new();
    headers.set("Content-Type", "text/plain; charset=utf-8")?;
    headers.set("Cache-Control", "no-store")?;
    Ok(Response::ok(text)?
        .with_status(status)
        .with_headers(headers))
}

/// A JSON answer that no cache keeps.
fn json(value: &impl serde::Serialize) -> Result<Response> {
    let headers = Headers::new();
    headers.set("Content-Type", "application/json")?;
    headers.set("Cache-Control", "no-store")?;
    Ok(Response::from_json(value)?.with_headers(headers))
}

fn refused(error: &product_db::Error) -> Result<Response> {
    worker::console_error!("feedback_manage: {error}");
    match error {
        product_db::Error::OverBudget { .. } => answer(503, "no more changes today, try tomorrow"),
        _ => answer(500, "that couldn't be done"),
    }
}

fn now_ms() -> i64 {
    // Milliseconds since 1970 stay far below i64::MAX.
    #[allow(clippy::cast_possible_wrap)]
    let now = worker::Date::now().as_millis() as i64;
    now
}
