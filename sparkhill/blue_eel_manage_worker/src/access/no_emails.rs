//! The access store without the emails its table still has a column for
//! (standards decision 0056).
//!
//! `blue_eel_appointments.email` is `NOT NULL` with no default, so a new
//! row must still name it: the store below writes an empty string there,
//! and its reads still fetch the column. [`NoEmails`] gives it no email to
//! write and drops the ones it reads, so the rest of the Worker neither
//! keeps nor sees one. Both go in `sparkhill/issues/blue-eel-emails-2-stop.md`.

use auth_sdk_authz::access::{
    AccessRequest, AccessStore, Appointment, Change, HistoryEntry, HistoryStart, Names, StoreError,
};

/// `S`, a store for tables on their way from emails to labels
/// ([`Names::Moving`]), as if they had no email column.
#[derive(Debug)]
pub struct NoEmails<S>(pub S);

fn without(mut row: Appointment) -> Appointment {
    row.email = None;
    row
}

impl<S: AccessStore> AccessStore for NoEmails<S> {
    fn names(&self) -> Names {
        Names::Labels
    }

    async fn appointment(&self, sub: &str) -> Result<Option<Appointment>, StoreError> {
        Ok(self.0.appointment(sub).await?.map(without))
    }

    async fn appointments(&self) -> Result<Vec<Appointment>, StoreError> {
        let rows = self.0.appointments().await?;
        Ok(rows.into_iter().map(without).collect())
    }

    async fn requests(&self) -> Result<Vec<AccessRequest>, StoreError> {
        self.0.requests().await
    }

    async fn put_request(&self, request: &AccessRequest) -> Result<(), StoreError> {
        self.0.put_request(request).await
    }

    async fn delete_request(&self, sub: &str) -> Result<(), StoreError> {
        self.0.delete_request(sub).await
    }

    async fn delete_requests_before(&self, cutoff: u64) -> Result<(), StoreError> {
        self.0.delete_requests_before(cutoff).await
    }

    async fn set_label(&self, sub: &str, label: Option<&str>) -> Result<(), StoreError> {
        self.0.set_label(sub, label).await
    }

    async fn last_entry(&self) -> Result<Option<HistoryEntry>, StoreError> {
        self.0.last_entry().await
    }

    async fn history(&self) -> Result<Vec<HistoryEntry>, StoreError> {
        self.0.history().await
    }

    async fn history_start(&self) -> Result<HistoryStart, StoreError> {
        self.0.history_start().await
    }

    async fn commit(&self, change: &Change, entry: &HistoryEntry) -> Result<(), StoreError> {
        self.0.commit(change, entry).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::access::tests::run;
    use auth_sdk_authz::access::MemoryStore;

    #[test]
    fn a_row_an_earlier_version_wrote_is_read_without_its_email() {
        let store = NoEmails(MemoryStore::moving());
        let old = Appointment {
            sub: "auth0|ana".into(),
            relation: "domain_expert".into(),
            label: Some("Ana, school therapist".into()),
            email: Some("ana@example.com".into()),
            appointed_by: "auth0|owner".into(),
            appointed_at: 5,
        };
        let entry = HistoryEntry {
            id: 1,
            at: 5,
            actor_sub: "auth0|owner".into(),
            sub: "auth0|ana".into(),
            level_before: None,
            level_after: Some("domain_expert".into()),
            reason: "asked".into(),
            prev_hash: String::new(),
            hash: String::new(),
        };
        run(store.commit(&Change::Appoint(old.clone()), &entry)).unwrap();
        let read = Appointment { email: None, ..old };
        assert_eq!(
            run(store.appointments()).unwrap(),
            std::slice::from_ref(&read)
        );
        assert_eq!(run(store.appointment("auth0|ana")).unwrap(), Some(read));
    }
}
