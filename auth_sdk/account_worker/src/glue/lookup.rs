//! `POST /v1/<product>/email` and `POST /v1/<product>/account`. The ID or
//! the address is in the body, never in the path, which Cloudflare logs.

use auth_sdk_account::wire::{
    ACCOUNT_LOOKUP, AccountFound, AccountWith, EMAIL_LOOKUP, EmailFound, EmailOf, INTERNAL_HOST,
};
use worker::{Method, Request, Response, Result, console_log};

use super::{Parts, json, refuse, unavailable};
use crate::service::{Looked, LookupError};

/// Answers a lookup; `None` for any other path.
pub async fn route(req: &mut Request, parts: &Parts, path: &str) -> Option<Result<Response>> {
    let (product, what) = path.strip_prefix("/v1/")?.split_once('/')?;
    if !matches!(what, EMAIL_LOOKUP | ACCOUNT_LOOKUP) {
        return None;
    }
    // This Worker has no public address. If it ever got one by mistake,
    // these two still wouldn't answer there.
    let private = req
        .url()
        .is_ok_and(|url| url.host_str() == Some(INTERNAL_HOST));
    if !private || req.method() != Method::Post || parts.bound.find(product).is_none() {
        return Some(refuse("not found", 404));
    }
    Some(if what == EMAIL_LOOKUP {
        email(req, parts, product).await
    } else {
        account(req, parts, product).await
    })
}

async fn email(req: &mut Request, parts: &Parts, product: &str) -> Result<Response> {
    let Ok(of) = req.json::<EmailOf>().await else {
        return refuse("say whose email, and why", 400);
    };
    let looked = parts.service().email_of(product, &of.sub, of.why).await;
    answer(product, of.why.name(), looked, |email| {
        json(&EmailFound { email }, 200)
    })
}

async fn account(req: &mut Request, parts: &Parts, product: &str) -> Result<Response> {
    let Ok(with) = req.json::<AccountWith>().await else {
        return refuse("say which email", 400);
    };
    let looked = parts.service().account_with(product, &with.email).await;
    answer(product, "find", looked, |sub| {
        json(&AccountFound { sub }, 200)
    })
}

/// Logs how many, never who.
fn answer(
    product: &str,
    reason: &str,
    looked: std::result::Result<Looked, LookupError>,
    found: impl FnOnce(Option<String>) -> Result<Response>,
) -> Result<Response> {
    match looked {
        Ok(looked) => {
            console_log!("account lookup: {product} {reason}: {} today", looked.today);
            found(looked.found)
        }
        Err(e @ (LookupError::Full | LookupError::Busy)) => {
            console_log!("account lookup: {product} {reason}: {e:?}");
            refuse("Too many lookups just now; try again later.", 429)
        }
        Err(LookupError::Vendor(e)) => unavailable(&e),
        Err(LookupError::Database(e)) => unavailable(&e.to_string()),
    }
}
