//! Gives every table the columns of layout 18.
//!
//! The original upgraded a table by making a new one with the current
//! columns and copying each row across, column by column, wherever the
//! old table had a column of the same name (`Gfi_Upgrade_*_Table` in
//! `Av4_Load.bas`). A column the old table lacked started out empty. A
//! table the old database lacked was made, empty.

use crate::columns::{TABLES, TableMap};
use crate::error::Error;
use crate::legacy::Legacy;
use crate::table::{Column, Table};
use crate::value::{Kind, Value, iso_date};

/// Rebuilds every table with exactly the columns of layout 18.
///
/// # Errors
///
/// Fails when a column holds a value that cannot be what the column of
/// that name now is.
pub fn all(legacy: &mut Legacy) -> Result<(), Error> {
    for map in TABLES {
        let old = std::mem::take(legacy.table_mut(map.legacy));
        *legacy.table_mut(map.legacy) = table(&old, map)?;
    }
    Ok(())
}

/// One table rebuilt with the mapped columns, in the map's order.
fn table(old: &Table, map: &'static TableMap) -> Result<Table, Error> {
    let sources: Vec<Option<usize>> = map
        .columns
        .iter()
        .map(|(name, _, _)| old.column(name))
        .collect();
    let mut rows = Vec::with_capacity(old.rows.len());
    for old_row in &old.rows {
        let mut row = Vec::with_capacity(map.columns.len());
        for ((name, _, kind), source) in map.columns.iter().zip(&sources) {
            let value = source
                .and_then(|index| old_row.get(index))
                .unwrap_or(&Value::Null);
            row.push(coerce(value, *kind).ok_or(Error::Column {
                table: map.legacy,
                column: name,
            })?);
        }
        rows.push(row);
    }
    Ok(Table {
        columns: map
            .columns
            .iter()
            .map(|(name, _, kind)| Column {
                name: (*name).to_owned(),
                kind: *kind,
            })
            .collect(),
        rows,
    })
}

/// A value as the kind its column now has, the way assigning it would
/// have converted it. `None` when it cannot be that kind.
pub(crate) fn coerce(value: &Value, kind: Kind) -> Option<Value> {
    if value.is_null() {
        return Some(Value::Null);
    }
    match kind {
        Kind::Int => value.as_int().map(Value::Int),
        Kind::Money => value.as_money().map(Value::Money),
        Kind::Real => real(value).map(Value::Real),
        Kind::Date => match value {
            Value::Date(_) => Some(value.clone()),
            _ => None,
        },
        Kind::Text | Kind::Memo => text(value).map(Value::Text),
        Kind::Other => None,
    }
}

/// A number as a float.
fn real(value: &Value) -> Option<f64> {
    #[allow(clippy::cast_precision_loss)]
    match value {
        Value::Real(number) => Some(*number),
        Value::Int(number) => Some(*number as f64),
        Value::Money(raw) => Some(*raw as f64 / 10_000.0),
        _ => None,
    }
}

/// A value as text.
fn text(value: &Value) -> Option<String> {
    match value {
        Value::Text(text) => Some(text.clone()),
        Value::Int(number) => Some(number.to_string()),
        Value::Real(number) => Some(number.to_string()),
        Value::Money(raw) => Some(av4_core::Money::from_raw(*raw).to_string()),
        Value::Date(days) => iso_date(*days),
        Value::Null | Value::Other => None,
    }
}
