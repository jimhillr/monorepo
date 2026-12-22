//! A [`Store`] on an R2 bucket bound to the Worker (forge decision 0021
//! point 2): the Worker holds no storage key. wasm only, `r2` feature.
//!
//! Uploads pass R2's `sha256` put option, so R2 hashes the streamed body and
//! refuses to keep it unless it matches the object ID.

use worker::{Bucket, ByteStream, Data, web_sys::ReadableStream};

use crate::Oid;
use crate::store::{PutError, Store, StoreError};

/// An R2 bucket binding as a [`Store`].
#[derive(Debug)]
pub struct R2Store {
    bucket: Bucket,
}

impl R2Store {
    /// A store over the bound bucket.
    pub fn new(bucket: Bucket) -> Self {
        Self { bucket }
    }
}

fn store_error(e: &worker::Error) -> StoreError {
    StoreError(format!("R2: {e}"))
}

impl Store for R2Store {
    /// The request body, as the Worker received it (`req.inner().body()`).
    type Body = ReadableStream;
    type Download = ByteStream;

    async fn stat(&self, oid: &Oid) -> Result<Option<u64>, StoreError> {
        let object = self
            .bucket
            .head(oid.key())
            .await
            .map_err(|e| store_error(&e))?;
        Ok(object.map(|o| o.size()))
    }

    async fn put(&self, oid: &Oid, size: u64, body: ReadableStream) -> Result<(), PutError> {
        let stored = self
            .bucket
            .put(oid.key(), Data::ReadableStream(body))
            .sha256(oid.digest().to_vec())
            .execute()
            .await;
        match stored {
            Ok(Some(object)) if object.size() == size => Ok(()),
            // A body with the right SHA-256 has the right length, so this
            // can't happen; never keep it if it does.
            Ok(Some(_)) => {
                let _ = self.bucket.delete(oid.key()).await;
                Err(PutError::SizeMismatch)
            }
            Ok(None) => Err(PutError::Store(StoreError(
                "R2 put returned no object".to_owned(),
            ))),
            Err(e) => {
                let text = e.to_string().to_ascii_lowercase();
                if text.contains("sha-256") || text.contains("sha256") || text.contains("checksum")
                {
                    Err(PutError::HashMismatch)
                } else {
                    Err(PutError::Store(store_error(&e)))
                }
            }
        }
    }

    async fn get(&self, oid: &Oid) -> Result<Option<(u64, ByteStream)>, StoreError> {
        let object = self
            .bucket
            .get(oid.key())
            .execute()
            .await
            .map_err(|e| store_error(&e))?;
        let Some(object) = object else {
            return Ok(None);
        };
        let size = object.size();
        let body = object
            .body()
            .ok_or_else(|| StoreError("R2 object has no body".to_owned()))?
            .stream()
            .map_err(|e| store_error(&e))?;
        Ok(Some((size, body)))
    }

    async fn used_bytes(&self) -> Result<u64, StoreError> {
        let mut total = 0u64;
        let mut cursor: Option<String> = None;
        loop {
            let mut list = self.bucket.list();
            if let Some(cursor) = cursor.take() {
                list = list.cursor(cursor);
            }
            let page = list.execute().await.map_err(|e| store_error(&e))?;
            total = page
                .objects()
                .iter()
                .fold(total, |sum, o| sum.saturating_add(o.size()));
            match (page.truncated(), page.cursor()) {
                (true, Some(next)) => cursor = Some(next),
                _ => return Ok(total),
            }
        }
    }
}
