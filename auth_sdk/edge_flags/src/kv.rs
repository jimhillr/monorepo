//! The Workers KV seat of [`FlagStore`]: the site's own namespace
//! (`jimhillr-<project>-flags`), one JSON value under [`KV_KEY`].

use worker::kv::KvStore;

use crate::flags::{FlagStore, KV_KEY, StoreError};

/// A site's flags namespace, bound to its Worker.
pub struct KvFlags(pub KvStore);

impl FlagStore for KvFlags {
    async fn read(&self) -> Result<Option<String>, StoreError> {
        self.0
            .get(KV_KEY)
            .text()
            .await
            .map_err(|e| StoreError(e.to_string()))
    }
}
