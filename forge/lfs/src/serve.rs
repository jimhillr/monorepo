//! The store's HTTP surface, independent of any HTTP stack: the host maps a
//! request with [`route`], reads the body the way that route needs (JSON
//! bytes for the batch and verify calls, a stream for uploads), calls the
//! matching [`Lfs`] method and writes the [`Reply`] back.
//!
//! Authentication is the host's job (forge decision 0021 point 4); this
//! module assumes the caller may do what it asks.

use std::collections::BTreeSet;

use serde::Serialize;

use crate::batch::{
    Actions, BatchRequest, BatchResponse, Links, ObjectAnswer, ObjectError, Operation,
    VerifyRequest,
};
use crate::store::{PutError, Store, StoreError};
use crate::{Limits, Oid};

/// The Git LFS JSON media type.
pub const LFS_JSON: &str = "application/vnd.git-lfs+json";

/// Which call a request is, from its method and its path below the LFS base.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Route {
    /// `POST /objects/batch`.
    Batch,
    /// `POST /objects/verify`.
    Verify,
    /// `PUT /objects/<oid>`.
    Upload(Oid),
    /// `GET /objects/<oid>`.
    Download(Oid),
    /// Anything under `/locks`: answered 404 so clients skip locking.
    Locks,
    /// A known path with the wrong method.
    MethodNotAllowed,
    /// Anything else.
    NotFound,
}

/// Maps a request to a [`Route`]. `path` is below the LFS base, such as
/// `/objects/batch`; a query string is ignored.
pub fn route(method: &str, path: &str) -> Route {
    let path = path.split('?').next().unwrap_or_default();
    let path = path.trim_end_matches('/');
    if path == "/locks" || path.starts_with("/locks/") {
        return Route::Locks;
    }
    let Some(rest) = path.strip_prefix("/objects/") else {
        return Route::NotFound;
    };
    match (method, rest) {
        ("POST", "batch") => Route::Batch,
        ("POST", "verify") => Route::Verify,
        (_, "batch" | "verify") => Route::MethodNotAllowed,
        (method, oid) => match (Oid::parse(oid), method) {
            (None, _) => Route::NotFound,
            (Some(oid), "PUT") => Route::Upload(oid),
            (Some(oid), "GET") => Route::Download(oid),
            (Some(_), _) => Route::MethodNotAllowed,
        },
    }
}

/// An answer for the host to send.
#[derive(Debug)]
pub struct Reply<D> {
    /// HTTP status.
    pub status: u16,
    /// What to send.
    pub body: ReplyBody<D>,
}

/// The body of a [`Reply`].
#[derive(Debug)]
pub enum ReplyBody<D> {
    /// Nothing.
    Empty,
    /// JSON, sent as [`LFS_JSON`].
    Json(Vec<u8>),
    /// An object's bytes, sent as `application/octet-stream` with this
    /// `Content-Length`.
    Object {
        /// Bytes in the body.
        size: u64,
        /// The body.
        body: D,
    },
}

impl<D> Reply<D> {
    /// The status with an empty body.
    pub fn empty(status: u16) -> Self {
        Self {
            status,
            body: ReplyBody::Empty,
        }
    }

    /// An error in the spec's shape, `{"message": ...}`.
    pub fn message(status: u16, message: impl Into<String>) -> Self {
        #[derive(Serialize)]
        struct Message {
            message: String,
        }
        json(
            status,
            &Message {
                message: message.into(),
            },
        )
    }

    /// The body as text, when it is JSON (for tests and logs).
    pub fn json_text(&self) -> Option<&str> {
        match &self.body {
            ReplyBody::Json(bytes) => std::str::from_utf8(bytes).ok(),
            _ => None,
        }
    }
}

fn json<D, T: Serialize>(status: u16, value: &T) -> Reply<D> {
    match serde_json::to_vec(value) {
        Ok(bytes) => Reply {
            status,
            body: ReplyBody::Json(bytes),
        },
        Err(_) => Reply::empty(500),
    }
}

fn unavailable<D>(err: &StoreError) -> Reply<D> {
    Reply::message(503, format!("the LFS store is unavailable: {err}"))
}

fn mb(bytes: u64) -> String {
    let tenths = bytes.saturating_add(50_000) / 100_000;
    format!("{}.{} MB", tenths / 10, tenths % 10)
}

/// The LFS server: a [`Store`] with its [`Limits`].
#[derive(Debug)]
pub struct Lfs<S> {
    /// Where objects live.
    pub store: S,
    /// How big things may get.
    pub limits: Limits,
}

impl<S: Store> Lfs<S> {
    /// A server over `store`.
    pub fn new(store: S, limits: Limits) -> Self {
        Self { store, limits }
    }

    fn too_big(&self, size: u64) -> Option<String> {
        (size > self.limits.max_object_bytes).then(|| {
            format!(
                "this file is {}; the LFS store takes at most {} per file (forge decision 0021 point 3). Split it into smaller files.",
                mb(size),
                mb(self.limits.max_object_bytes)
            )
        })
    }

    fn full(&self, used: u64, adding: u64) -> Option<String> {
        (used.saturating_add(adding) > self.limits.quota_bytes).then(|| {
            format!(
                "the LFS store is full: it holds {} of its {} cap and this push adds {}. Raising the cap is a one-line PR to forge/lfs/lfs.toml that names its monthly cost (forge decision 0021 point 5).",
                mb(used),
                mb(self.limits.quota_bytes),
                mb(adding)
            )
        })
    }

    /// `POST /objects/batch`: says, per object, what to do.
    pub async fn batch(&self, links: &Links, body: &[u8]) -> Reply<S::Download> {
        let request: BatchRequest = match serde_json::from_slice(body) {
            Ok(request) => request,
            Err(e) => return Reply::message(422, format!("not a Git LFS batch request: {e}")),
        };
        if request.hash_algo.as_deref().is_some_and(|a| a != "sha256") {
            return Reply::message(
                409,
                "this LFS store supports only the sha256 hash algorithm",
            );
        }
        if !request.transfers.is_empty() && !request.transfers.iter().any(|t| t == "basic") {
            return Reply::message(422, "this LFS store supports only the basic transfer");
        }
        if request.objects.len() > self.limits.max_batch_objects {
            return Reply::message(
                413,
                format!(
                    "a batch may name at most {} objects",
                    self.limits.max_batch_objects
                ),
            );
        }

        let mut seen = BTreeSet::new();
        let mut answers = Vec::new();
        let mut adding = 0u64;
        for spec in &request.objects {
            if !seen.insert((spec.oid.clone(), spec.size)) {
                continue;
            }
            let answer = |actions: Option<Actions>, error: Option<ObjectError>| ObjectAnswer {
                oid: spec.oid.clone(),
                size: spec.size,
                authenticated: actions.as_ref().map(|_| true),
                actions,
                error,
            };
            let refuse =
                |code: u16, message: String| answer(None, Some(ObjectError { code, message }));
            let Some(oid) = Oid::parse(&spec.oid) else {
                answers.push(refuse(422, "not a SHA-256 object ID".to_owned()));
                continue;
            };
            let stored = match self.store.stat(&oid).await {
                Ok(stored) => stored,
                Err(e) => return unavailable(&e),
            };
            let wrong_size = |stored: u64| {
                format!(
                    "the stored object is {stored} bytes but the pointer says {}",
                    spec.size
                )
            };
            answers.push(match (request.operation, stored) {
                (Operation::Download, Some(size)) if size == spec.size => answer(
                    Some(Actions {
                        download: Some(links.object(oid.as_str())),
                        ..Actions::default()
                    }),
                    None,
                ),
                (_, Some(size)) if size != spec.size => refuse(422, wrong_size(size)),
                (Operation::Download, _) => {
                    refuse(404, "the LFS store does not have this object".to_owned())
                }
                (Operation::Upload, Some(_)) => answer(None, None),
                (Operation::Upload, None) => match self.too_big(spec.size) {
                    Some(message) => refuse(422, message),
                    None => {
                        adding = adding.saturating_add(spec.size);
                        answer(
                            Some(Actions {
                                upload: Some(links.object(oid.as_str())),
                                verify: Some(links.verify()),
                                ..Actions::default()
                            }),
                            None,
                        )
                    }
                },
            });
        }

        if adding > 0 {
            let used = match self.store.used_bytes().await {
                Ok(used) => used,
                Err(e) => return unavailable(&e),
            };
            if let Some(message) = self.full(used, adding) {
                return Reply::message(507, message);
            }
        }

        json(
            200,
            &BatchResponse {
                transfer: "basic",
                objects: answers,
                hash_algo: "sha256",
            },
        )
    }

    /// `PUT /objects/<oid>`: keeps the body if its hash and length are
    /// right. `content_length` is the request's `Content-Length`.
    pub async fn upload(
        &self,
        oid: &Oid,
        content_length: Option<u64>,
        body: S::Body,
    ) -> Reply<S::Download> {
        let Some(size) = content_length else {
            return Reply::message(411, "an upload needs a Content-Length");
        };
        if let Some(message) = self.too_big(size) {
            return Reply::message(413, message);
        }
        match self.store.stat(oid).await {
            Ok(Some(stored)) if stored == size => return Reply::empty(200),
            Ok(Some(stored)) => {
                return Reply::message(
                    422,
                    format!("the stored object is {stored} bytes but this upload is {size}"),
                );
            }
            Ok(None) => {}
            Err(e) => return unavailable(&e),
        }
        let used = match self.store.used_bytes().await {
            Ok(used) => used,
            Err(e) => return unavailable(&e),
        };
        if let Some(message) = self.full(used, size) {
            return Reply::message(507, message);
        }
        match self.store.put(oid, size, body).await {
            Ok(()) => Reply::empty(200),
            Err(PutError::HashMismatch) => Reply::message(
                422,
                format!("the uploaded bytes do not hash to {oid}; nothing was kept"),
            ),
            Err(PutError::SizeMismatch) => Reply::message(
                422,
                format!("the upload was not the {size} bytes it announced; nothing was kept"),
            ),
            Err(PutError::Store(e)) => unavailable(&e),
        }
    }

    /// `GET /objects/<oid>`: the object's bytes.
    pub async fn download(&self, oid: &Oid) -> Reply<S::Download> {
        match self.store.get(oid).await {
            Ok(Some((size, body))) => Reply {
                status: 200,
                body: ReplyBody::Object { size, body },
            },
            Ok(None) => Reply::message(404, "the LFS store does not have this object"),
            Err(e) => unavailable(&e),
        }
    }

    /// `POST /objects/verify`: 200 when the object is stored with the size
    /// the pointer names.
    pub async fn verify(&self, body: &[u8]) -> Reply<S::Download> {
        let request: VerifyRequest = match serde_json::from_slice(body) {
            Ok(request) => request,
            Err(e) => return Reply::message(422, format!("not a verify request: {e}")),
        };
        let Some(oid) = Oid::parse(&request.oid) else {
            return Reply::message(422, "not a SHA-256 object ID");
        };
        match self.store.stat(&oid).await {
            Ok(Some(size)) if size == request.size => Reply::empty(200),
            Ok(Some(size)) => Reply::message(
                422,
                format!(
                    "the stored object is {size} bytes but the pointer says {}",
                    request.size
                ),
            ),
            Ok(None) => Reply::message(404, "the LFS store does not have this object"),
            Err(e) => unavailable(&e),
        }
    }

    /// Answers anything under `/locks`: 404, so git-lfs skips locking.
    pub fn locks(&self) -> Reply<S::Download> {
        Reply::message(404, "this LFS store does not support file locking")
    }
}
