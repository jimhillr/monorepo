//! Who comes in through which door (forge decision 0021 point 4). The LFS
//! API is served twice, under two bases, each with its own proof:
//!
//! - `/jim`: behind the Cloudflare Access application (infra's `forge_lfs`
//!   `AccessApp`), and the Worker checks the Access JWT again. Read and
//!   write: Jim adds and fetches big files from his own machine.
//! - `/ci`: a CI job's OIDC token from either forge (`crate::oidc`). Read
//!   only: download batches and object downloads, never an upload or a
//!   verify.
//!
//! Anything else under either base is refused before it reaches the store,
//! and a request with no proof is refused with 401. The gate never comes
//! through a door: it calls the `has_object` RPC method over its service
//! binding (`crate::rpc`).

use forge_lfs::Route;
use serde::Deserialize;

/// A base the LFS API is served under.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Door {
    /// `/jim`, behind Cloudflare Access.
    Jim,
    /// `/ci`, with a CI OIDC token.
    Ci,
}

impl Door {
    /// The base path, as clients put it in `lfs.url`.
    #[must_use]
    pub const fn base(self) -> &'static str {
        match self {
            Self::Jim => "/jim",
            Self::Ci => "/ci",
        }
    }
}

/// The door a path comes through and the path below its base, or `None`
/// for any other path.
#[must_use]
pub fn split(path: &str) -> Option<(Door, &str)> {
    [Door::Jim, Door::Ci].into_iter().find_map(|door| {
        let rest = path.strip_prefix(door.base())?;
        (rest.is_empty() || rest.starts_with('/')).then_some((door, rest))
    })
}

/// What a door lets a caller do with one route.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict {
    /// Go on to the store.
    Allow,
    /// Only if the batch body asks to download ([`is_download_batch`]).
    AllowIfDownload,
    /// 403: this door doesn't write.
    ReadOnly,
}

/// Whether `door` lets its caller take `route`. Routes that answer without
/// the store (404, 405, locks) are allowed; the store answers them.
#[must_use]
pub fn verdict(door: Door, route: &Route) -> Verdict {
    match (door, route) {
        (Door::Jim, _)
        | (
            Door::Ci,
            Route::Download(_) | Route::Locks | Route::MethodNotAllowed | Route::NotFound,
        ) => Verdict::Allow,
        (Door::Ci, Route::Batch) => Verdict::AllowIfDownload,
        (Door::Ci, Route::Upload(_) | Route::Verify) => Verdict::ReadOnly,
    }
}

/// The message a read-only door answers a write with.
pub const READ_ONLY: &str = "CI tokens read the LFS store; they never write it (forge decision 0021 point 4). Push LFS objects through the relay or as Jim.";

#[derive(Deserialize)]
struct Operation {
    operation: String,
}

/// Whether a batch body asks to download. Anything unreadable is not.
#[must_use]
pub fn is_download_batch(body: &[u8]) -> bool {
    serde_json::from_slice::<Operation>(body).is_ok_and(|b| b.operation == "download")
}

#[cfg(test)]
mod tests {
    use super::*;
    use forge_lfs::{Oid, route};

    #[test]
    fn each_base_is_its_own_door() {
        assert_eq!(
            split("/jim/objects/batch"),
            Some((Door::Jim, "/objects/batch"))
        );
        assert_eq!(
            split("/ci/objects/batch"),
            Some((Door::Ci, "/objects/batch"))
        );
        assert_eq!(split("/ci"), Some((Door::Ci, "")));
        assert_eq!(split("/jimmy/objects/batch"), None);
        assert_eq!(split("/cia"), None);
        assert_eq!(split("/objects/batch"), None);
        assert_eq!(split("/"), None);
    }

    #[test]
    fn ci_reads_and_never_writes() {
        let oid = Oid::of(b"x");
        let up = route("PUT", &format!("/objects/{oid}"));
        let down = route("GET", &format!("/objects/{oid}"));
        assert_eq!(up, Route::Upload(oid.clone()));
        assert_eq!(verdict(Door::Ci, &up), Verdict::ReadOnly);
        assert_eq!(
            verdict(Door::Ci, &route("POST", "/objects/verify")),
            Verdict::ReadOnly
        );
        assert_eq!(verdict(Door::Ci, &down), Verdict::Allow);
        assert_eq!(
            verdict(Door::Ci, &route("POST", "/objects/batch")),
            Verdict::AllowIfDownload
        );
        assert_eq!(verdict(Door::Jim, &up), Verdict::Allow);
        assert_eq!(
            verdict(Door::Jim, &route("POST", "/objects/verify")),
            Verdict::Allow
        );
    }

    #[test]
    fn only_a_download_batch_is_a_download() {
        assert!(is_download_batch(
            br#"{"operation":"download","objects":[]}"#
        ));
        assert!(!is_download_batch(
            br#"{"operation":"upload","objects":[]}"#
        ));
        assert!(!is_download_batch(br#"{"objects":[]}"#));
        assert!(!is_download_batch(b"not json"));
    }
}
