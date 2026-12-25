//! The clean-up the original ran before and after an upgrade
//! (`Gs_Repair_Nulls` in `Av4_Load.bas`).
//!
//! It filled empty text with `""` and empty numbers with 0, rounded
//! every money and percent value to two decimals, and removed product
//! rows with nothing in them.

use av4_core::Money;

use crate::legacy::Legacy;
use crate::table::Table;
use crate::value::{Kind, Value};

/// Runs the clean-up over every table. Returns how many money and
/// percent values the rounding changed.
pub fn run(legacy: &mut Legacy) -> usize {
    let rounded = legacy.tables_mut().map(fill_and_round).sum();
    remove_empty_products(legacy.table_mut("Products"));
    rounded
}

/// Fills what is empty and rounds money, in one table. Dates, long
/// text and fractions were left as they were.
fn fill_and_round(table: &mut Table) -> usize {
    let kinds: Vec<Kind> = table.columns.iter().map(|column| column.kind).collect();
    let mut rounded = 0;
    for row in &mut table.rows {
        for (value, kind) in row.iter_mut().zip(&kinds) {
            match (kind, &*value) {
                (Kind::Text, Value::Null) => *value = Value::Text(String::new()),
                (Kind::Int, Value::Null) => *value = Value::Int(0),
                (Kind::Money, Value::Null) => *value = Value::Money(0),
                (Kind::Money, Value::Money(raw)) => {
                    // Visual Basic's Round(value, 2): half goes to even.
                    let cents = Money::from_raw(*raw).round_cents().raw();
                    if cents != *raw {
                        rounded += 1;
                        *value = Value::Money(cents);
                    }
                }
                _ => {}
            }
        }
    }
    rounded
}

/// Removes products with no catalog number, and products with no
/// description, shade, size and page.
fn remove_empty_products(products: &mut Table) {
    let column = |name: &str| products.column(name);
    let catalog = column("Products Catalog Number");
    let rest = [
        column("Products Description"),
        column("Products Shade Color Fragrance"),
        column("Products Size"),
        column("Products Page"),
    ];
    let empty = |row: &[Value], index: Option<usize>| {
        index
            .and_then(|index| row.get(index))
            .is_none_or(|value| value.text().is_empty())
    };
    products
        .rows
        .retain(|row| !empty(row, catalog) && !rest.iter().all(|index| empty(row, *index)));
}
