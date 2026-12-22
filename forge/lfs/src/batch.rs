//! The Git LFS batch API's JSON
//! (<https://github.com/git-lfs/git-lfs/blob/main/docs/api/batch.md>),
//! `basic` transfer only.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// What the client wants to do.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Operation {
    /// Push objects to the store.
    Upload,
    /// Fetch objects from the store.
    Download,
}

/// `POST <lfs.url>/objects/batch`.
#[derive(Debug, Deserialize)]
pub struct BatchRequest {
    /// Upload or download.
    pub operation: Operation,
    /// Transfer adapters the client knows; empty means `basic`.
    #[serde(default)]
    pub transfers: Vec<String>,
    /// The objects asked about.
    pub objects: Vec<ObjectSpec>,
    /// Only `sha256` is defined; absent means `sha256`.
    #[serde(default)]
    pub hash_algo: Option<String>,
}

/// One object in a batch request.
#[derive(Clone, Debug, Deserialize)]
pub struct ObjectSpec {
    /// The object ID as sent (checked before use).
    pub oid: String,
    /// The size the pointer names.
    pub size: u64,
}

/// The batch answer.
#[derive(Debug, Serialize)]
pub struct BatchResponse {
    /// Always `basic`.
    pub transfer: &'static str,
    /// One answer per distinct object asked about.
    pub objects: Vec<ObjectAnswer>,
    /// Always `sha256`.
    pub hash_algo: &'static str,
}

/// One object's answer: actions to take, none (already stored), or an error.
#[derive(Debug, Serialize)]
pub struct ObjectAnswer {
    /// The object ID.
    pub oid: String,
    /// Its size.
    pub size: u64,
    /// Whether the actions need no further credentials.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub authenticated: Option<bool>,
    /// What to do next; absent when an upload is already stored.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub actions: Option<Actions>,
    /// Why this object can't be transferred.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<ObjectError>,
}

/// The actions for one object.
#[derive(Debug, Default, Serialize)]
pub struct Actions {
    /// `PUT` the bytes here.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub upload: Option<Action>,
    /// Then `POST {oid, size}` here.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub verify: Option<Action>,
    /// `GET` the bytes here.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub download: Option<Action>,
}

/// One action: where to send the request and which headers to add.
#[derive(Clone, Debug, Serialize)]
pub struct Action {
    /// The URL.
    pub href: String,
    /// Headers the client adds to the request.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub header: BTreeMap<String, String>,
    /// Seconds the action stays valid.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expires_in: Option<u64>,
}

/// A per-object error. Codes from the spec: 404 missing, 409 hash
/// algorithm, 410 removed, 422 invalid.
#[derive(Debug, Serialize)]
pub struct ObjectError {
    /// HTTP-style code.
    pub code: u16,
    /// A message git-lfs shows the person pushing.
    pub message: String,
}

/// The `{oid, size}` body git-lfs posts to a verify action.
#[derive(Debug, Deserialize)]
pub struct VerifyRequest {
    /// The object ID.
    pub oid: String,
    /// The size the pointer names.
    pub size: u64,
}

/// Where the host serves the store, for building action URLs.
#[derive(Clone, Debug)]
pub struct Links {
    /// The LFS base URL clients were given (`lfs.url`), without a trailing
    /// slash; actions go to `<base>/objects/<oid>` and `<base>/objects/verify`.
    pub base: String,
    /// Headers clients repeat on every action (for example the credential
    /// the host checked on the batch call), or empty.
    pub header: BTreeMap<String, String>,
    /// Seconds an action stays valid, when the header expires.
    pub expires_in: Option<u64>,
}

impl Links {
    /// Links under `base` with no extra headers.
    pub fn new(base: &str) -> Self {
        Self {
            base: base.trim_end_matches('/').to_owned(),
            header: BTreeMap::new(),
            expires_in: None,
        }
    }

    fn action(&self, path: &str) -> Action {
        Action {
            href: format!("{}/objects/{path}", self.base),
            header: self.header.clone(),
            expires_in: self.expires_in,
        }
    }

    pub(crate) fn object(&self, oid: &str) -> Action {
        self.action(oid)
    }

    pub(crate) fn verify(&self) -> Action {
        self.action("verify")
    }
}
