//! One row: which of its bytes belong to which column.
//!
//! A row starts with how many columns it has, then the fixed-length
//! columns, then the variable-length ones. It ends, read backwards, with
//! a mask of which columns hold a value, the count of variable-length
//! columns and where each of those starts.

use super::Error;
use super::page::{slice, u16_at};
use super::tdef::{Column, TableDef};

/// The Jet type code of a Yes/No column, whose value is its mask bit.
const YES_NO: u8 = 0x01;

/// What a row holds for one column.
pub enum Field<'row> {
    /// Nothing.
    Null,
    /// A Yes/No value.
    YesNo(bool),
    /// The stored bytes.
    Bytes(&'row [u8]),
}

/// Splits a row into one field per column of the table.
pub fn fields<'row>(row: &'row [u8], def: &TableDef) -> Result<Vec<Field<'row>>, Error> {
    let columns_in_row = usize::from(u16_at(row, 0)?);
    let mask_at = row
        .len()
        .checked_sub(columns_in_row.div_ceil(8))
        .ok_or(Error::Damaged)?;
    let mask = slice(row, mask_at, row.len())?;
    let var_starts = var_starts(row, mask_at, def)?;
    let fixed_end = var_starts.first().copied().unwrap_or(mask_at);

    def.columns
        .iter()
        .map(|column| {
            let present = column.number < columns_in_row
                && mask
                    .get(column.number / 8)
                    .is_some_and(|byte| byte >> (column.number % 8) & 1 == 1);
            if column.kind == YES_NO {
                return Ok(Field::YesNo(present));
            }
            if !present {
                return Ok(Field::Null);
            }
            if column.fixed {
                fixed(row, column, fixed_end)
            } else {
                variable(row, column, &var_starts)
            }
        })
        .collect()
}

/// Where each variable-length column starts, with one more entry for
/// where the last one ends. Empty for a table with none.
fn var_starts(row: &[u8], mask_at: usize, def: &TableDef) -> Result<Vec<usize>, Error> {
    if !def.has_var_columns {
        return Ok(Vec::new());
    }
    let count_at = mask_at.checked_sub(2).ok_or(Error::Damaged)?;
    let count = usize::from(u16_at(row, count_at)?);
    (0..=count)
        .map(|index| {
            let at = count_at
                .checked_sub(2 * (index + 1))
                .ok_or(Error::Damaged)?;
            Ok(usize::from(u16_at(row, at)?))
        })
        .collect()
}

/// A fixed-length column's bytes. A row written before the column was
/// added does not reach it, and reads as nothing.
fn fixed<'row>(row: &'row [u8], column: &Column, fixed_end: usize) -> Result<Field<'row>, Error> {
    let start = 2 + column.fixed_offset;
    let end = start + column.length;
    if end > fixed_end {
        return Ok(Field::Null);
    }
    Ok(Field::Bytes(slice(row, start, end)?))
}

/// A variable-length column's bytes.
fn variable<'row>(
    row: &'row [u8],
    column: &Column,
    var_starts: &[usize],
) -> Result<Field<'row>, Error> {
    let (Some(&start), Some(&end)) = (
        var_starts.get(column.var_index),
        var_starts.get(column.var_index + 1),
    ) else {
        return Ok(Field::Null);
    };
    Ok(Field::Bytes(slice(row, start, end)?))
}
