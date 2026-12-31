//! The SQL for the three access tables in an app's tenant (decision 0002
//! item 5), shared by the D1 store and the SQLite tests so both run the
//! same statements. Table names carry the tenant (decision 0021), which is
//! checked to be a plain identifier because it is written into the SQL;
//! every value is a bound `?N` parameter.

use crate::Error;

use super::Names;

/// The statements for one tenant's tables.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sql {
    pub(super) tenant: String,
    pub(super) names: Names,
    /// The history ends its oldest rows ([`Sql::ending`]).
    pub(super) ends: bool,
}

impl Sql {
    /// The statements for `tenant`, such as `blue_eel`.
    ///
    /// # Errors
    ///
    /// [`Error::BadReference`] unless `tenant` is lowercase letters, digits
    /// and `_`, starting with a letter.
    pub fn new(tenant: &str) -> Result<Self, Error> {
        let ok = tenant.starts_with(|c: char| c.is_ascii_lowercase())
            && tenant
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
            && tenant.len() <= 40;
        if !ok {
            return Err(Error::BadReference {
                text: tenant.to_owned(),
                message: "a tenant is lowercase letters, digits and `_`, starting with a letter"
                    .to_owned(),
            });
        }
        Ok(Self {
            tenant: tenant.to_owned(),
            names: Names::Labels,
            ends: false,
        })
    }

    /// The statements for tables made before labels, which keep an email
    /// with each level ([`Names::Emails`]).
    ///
    /// # Errors
    ///
    /// As [`Sql::new`].
    pub fn with_emails(tenant: &str) -> Result<Self, Error> {
        Ok(Self {
            names: Names::Emails,
            ..Self::new(tenant)?
        })
    }

    /// The statements for tables on their way from [`Sql::with_emails`] to
    /// [`Sql::new`], after [`Sql::add_labels`] ([`Names::Moving`]).
    ///
    /// # Errors
    ///
    /// As [`Sql::new`].
    pub fn moving(tenant: &str) -> Result<Self, Error> {
        Ok(Self {
            names: Names::Moving,
            ..Self::new(tenant)?
        })
    }

    /// Which columns the tables have.
    #[must_use]
    pub fn names(&self) -> Names {
        self.names
    }

    /// The migration that makes the tables and the triggers that keep the
    /// history append-only. An app commits it as one of its D1 migrations;
    /// it is safe to run twice. An app whose admins are in the app commits
    /// [`Sql::admin_migration`] too.
    #[must_use]
    pub fn migration(&self) -> String {
        let t = &self.tenant;
        let (name, called) = match self.names {
            Names::Labels => ("name TEXT,\n  ", "label TEXT"),
            Names::Emails => ("", "email TEXT NOT NULL"),
            Names::Moving => ("name TEXT,\n  ", "email TEXT NOT NULL,\n  label TEXT"),
        };
        format!(
            "-- Access tables for the `{t}` tenant (auth_sdk decision 0002 item 5),\n\
             -- from auth_sdk_authz::access::Sql::migration.\n\
             CREATE TABLE IF NOT EXISTS {t}_access_requests (\n  \
               sub TEXT PRIMARY KEY,\n  \
               {name}email TEXT NOT NULL,\n  \
               requested_at INTEGER NOT NULL\n\
             );\n\
             CREATE TABLE IF NOT EXISTS {t}_appointments (\n  \
               sub TEXT PRIMARY KEY,\n  \
               relation TEXT NOT NULL,\n  \
               {called},\n  \
               appointed_by TEXT NOT NULL,\n  \
               appointed_at INTEGER NOT NULL\n\
             );\n\
             CREATE TABLE IF NOT EXISTS {t}_access_history (\n  \
               id INTEGER PRIMARY KEY,\n  \
               at INTEGER NOT NULL,\n  \
               actor_sub TEXT NOT NULL,\n  \
               sub TEXT NOT NULL,\n  \
               level_before TEXT,\n  \
               level_after TEXT,\n  \
               reason TEXT NOT NULL,\n  \
               prev_hash TEXT NOT NULL,\n  \
               hash TEXT NOT NULL UNIQUE\n\
             );\n\
             CREATE TRIGGER IF NOT EXISTS {t}_access_history_no_update\n\
             BEFORE UPDATE ON {t}_access_history\n\
             BEGIN SELECT RAISE(ABORT, 'access history is append-only'); END;\n\
             CREATE TRIGGER IF NOT EXISTS {t}_access_history_no_delete\n\
             BEFORE DELETE ON {t}_access_history\n\
             BEGIN SELECT RAISE(ABORT, 'access history is append-only'); END;\n"
        )
    }

    /// The migration from [`Sql::with_emails`]'s tables to [`Sql::new`]'s,
    /// for an app where nobody has signed in yet: it drops the email
    /// column, so an app with people in it takes the steps in standards
    /// decision 0056 instead.
    #[must_use]
    pub fn emails_to_labels(&self) -> String {
        let t = &self.tenant;
        format!(
            "-- The `{t}` tenant's access tables keep no email once a request is\n\
             -- answered (standards decision 0056), from\n\
             -- auth_sdk_authz::access::Sql::emails_to_labels. Only for empty tables.\n\
             ALTER TABLE {t}_access_requests ADD COLUMN name TEXT;\n\
             ALTER TABLE {t}_appointments ADD COLUMN label TEXT;\n\
             ALTER TABLE {t}_appointments DROP COLUMN email;\n"
        )
    }

    /// The migration from [`Sql::with_emails`]'s tables to
    /// [`Sql::moving`]'s, for an app with people in it. It only adds, so the
    /// version before still works.
    #[must_use]
    pub fn add_labels(&self) -> String {
        let t = &self.tenant;
        format!(
            "-- What the `{t}` tenant's admins call people, and the name on an open\n\
             -- request (standards decision 0056), from\n\
             -- auth_sdk_authz::access::Sql::add_labels.\n\
             ALTER TABLE {t}_access_requests ADD COLUMN name TEXT;\n\
             ALTER TABLE {t}_appointments ADD COLUMN label TEXT;\n"
        )
    }

    fn called(&self) -> &'static str {
        match self.names {
            Names::Labels => "label",
            Names::Emails => "email",
            Names::Moving => "label, email",
        }
    }

    /// `?1` sub. Columns as [`super::Appointment`], with the label,
    /// the email or both, whichever the tables have.
    #[must_use]
    pub fn appointment(&self) -> String {
        format!(
            "SELECT sub, relation, {}, appointed_by, appointed_at \
             FROM {}_appointments WHERE sub = ?1",
            self.called(),
            self.tenant
        )
    }

    /// Every appointment, oldest first.
    #[must_use]
    pub fn appointments(&self) -> String {
        format!(
            "SELECT sub, relation, {}, appointed_by, appointed_at \
             FROM {}_appointments ORDER BY appointed_at, sub",
            self.called(),
            self.tenant
        )
    }

    /// Every access request, oldest first.
    #[must_use]
    pub fn requests(&self) -> String {
        let name = match self.names {
            Names::Labels | Names::Moving => "name",
            Names::Emails => "NULL AS name",
        };
        format!(
            "SELECT sub, {name}, email, requested_at \
             FROM {}_access_requests ORDER BY requested_at, sub",
            self.tenant
        )
    }

    /// The request's row, with its name where the tables have one. Asking
    /// again refreshes it.
    #[must_use]
    pub fn put_request(&self, request: &super::AccessRequest) -> Statement {
        let mut values = vec![
            request.sub.as_str().into(),
            request.email.as_str().into(),
            Value::Int(request.requested_at),
        ];
        let (name, bound, refreshed) = match self.names {
            Names::Labels | Names::Moving => {
                values.push(request.name.as_deref().into());
                (", name", ", ?4", ", name = excluded.name")
            }
            Names::Emails => ("", "", ""),
        };
        let query = format!(
            "INSERT INTO {}_access_requests (sub, email, requested_at{name}) \
             VALUES (?1, ?2, ?3{bound}) \
             ON CONFLICT (sub) DO UPDATE SET email = excluded.email, \
             requested_at = excluded.requested_at{refreshed}",
            self.tenant
        );
        (query, values)
    }

    /// `?1` sub.
    #[must_use]
    pub fn delete_request(&self) -> String {
        format!("DELETE FROM {}_access_requests WHERE sub = ?1", self.tenant)
    }

    /// `?1` cutoff: deletes requests made before it.
    #[must_use]
    pub fn delete_requests_before(&self) -> String {
        format!(
            "DELETE FROM {}_access_requests WHERE requested_at < ?1",
            self.tenant
        )
    }

    /// `?1` sub, `?2` label or `NULL`.
    #[must_use]
    pub fn set_label(&self) -> String {
        format!(
            "UPDATE {}_appointments SET label = ?2 WHERE sub = ?1",
            self.tenant
        )
    }

    /// `?1` sub, `?2` relation, `?3` `appointed_by`, `?4` `appointed_at`,
    /// then the label, the email or both. Fails if they already have a row.
    #[must_use]
    pub fn insert_appointment(&self) -> String {
        format!(
            "INSERT INTO {}_appointments (sub, relation, appointed_by, appointed_at, {}) \
             VALUES (?1, ?2, ?3, ?4, {})",
            self.tenant,
            self.called(),
            if self.names == Names::Moving {
                "?5, ?6"
            } else {
                "?5"
            }
        )
    }

    /// `?1` sub, `?2` relation.
    #[must_use]
    pub fn update_level(&self) -> String {
        format!(
            "UPDATE {}_appointments SET relation = ?2 WHERE sub = ?1",
            self.tenant
        )
    }

    /// `?1` sub.
    #[must_use]
    pub fn delete_appointment(&self) -> String {
        format!("DELETE FROM {}_appointments WHERE sub = ?1", self.tenant)
    }

    /// The newest history row. Columns as [`super::HistoryEntry`].
    #[must_use]
    pub fn last_entry(&self) -> String {
        format!("{} ORDER BY id DESC LIMIT 1", self.history_columns())
    }

    /// Every history row, oldest first.
    #[must_use]
    pub fn history(&self) -> String {
        format!("{} ORDER BY id", self.history_columns())
    }

    /// `?1` id to `?9` hash, in [`super::HistoryEntry`]'s order. The id is
    /// the primary key, so two changes made at once from the same last row
    /// can't both land: the second batch fails and nothing of it is kept.
    #[must_use]
    pub fn insert_history(&self) -> String {
        format!(
            "INSERT INTO {}_access_history \
             (id, at, actor_sub, sub, level_before, level_after, reason, prev_hash, hash) \
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            self.tenant
        )
    }

    fn history_columns(&self) -> String {
        format!(
            "SELECT id, at, actor_sub, sub, level_before, level_after, reason, prev_hash, hash \
             FROM {}_access_history",
            self.tenant
        )
    }
}

/// A value bound to a `?N` parameter.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Value {
    Text(String),
    Int(u64),
    Null,
}

impl From<&str> for Value {
    fn from(text: &str) -> Self {
        Self::Text(text.to_owned())
    }
}

impl From<Option<&str>> for Value {
    fn from(text: Option<&str>) -> Self {
        text.map_or(Self::Null, Self::from)
    }
}

/// One statement and its parameters, in order.
pub type Statement = (String, Vec<Value>);

impl Sql {
    /// The values for [`Sql::insert_appointment`].
    fn appointment_values(&self, a: &super::Appointment) -> Vec<Value> {
        let mut values = vec![
            a.sub.as_str().into(),
            a.relation.as_str().into(),
            a.appointed_by.as_str().into(),
            Value::Int(a.appointed_at),
        ];
        if self.names != Names::Emails {
            values.push(a.label.as_deref().into());
        }
        if self.names != Names::Labels {
            // The column is `NOT NULL`.
            values.push(a.email.as_deref().unwrap_or_default().into());
        }
        values
    }

    /// The statements for [`super::AccessStore::commit`], to run as one
    /// batch: the change, deleting an appointee's request, and the history
    /// row last, so a taken id undoes the lot.
    #[must_use]
    pub fn commit(&self, change: &super::Change, entry: &super::HistoryEntry) -> Vec<Statement> {
        use super::Change;
        let mut batch = match change {
            Change::Appoint(a) => vec![
                (self.insert_appointment(), self.appointment_values(a)),
                (self.delete_request(), vec![a.sub.as_str().into()]),
            ],
            Change::ChangeLevel { sub, relation } => vec![(
                self.update_level(),
                vec![sub.as_str().into(), relation.as_str().into()],
            )],
            Change::Remove { sub } => {
                vec![(self.delete_appointment(), vec![sub.as_str().into()])]
            }
        };
        batch.push((
            self.insert_history(),
            vec![
                Value::Int(entry.id),
                Value::Int(entry.at),
                entry.actor_sub.as_str().into(),
                entry.sub.as_str().into(),
                entry.level_before.as_deref().into(),
                entry.level_after.as_deref().into(),
                entry.reason.as_str().into(),
                entry.prev_hash.as_str().into(),
                entry.hash.as_str().into(),
            ],
        ));
        batch
    }
}
