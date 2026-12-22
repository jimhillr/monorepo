//! An in-memory [`Store`], for tests and local runs. It checks the hash and
//! size itself before keeping anything, as every backend must.

use std::collections::BTreeMap;
use std::sync::{Mutex, PoisonError};

use crate::Oid;
use crate::store::{PutError, Store, StoreError};

/// Objects in a map keyed by [`Oid::key`].
#[derive(Debug, Default)]
pub struct MemoryStore {
    objects: Mutex<BTreeMap<String, Vec<u8>>>,
}

impl MemoryStore {
    /// An empty store.
    pub fn new() -> Self {
        Self::default()
    }

    fn with<T>(&self, f: impl FnOnce(&mut BTreeMap<String, Vec<u8>>) -> T) -> T {
        let mut map = self.objects.lock().unwrap_or_else(PoisonError::into_inner);
        f(&mut map)
    }

    /// The keys held, in order.
    pub fn keys(&self) -> Vec<String> {
        self.with(|map| map.keys().cloned().collect())
    }
}

impl Store for MemoryStore {
    type Body = Vec<u8>;
    type Download = Vec<u8>;

    async fn stat(&self, oid: &Oid) -> Result<Option<u64>, StoreError> {
        Ok(self.with(|map| map.get(&oid.key()).map(|b| b.len() as u64)))
    }

    async fn put(&self, oid: &Oid, size: u64, body: Vec<u8>) -> Result<(), PutError> {
        if body.len() as u64 != size {
            return Err(PutError::SizeMismatch);
        }
        if Oid::of(&body) != *oid {
            return Err(PutError::HashMismatch);
        }
        self.with(|map| map.insert(oid.key(), body));
        Ok(())
    }

    async fn get(&self, oid: &Oid) -> Result<Option<(u64, Vec<u8>)>, StoreError> {
        Ok(self.with(|map| {
            map.get(&oid.key())
                .map(|bytes| (bytes.len() as u64, bytes.clone()))
        }))
    }

    async fn used_bytes(&self) -> Result<u64, StoreError> {
        Ok(self.with(|map| map.values().map(|b| b.len() as u64).sum()))
    }
}
