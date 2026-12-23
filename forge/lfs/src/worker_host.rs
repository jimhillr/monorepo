//! Serving the batch API from a Cloudflare Worker (wasm only, `r2`
//! feature): maps a [`worker::Request`] to [`Lfs`] over the R2 binding and
//! the [`Reply`] back to a [`worker::Response`]. Uploads and downloads
//! stream, so a 95 MB object never sits in the Worker's memory.
//!
//! The host authenticates the caller first (forge decision 0021 point 4).

use worker::{Bucket, ByteStream, Headers, Request, Response, Result};

use crate::r2::R2Store;
use crate::{LFS_JSON, Lfs, Limits, Links, Reply, ReplyBody, Route, route};

/// Answers `req`, whose path is `base` then `rest` (such as `/lfs` then
/// `/objects/batch`), from `bucket`.
///
/// # Errors
///
/// The request's URL or body can't be read, or the response can't be built.
pub async fn serve(mut req: Request, bucket: Bucket, base: &str, rest: &str) -> Result<Response> {
    let Ok(limits) = Limits::committed() else {
        return send(Reply::message(503, "the LFS store's limits don't parse"));
    };
    let lfs = Lfs::new(R2Store::new(bucket), limits);
    let origin = req.url()?.origin().ascii_serialization();
    let links = Links::new(&format!("{origin}{base}"));
    let reply = match route(req.method().as_ref(), rest) {
        Route::Batch => lfs.batch(&links, &req.bytes().await?).await,
        Route::Verify => lfs.verify(&req.bytes().await?).await,
        Route::Upload(oid) => {
            let length = req
                .headers()
                .get("Content-Length")?
                .and_then(|l| l.parse().ok());
            match req.inner().body() {
                Some(body) => lfs.upload(&oid, length, body).await,
                None => Reply::message(411, "an upload needs a body"),
            }
        }
        Route::Download(oid) => lfs.download(&oid).await,
        Route::Locks => lfs.locks(),
        Route::MethodNotAllowed => Reply::message(405, "method not allowed"),
        Route::NotFound => Reply::message(404, "not an LFS path"),
    };
    send(reply)
}

/// Writes a [`Reply`] as a response nothing caches.
///
/// # Errors
///
/// The runtime refuses the headers or the body.
pub fn send(reply: Reply<ByteStream>) -> Result<Response> {
    let headers = Headers::new();
    headers.set("cache-control", "no-store")?;
    let response = match reply.body {
        ReplyBody::Empty => Response::empty()?,
        ReplyBody::Json(bytes) => {
            headers.set("content-type", LFS_JSON)?;
            Response::from_bytes(bytes)?
        }
        ReplyBody::Object { size, body } => {
            headers.set("content-type", "application/octet-stream")?;
            headers.set("content-length", &size.to_string())?;
            Response::from_stream(body)?
        }
    };
    Ok(response.with_status(reply.status).with_headers(headers))
}
