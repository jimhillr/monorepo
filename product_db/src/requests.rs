//! Requests and invitations: the only rows that may hold a person's email
//! and name, and only while they are open
//! ([standards decision 0056](../../standards/docs/decisions/0056-account-ids-not-emails.md),
//! PID-101 to PID-104).
//!
//! A table is one or the other when it declares these columns:
//!
//! | Column | On a request | On an invitation |
//! | --- | --- | --- |
//! | [`Column::shared_email`] | The asker's | The one the inviter typed |
//! | [`Column::shared_name`], if it has one | What to call them | The same |
//! | [`Column::asker`] or [`Column::invitee`] | Who asks | Empty until someone accepts |
//! | [`Column::ends_at`] | When it closes by itself | The same |
//!
//! [`open`] is the only way to write a row's email, name and end date, at
//! most [`MAX_DAYS`] days ahead. [`close`] ends one for any reason,
//! [`accept`] ends an invitation that someone took, [`close_ended`] ends
//! those out of time and [`cancel`] deletes one account's. What closing
//! does is declared once, as [`OnClose`]. No query a product makes can
//! filter on the email or name.
//!
//! Times passed in are unix milliseconds, as in [`crate::deletion`]. The
//! end date is kept in the unit its column declares ([`Clock`]).

use crate::batch::Write;
use crate::error::Error;
use crate::query::{Delete, Insert, Op, Select, Update};
use crate::schema::{Column, Kind, Table};
use crate::value::Value;

/// The longest a request or invitation may stay open (PID-103).
pub const MAX_DAYS: u64 = 30;

const MS_PER_DAY: u64 = 86_400_000;

/// What happens to a row when its request or invitation closes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OnClose {
    /// The email and name are erased and the row stays, naming people by
    /// account ID only. A row with an email is open; one without is closed.
    KeepIds,
    /// The row is deleted, for a product whose history already keeps the
    /// account ID. Every row is open.
    DeleteRow,
}

/// The unit an end date is kept in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Clock {
    Seconds,
    Millis,
}

impl Clock {
    /// `ms` in this unit, rounded down, so a row never ends late.
    fn at(self, ms: u64) -> Value {
        let n = match self {
            Self::Seconds => ms / 1000,
            Self::Millis => ms,
        };
        Value::Int(i64::try_from(n).unwrap_or(i64::MAX))
    }
}

/// What a column of a request or invitation holds. A column of any other
/// table has none.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Part {
    Email,
    Name,
    /// The account ID of who asked.
    Asker,
    /// The account ID of who accepted, empty until then.
    Invitee,
    EndsAt(OnClose, Clock),
}

impl Part {
    /// The email and name: no query may filter on them, and closing
    /// erases them.
    pub(crate) fn is_detail(self) -> bool {
        matches!(self, Self::Email | Self::Name)
    }
}

/// The parts of a table that holds requests or invitations.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Shape {
    email: &'static str,
    name: Option<&'static str>,
    pub(crate) account: &'static str,
    pub(crate) invitation: bool,
    ends_at: &'static str,
    pub(crate) on_close: OnClose,
    clock: Clock,
}

impl Shape {
    /// `table`'s parts, or `None` when it holds no requests. Only
    /// [`check`] says why a half-declared one is wrong.
    pub(crate) fn of(table: &Table) -> Option<Self> {
        let find = |wanted: fn(Part) -> bool| -> Option<&'static Column> {
            table.columns.iter().find(|c| c.part.is_some_and(wanted))
        };
        let email = find(|p| p == Part::Email)?;
        let account = find(|p| matches!(p, Part::Asker | Part::Invitee))?;
        let ends_at = find(|p| matches!(p, Part::EndsAt(..)))?;
        let Some(Part::EndsAt(on_close, clock)) = ends_at.part else {
            return None;
        };
        Some(Self {
            email: email.name,
            name: find(|p| p == Part::Name).map(|c| c.name),
            account: account.name,
            invitation: account.part == Some(Part::Invitee),
            ends_at: ends_at.name,
            on_close,
            clock,
        })
    }

    /// Whether a closed row stays, so the account ID on it has an owner.
    pub(crate) fn keeps_ids(&self) -> bool {
        self.on_close == OnClose::KeepIds
    }
}

/// Checks a table's request columns: an email, one account ID and one end
/// date, together or not at all, and nothing that refers to a person by
/// email or name (PID-101).
pub(crate) fn check(table: &Table) -> Result<(), String> {
    let parts = || table.columns.iter().filter_map(|c| Some((c, c.part?)));
    if parts().next().is_none() {
        return Ok(());
    }
    let count = |wanted: fn(Part) -> bool| parts().filter(|(_, p)| wanted(*p)).count();
    if count(|p| p == Part::Email) != 1
        || count(|p| p == Part::Name) > 1
        || count(|p| matches!(p, Part::Asker | Part::Invitee)) != 1
        || count(|p| matches!(p, Part::EndsAt(..))) != 1
    {
        return Err(
            "holds requests or invitations, so it needs one shared email, at most one shared \
             name, one asker or invitee and one end date (PID-102, PID-103)"
                .to_owned(),
        );
    }
    let Some(shape) = Shape::of(table) else {
        return Ok(());
    };
    for (column, part) in parts() {
        let kind = match part {
            Part::EndsAt(..) => Kind::Integer,
            _ => Kind::Text,
        };
        if column.kind != kind {
            return Err(format!("column `{}` has the wrong type", column.name));
        }
        if part.is_detail() && column.required && shape.keeps_ids() {
            return Err(format!(
                "column `{}` can't be erased when a request closes, because it is required",
                column.name
            ));
        }
        if part.is_detail() && names_it(table, column.name) {
            return Err(format!(
                "has `{}` in its key or an index: a person is found by account ID only (PID-101)",
                column.name
            ));
        }
    }
    if shape.keeps_ids() {
        if table.columns.iter().any(|c| c.owner) {
            return Err(format!(
                "has an owner column, but its closed rows already belong to `{}`",
                shape.account
            ));
        }
        if !leads(table, shape.ends_at) {
            return Err(format!(
                "end date `{}` leads neither the key nor an index, so closing the ended ones \
                 would read every row",
                shape.ends_at
            ));
        }
    }
    Ok(())
}

fn names_it(table: &Table, column: &str) -> bool {
    let indexed = table.indexes.iter().flat_map(|i| i.columns.iter());
    table.key.iter().chain(indexed).any(|c| *c == column)
}

/// Whether `column` comes first in the key or an index.
pub(crate) fn leads(table: &Table, column: &str) -> bool {
    let first = |columns: &[&str]| columns.first() == Some(&column);
    first(table.key) || table.indexes.iter().any(|i| first(i.columns))
}

/// Opens a request or invitation: `row` is an [`Insert`] with everything
/// but the end date, which this adds. When the asker is in the key,
/// [`Insert::or_update`] renews their request: the email, name and end
/// date are then always replaced together.
///
/// # Errors
///
/// [`Error::BadQuery`] when `ends_at_ms` isn't after `now_ms` or is more
/// than [`MAX_DAYS`] days after it, when an invitation already names its
/// account, when a row that stays after closing has no email, or when a
/// renewal could change somebody else's row.
/// [`Error::BadTable`] for a table that holds no requests.
pub fn open(row: Insert, now_ms: u64, ends_at_ms: u64) -> Result<Write, Error> {
    let table = row.target();
    let shape = shape(table)?;
    let bad = |message: String| Err(Error::BadQuery { message });
    if ends_at_ms <= now_ms || ends_at_ms - now_ms > MAX_DAYS * MS_PER_DAY {
        return bad(format!(
            "a row in `{}` must end after now and within {MAX_DAYS} days (PID-103)",
            table.name
        ));
    }
    if shape.invitation && row.sets(shape.account).is_some() {
        return bad(format!(
            "an invitation in `{}` has no account until someone accepts it",
            table.name
        ));
    }
    let email = matches!(row.sets(shape.email), Some(Value::Text(t)) if !t.is_empty());
    if shape.keeps_ids() && !email {
        return bad(format!("a row opened in `{}` has no email", table.name));
    }
    if row.renews() && (shape.invitation || !table.key.contains(&shape.account)) {
        return bad(format!(
            "a row in `{}` can't be renewed, because its key doesn't name who asked",
            table.name
        ));
    }
    let ends_at = shape.clock.at(ends_at_ms);
    let details = [Some(shape.email), shape.name];
    Ok(row
        .opened(shape.ends_at, ends_at, details.into_iter().flatten())
        .into())
}

/// Closes the row whose key is `key`, in the key's order: approved,
/// declined, withdrawn or any other reason. Its email and name are gone in
/// this one write. A row already closed is left as it is.
///
/// # Errors
///
/// [`Error::BadQuery`] when `key` isn't the whole key, or
/// [`Error::BadTable`] for a table that holds no requests.
pub fn close(table: &'static Table, key: &[Value]) -> Result<Write, Error> {
    let shape = shape(table)?;
    Ok(match shape.on_close {
        OnClose::KeepIds => keyed(table, key)?
            .fold(erase(table, &shape), |q, (c, v)| q.filter(c, Op::Eq, v))
            .into(),
        OnClose::DeleteRow => keyed(table, key)?
            .fold(Delete::rows(table), |q, (c, v)| q.filter(c, Op::Eq, v))
            .into(),
    })
}

/// Closes an invitation because `account` took it, and puts their account
/// ID on in the same write when the row stays. Does nothing to one that is
/// closed or out of time.
///
/// First read the row and check that the account's **confirmed** email is
/// the one on it (PID-108): this can't see the sign-in.
///
/// # Errors
///
/// As [`close`], and [`Error::BadTable`] for a table of requests.
pub fn accept(
    table: &'static Table,
    key: &[Value],
    account: &str,
    now_ms: u64,
) -> Result<Write, Error> {
    let shape = shape(table)?;
    if !shape.invitation {
        return Err(bad_table(table, "holds requests, not invitations"));
    }
    let now = shape.clock.at(now_ms);
    Ok(match shape.on_close {
        OnClose::KeepIds => keyed(table, key)?
            .fold(
                erase(table, &shape).set(shape.account, account),
                |q, (c, v)| q.filter(c, Op::Eq, v),
            )
            .filter(shape.ends_at, Op::Gt, now)
            .into(),
        OnClose::DeleteRow => keyed(table, key)?
            .fold(Delete::rows(table), |q, (c, v)| q.filter(c, Op::Eq, v))
            .filter(shape.ends_at, Op::Gt, now)
            .into(),
    })
}

/// Closes every row of `tables` whose end date has come. Run it from the
/// Worker's cron, at least daily: an ended row keeps its email until then.
///
/// # Errors
///
/// [`Error::BadTable`] for a table that holds no requests.
pub fn close_ended(tables: &[&'static Table], now_ms: u64) -> Result<Vec<Write>, Error> {
    tables
        .iter()
        .map(|&table| {
            let shape = shape(table)?;
            let now = shape.clock.at(now_ms);
            Ok(match shape.on_close {
                OnClose::KeepIds => erase(table, &shape)
                    .filter(shape.ends_at, Op::Le, now)
                    .into(),
                OnClose::DeleteRow => Delete::rows(table)
                    .filter(shape.ends_at, Op::Le, now)
                    .into(),
            })
        })
        .collect()
}

/// Deletes `account`'s open requests, for an email change (PID-104) or a
/// delete. [`crate::deletion::soft_delete`] already does it for the
/// request tables it is given.
///
/// # Errors
///
/// [`Error::BadTable`] for a table that holds no requests, or holds
/// invitations: an open one names no account.
pub fn cancel(tables: &[&'static Table], account: &str) -> Result<Vec<Write>, Error> {
    tables
        .iter()
        .map(|&table| {
            let shape = shape(table)?;
            if shape.invitation {
                return Err(bad_table(
                    table,
                    "holds invitations, which name no account while open",
                ));
            }
            let mine = Delete::rows(table).filter(shape.account, Op::Eq, account);
            Ok(match shape.on_close {
                OnClose::KeepIds => mine.library_filter(shape.email, Op::IsNotNull),
                OnClose::DeleteRow => mine,
            }
            .into())
        })
        .collect()
}

/// The rows of `table` that are still open at `now_ms`, for the page that
/// lists them. Add filters on any column but the email and name.
///
/// # Errors
///
/// [`Error::BadTable`] for a table that holds no requests.
pub fn open_rows(table: &'static Table, now_ms: u64) -> Result<Select, Error> {
    let shape = shape(table)?;
    let query = Select::all(table).filter(shape.ends_at, Op::Gt, shape.clock.at(now_ms));
    Ok(match shape.on_close {
        OnClose::KeepIds => query.library_filter(shape.email, Op::IsNotNull),
        OnClose::DeleteRow => query,
    })
}

/// Erases the email and name of the open rows its filters match.
fn erase(table: &'static Table, shape: &Shape) -> Update {
    let update = Update::library(table)
        .set(shape.email, Value::Null)
        .library_filter(shape.email, Op::IsNotNull);
    match shape.name {
        Some(name) => update.set(name, Value::Null),
        None => update,
    }
}

/// Each key column with its value.
fn keyed(
    table: &'static Table,
    key: &[Value],
) -> Result<impl Iterator<Item = (&'static str, Value)>, Error> {
    if key.len() != table.key.len() {
        return Err(Error::BadQuery {
            message: format!(
                "`{}` has {} key columns, not {}",
                table.name,
                table.key.len(),
                key.len()
            ),
        });
    }
    Ok(table.key.iter().copied().zip(key.to_vec()))
}

fn shape(table: &Table) -> Result<Shape, Error> {
    Shape::of(table).ok_or_else(|| bad_table(table, "holds no requests or invitations"))
}

fn bad_table(table: &Table, message: &str) -> Error {
    Error::BadTable {
        table: table.name.to_owned(),
        message: message.to_owned(),
    }
}
