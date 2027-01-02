//! What the original did to products as layouts went by
//! (`Gs_Set_Defaults_Products` in `Av4_Load.bas`).

use std::collections::BTreeSet;

use crate::Answers;
use crate::report::Note;
use crate::table::Table;
use crate::value::Value;

/// Leaves out a product whose campaign and catalog number an earlier
/// row already has, as the original's copy of the Products table did:
/// the second row failed to save and the copy went on
/// (`Gfi_Upgrade_Products_Table`). Letter case does not tell two
/// catalog numbers apart. Returns how many rows were left out.
pub fn copy(products: &mut Table) -> usize {
    let (Some(year), Some(campaign), Some(catalog)) = (
        products.column("Products Campaign Year"),
        products.column("Products Campaign Number"),
        products.column("Products Catalog Number"),
    ) else {
        return 0;
    };
    let before = products.rows.len();
    let mut seen = BTreeSet::new();
    products.rows.retain(|row| {
        seen.insert((
            row[year].as_int().unwrap_or(0),
            row[campaign].as_int().unwrap_or(0),
            row[catalog].text().to_uppercase(),
        ))
    });
    before - products.rows.len()
}

/// Applies each step the database's old layout had not had yet, and
/// adds what the original told the person.
pub fn defaults(products: &mut Table, before: i64, answers: &Answers, notes: &mut Vec<Note>) {
    if before < 4 {
        products.set_all("Products Baseline Update", &Value::Text("N".to_owned()));
    }
    if before < 6 {
        baseline_prices(products, answers.zero_baseline_prices);
        notes.push(if answers.zero_baseline_prices {
            Note::BaselinePricesZeroed
        } else {
            Note::BaselinePricesKept
        });
    }
    if before < 16 {
        products.set_all("Products Notes", &Value::Text(String::new()));
        products.set_all("Products Special Price", &Value::Money(0));
    }
}

/// Layout 6 added the regular price. The original asked whether the
/// baseline products (campaign year 0, campaign 0) should start at
/// zero or at the price on file.
fn baseline_prices(products: &mut Table, zero: bool) {
    let (Some(year), Some(campaign), Some(last), Some(regular)) = (
        products.column("Products Campaign Year"),
        products.column("Products Campaign Number"),
        products.column("Products Last Price"),
        products.column("Products Reg Price"),
    ) else {
        return;
    };
    for row in &mut products.rows {
        if row[year].as_int() != Some(0) || row[campaign].as_int() != Some(0) {
            continue;
        }
        if zero {
            row[last] = Value::Money(0);
            row[regular] = Value::Money(0);
        } else {
            row[regular] = row[last].clone();
        }
    }
}
