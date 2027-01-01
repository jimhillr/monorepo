//! **Delete my account**, as Cued does it for the shared account service
//! (`auth_sdk` decision 0008, CUED-017).
//!
//! Closing hides everything the person has, for 90 days or until they keep
//! their account. What they share ends for good first, for both people: a
//! hidden row would keep the other from pairing again, and keeping the
//! account must not bring back a partner who has gone on without them.

use auth_sdk_account::product::{Handler, OwnedTables, Store};
use product_db::Error;

use super::pairing;

pub struct Closing<'a, S>(pub OwnedTables<'a, S>);

impl<S: Store> Closing<'_, S> {
    async fn end_sharing(&self, account: &str) -> Result<(), String> {
        let ended = async {
            let mut writes = pairing::ending(self.0.store, account).await?;
            writes.push(pairing::drop_invite(account));
            self.0.store.write(&writes).await
        };
        ended.await.map_err(|error: Error| error.to_string())
    }
}

impl<S: Store> Handler for Closing<'_, S> {
    async fn close(&self, sub: &str) -> Result<(), String> {
        self.end_sharing(sub).await?;
        self.0.close(sub).await
    }

    async fn open(&self, sub: &str) -> Result<(), String> {
        self.0.open(sub).await
    }

    async fn erase(&self, sub: &str) -> Result<(), String> {
        // Again: somebody may have accepted a link while it was closing.
        self.end_sharing(sub).await?;
        self.0.erase(sub).await
    }
}
