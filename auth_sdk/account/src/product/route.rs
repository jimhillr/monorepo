//! The routes a product Worker mounts, and its service binding to the
//! account service.

use serde::Serialize;
use worker::{Fetcher, Headers, Method, Request, RequestInit, Response, Result};

use super::{Handler, apply};
use crate::wire::{CHANGED_PATH, Current, INTERNAL_HOST, PATH, Refused, Who};

/// The account service, as one product reaches it.
pub struct Account {
    /// The `[[services]]` binding to the account Worker.
    pub service: Fetcher,
    /// The product's name in the account Worker's `PRODUCTS`.
    pub product: String,
}

impl Account {
    /// Passes the browser's request on as it is. The account service checks
    /// the token itself, so this Worker vouches for nobody.
    async fn forward(&self, req: &mut Request) -> Result<Response> {
        let headers = Headers::new();
        if let Some(token) = req.headers().get("Authorization")? {
            headers.set("Authorization", &token)?;
        }
        let body = match req.method() {
            Method::Post => Some(req.text().await?),
            _ => None,
        };
        let path = format!("/v1/{}/deletion", self.product);
        self.send(&path, req.method(), headers, body).await
    }

    /// How this product must treat `sub` now.
    async fn current(&self, who: &Who) -> Result<Current> {
        let body = serde_json::to_string(who)?;
        let mut response = self
            .send("/v1/standing", Method::Post, Headers::new(), Some(body))
            .await?;
        if response.status_code() != 200 {
            return Err(format!("the account service answered {}", response.status_code()).into());
        }
        response.json().await
    }

    pub(super) async fn send(
        &self,
        path: &str,
        method: Method,
        headers: Headers,
        body: Option<String>,
    ) -> Result<Response> {
        let mut init = RequestInit::new();
        init.with_method(method)
            .with_headers(headers)
            .with_body(body.map(Into::into));
        self.service
            .fetch(format!("https://{INTERNAL_HOST}{path}"), Some(init))
            .await
    }
}

/// Answers [`PATH`] and [`CHANGED_PATH`]; `None` for any other path, which
/// is the product's own.
///
/// Mount it before the check that refuses closed accounts, or nobody could
/// keep theirs.
pub async fn route(
    req: &mut Request,
    account: &Account,
    handler: &impl Handler,
) -> Option<Result<Response>> {
    match (req.path().as_str(), req.method()) {
        (PATH, Method::Get | Method::Post) => Some(account.forward(req).await),
        (CHANGED_PATH, Method::Post) => Some(changed(req, account, handler).await),
        (PATH | CHANGED_PATH, _) => Some(refuse("use GET or POST", 405)),
        _ => None,
    }
}

/// Somebody's standing changed. The call says only whose: what to do is
/// asked back over this Worker's own binding, so a forged call does nothing.
async fn changed(req: &mut Request, account: &Account, handler: &impl Handler) -> Result<Response> {
    if req.url()?.host_str() != Some(INTERNAL_HOST) {
        return refuse("not found", 404);
    }
    let Ok(who) = req.json::<Who>().await else {
        return refuse("say whose account changed", 400);
    };
    let current = account.current(&who).await?;
    match apply(handler, &who.sub, current).await {
        Ok(applied) => json(&applied, 200),
        Err(e) => {
            worker::console_error!("account deletion: {e}");
            refuse("couldn't apply it yet", 503)
        }
    }
}

fn refuse(error: &str, status: u16) -> Result<Response> {
    let body = Refused {
        error: error.to_owned(),
        sign_in_again: false,
    };
    json(&body, status)
}

fn json(body: &impl Serialize, status: u16) -> Result<Response> {
    let response = Response::from_json(body)?.with_status(status);
    response.headers().set("Cache-Control", "no-store")?;
    Ok(response)
}
