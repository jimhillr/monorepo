//! A table of the original's database, held in memory: named columns
//! and rows of values. The upgrade steps work on these.

use crate::value::{Kind, Value};

/// One column of a table.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Column {
    /// The column's name in the original's database.
    pub name: String,
    /// What it holds.
    pub kind: Kind,
}

/// A table: its columns and every row, each row with one value per
/// column.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Table {
    /// The columns.
    pub columns: Vec<Column>,
    /// The rows, in the order they were in the file.
    pub rows: Vec<Vec<Value>>,
}

impl Table {
    /// An empty table with these columns.
    #[must_use]
    pub fn with_columns(columns: &[(&str, Kind)]) -> Self {
        Self {
            columns: columns
                .iter()
                .map(|(name, kind)| Column {
                    name: (*name).to_owned(),
                    kind: *kind,
                })
                .collect(),
            rows: Vec::new(),
        }
    }

    /// Where a column is, whatever its letter case. Jet names ignore
    /// case.
    #[must_use]
    pub fn column(&self, name: &str) -> Option<usize> {
        self.columns
            .iter()
            .position(|column| column.name.eq_ignore_ascii_case(name))
    }

    /// One value of one row, or nothing when the table has no such
    /// column.
    #[must_use]
    pub fn value<'table>(&'table self, row: &'table [Value], name: &str) -> &'table Value {
        self.column(name)
            .and_then(|index| row.get(index))
            .unwrap_or(&Value::Null)
    }

    /// Sets a column to one value in every row.
    pub fn set_all(&mut self, name: &str, value: &Value) {
        self.set_where(name, value, |_| true);
    }

    /// Sets a column to one value in the rows where it holds nothing.
    pub fn set_where_null(&mut self, name: &str, value: &Value) {
        self.set_where(name, value, Value::is_null);
    }

    /// Copies one column into another, row by row. Does nothing when the
    /// table lacks either.
    pub fn copy_column(&mut self, from: &str, to: &str) {
        let (Some(from), Some(to)) = (self.column(from), self.column(to)) else {
            return;
        };
        for row in &mut self.rows {
            row[to] = row[from].clone();
        }
    }

    /// Sets a column to one value in the rows whose current value
    /// passes a test. Does nothing when the table has no such column.
    fn set_where(&mut self, name: &str, value: &Value, test: impl Fn(&Value) -> bool) {
        let Some(index) = self.column(name) else {
            return;
        };
        for row in &mut self.rows {
            if let Some(slot) = row.get_mut(index)
                && test(slot)
            {
                *slot = value.clone();
            }
        }
    }
}
