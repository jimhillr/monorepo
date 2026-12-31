//! [`MemoryStore`]: an [`AccessStore`] in memory, for tests of the logic
//! and of the apps that use it. It keeps the D1 store's promises: a commit
//! with a taken history id, a change that doesn't apply or one that would
//! leave no admin changes nothing.

use std::cell::RefCell;

use crate::levels::ADMIN;

use super::{AccessRequest, AccessStore, Appointment, Change, HistoryEntry, Names, StoreError};

/// The three tables in memory. [`MemoryStore::fail`] makes every call
/// fail, as D1 does when it can't be reached.
#[derive(Debug, Default)]
pub struct MemoryStore {
    tables: RefCell<Tables>,
    failing: RefCell<bool>,
    names: Names,
}

#[derive(Debug, Default, Clone)]
struct Tables {
    requests: Vec<AccessRequest>,
    appointments: Vec<Appointment>,
    history: Vec<HistoryEntry>,
}

impl MemoryStore {
    /// An empty store.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// An empty store like a database that still keeps emails
    /// ([`Names::Emails`]).
    #[must_use]
    pub fn with_emails() -> Self {
        Self {
            names: Names::Emails,
            ..Self::default()
        }
    }

    /// An empty store like a database on its way from emails to labels
    /// ([`Names::Moving`]).
    #[must_use]
    pub fn moving() -> Self {
        Self {
            names: Names::Moving,
            ..Self::default()
        }
    }

    /// From now on, every call fails (`true`) or works (`false`).
    pub fn fail(&self, failing: bool) {
        *self.failing.borrow_mut() = failing;
    }

    /// Replaces a history row as a deploy token could, past the triggers a
    /// real database has, so tests can show the chain check finds it.
    pub fn tamper_with_history(&self, entry: HistoryEntry) {
        let mut tables = self.tables.borrow_mut();
        if let Some(row) = tables.history.iter_mut().find(|e| e.id == entry.id) {
            *row = entry;
        }
    }

    fn read<T>(&self, f: impl FnOnce(&Tables) -> T) -> Result<T, StoreError> {
        self.up()?;
        Ok(f(&self.tables.borrow()))
    }

    fn write(&self, f: impl FnOnce(&mut Tables)) -> Result<(), StoreError> {
        self.up()?;
        f(&mut self.tables.borrow_mut());
        Ok(())
    }

    fn up(&self) -> Result<(), StoreError> {
        if *self.failing.borrow() {
            return Err(StoreError("the database can't be reached".to_owned()));
        }
        Ok(())
    }
}

#[allow(clippy::unused_async_trait_impl)] // Memory never waits; the trait is async for D1.
impl AccessStore for MemoryStore {
    fn names(&self) -> Names {
        self.names
    }

    async fn appointment(&self, sub: &str) -> Result<Option<Appointment>, StoreError> {
        self.read(|t| t.appointments.iter().find(|a| a.sub == sub).cloned())
    }

    async fn appointments(&self) -> Result<Vec<Appointment>, StoreError> {
        self.read(|t| t.appointments.clone())
    }

    async fn requests(&self) -> Result<Vec<AccessRequest>, StoreError> {
        self.read(|t| t.requests.clone())
    }

    async fn put_request(&self, request: &AccessRequest) -> Result<(), StoreError> {
        self.write(|t| {
            t.requests.retain(|r| r.sub != request.sub);
            t.requests.push(request.clone());
        })
    }

    async fn delete_request(&self, sub: &str) -> Result<(), StoreError> {
        self.write(|t| t.requests.retain(|r| r.sub != sub))
    }

    async fn delete_requests_before(&self, cutoff: u64) -> Result<(), StoreError> {
        self.write(|t| t.requests.retain(|r| r.requested_at >= cutoff))
    }

    async fn set_label(&self, sub: &str, label: Option<&str>) -> Result<(), StoreError> {
        self.write(|t| {
            for row in t.appointments.iter_mut().filter(|a| a.sub == sub) {
                row.label = label.map(str::to_owned);
            }
        })
    }

    async fn last_entry(&self) -> Result<Option<HistoryEntry>, StoreError> {
        self.read(|t| t.history.last().cloned())
    }

    async fn history(&self) -> Result<Vec<HistoryEntry>, StoreError> {
        self.read(|t| t.history.clone())
    }

    async fn commit(&self, change: &Change, entry: &HistoryEntry) -> Result<(), StoreError> {
        self.up()?;
        let mut next = self.tables.borrow().clone();
        if next.history.iter().any(|e| e.id == entry.id) {
            return Err(StoreError(format!("history id {} is taken", entry.id)));
        }
        let row = |sub: &str, t: &mut Tables| t.appointments.iter().position(|a| a.sub == sub);
        match change {
            Change::Appoint(appointment) => {
                if row(&appointment.sub, &mut next).is_some() {
                    return Err(StoreError("they already have a row".to_owned()));
                }
                next.requests.retain(|r| r.sub != appointment.sub);
                next.appointments.push(appointment.clone());
            }
            Change::ChangeLevel { sub, relation } => {
                let i = row(sub, &mut next).ok_or_else(|| StoreError("no row".to_owned()))?;
                relation.clone_into(&mut next.appointments[i].relation);
            }
            Change::Remove { sub } => {
                let i = row(sub, &mut next).ok_or_else(|| StoreError("no row".to_owned()))?;
                next.appointments.remove(i);
            }
        }
        let has_admin = |t: &Tables| t.appointments.iter().any(|a| a.relation == ADMIN);
        if has_admin(&self.tables.borrow()) && !has_admin(&next) {
            return Err(StoreError(super::sql_admins::ALWAYS_ONE.to_owned()));
        }
        next.history.push(entry.clone());
        *self.tables.borrow_mut() = next;
        Ok(())
    }
}
