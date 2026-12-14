//! [`MemoryFlagStore`]: a [`FlagStore`] in memory, for tests of the logic
//! and of the apps that use it. It keeps the D1 store's promise: a commit
//! with a taken history id changes nothing.

use std::cell::RefCell;

use super::{Change, FlagStore, HistoryEntry, StateRow, StoreError, UserSetting};

/// The three tables in memory. [`MemoryFlagStore::fail`] makes every call
/// fail, as D1 does when it can't be reached.
#[derive(Debug, Default)]
pub struct MemoryFlagStore {
    tables: RefCell<Tables>,
    failing: RefCell<bool>,
    reads: RefCell<usize>,
}

#[derive(Debug, Default, Clone)]
struct Tables {
    states: Vec<StateRow>,
    users: Vec<UserSetting>,
    history: Vec<HistoryEntry>,
}

impl MemoryFlagStore {
    /// An empty store.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// From now on, every call fails (`true`) or works (`false`).
    pub fn fail(&self, failing: bool) {
        *self.failing.borrow_mut() = failing;
    }

    /// How many times the states for everyone were read, so tests can
    /// show the 60-second cache.
    #[must_use]
    pub fn state_reads(&self) -> usize {
        *self.reads.borrow()
    }

    /// Writes a row as a deploy token could, past the service's checks,
    /// so tests can show a bad row fails closed.
    pub fn put_raw_user(&self, setting: UserSetting) {
        let mut tables = self.tables.borrow_mut();
        tables
            .users
            .retain(|u| !(u.sub == setting.sub && u.flag == setting.flag));
        tables.users.push(setting);
    }

    /// Writes a state row as a deploy token could, word unchecked.
    pub fn put_raw_state(&self, row: StateRow) {
        let mut tables = self.tables.borrow_mut();
        tables.states.retain(|s| s.flag != row.flag);
        tables.states.push(row);
    }

    /// Replaces a history row past the triggers a real database has, so
    /// tests can show the chain check finds it.
    pub fn tamper_with_history(&self, entry: HistoryEntry) {
        let mut tables = self.tables.borrow_mut();
        if let Some(row) = tables.history.iter_mut().find(|e| e.id == entry.id) {
            *row = entry;
        }
    }

    fn read<T>(&self, f: impl FnOnce(&Tables) -> T) -> Result<T, StoreError> {
        if *self.failing.borrow() {
            return Err(StoreError("the database can't be reached".to_owned()));
        }
        Ok(f(&self.tables.borrow()))
    }
}

#[allow(clippy::unused_async_trait_impl)] // Memory never waits; the trait is async for D1.
impl FlagStore for MemoryFlagStore {
    async fn states(&self) -> Result<Vec<StateRow>, StoreError> {
        *self.reads.borrow_mut() += 1;
        self.read(|t| t.states.clone())
    }

    async fn user_settings(&self, sub: &str) -> Result<Vec<UserSetting>, StoreError> {
        self.read(|t| t.users.iter().filter(|u| u.sub == sub).cloned().collect())
    }

    async fn all_user_settings(&self) -> Result<Vec<UserSetting>, StoreError> {
        self.read(|t| t.users.clone())
    }

    async fn last_entry(&self) -> Result<Option<HistoryEntry>, StoreError> {
        self.read(|t| t.history.last().cloned())
    }

    async fn history(&self) -> Result<Vec<HistoryEntry>, StoreError> {
        self.read(|t| t.history.clone())
    }

    async fn commit(&self, change: &Change, entry: &HistoryEntry) -> Result<(), StoreError> {
        let mut next = self.read(Clone::clone)?;
        if next.history.iter().any(|e| e.id == entry.id) {
            return Err(StoreError(format!("history id {} is taken", entry.id)));
        }
        match change {
            Change::SetState(row) => {
                next.states.retain(|s| s.flag != row.flag);
                next.states.push(row.clone());
            }
            Change::SetUser(setting) => {
                next.users
                    .retain(|u| !(u.sub == setting.sub && u.flag == setting.flag));
                next.users.push(setting.clone());
            }
            Change::ClearUser { sub, flag } => {
                next.users.retain(|u| !(&u.sub == sub && &u.flag == flag));
            }
        }
        next.history.push(entry.clone());
        *self.tables.borrow_mut() = next;
        Ok(())
    }
}
