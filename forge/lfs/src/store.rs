//! The storage trait every backend implements (forge decision 0021 points 2
//! and 9): R2 through a Worker binding, any S3 store (Backblaze B2, Garage)
//! through SigV4, and memory for tests.

use std::future::Future;

use crate::Oid;

/// The store could not answer: an outage or a refused credential, never a
/// fault in what the client sent.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StoreError(pub String);

impl std::fmt::Display for StoreError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

/// Why an upload was not kept.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PutError {
    /// The bytes' SHA-256 is not the object ID they were sent as.
    HashMismatch,
    /// The body was not the length it was announced as.
    SizeMismatch,
    /// The store failed.
    Store(StoreError),
}

/// Where LFS objects live. Objects are named only by their [`Oid`]; each
/// backend keeps them under [`Oid::key`].
///
/// The futures are not `Send`: Workers run on one thread.
pub trait Store {
    /// An upload body as the host hands it over (a stream on a Worker,
    /// bytes in tests).
    type Body;
    /// A download body as the host hands it back.
    type Download;

    /// The stored size of `oid`, or `None` when the store lacks it.
    fn stat(&self, oid: &Oid) -> impl Future<Output = Result<Option<u64>, StoreError>>;

    /// Keeps `body` as `oid`. A backend must not keep the bytes unless their
    /// SHA-256 is `oid` and they are exactly `size` bytes long; every
    /// backend has the store itself check the hash before it commits the
    /// object (R2's `sha256` put option, S3's signed
    /// `x-amz-content-sha256`), so a bad upload never becomes visible.
    fn put(
        &self,
        oid: &Oid,
        size: u64,
        body: Self::Body,
    ) -> impl Future<Output = Result<(), PutError>>;

    /// The object's size and bytes, or `None` when the store lacks it.
    fn get(
        &self,
        oid: &Oid,
    ) -> impl Future<Output = Result<Option<(u64, Self::Download)>, StoreError>>;

    /// Bytes stored in total, for the quota.
    fn used_bytes(&self) -> impl Future<Output = Result<u64, StoreError>>;
}
