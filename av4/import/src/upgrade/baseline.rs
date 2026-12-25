//! Brings the baseline products up to date from the campaign products
//! marked for it, the last thing the original's upgrade did
//! (`Update_Product_Baseline` in `Av4_Load.bas`).
//!
//! A baseline product is the row with campaign year 0 and campaign 0
//! for a catalog number.

use std::collections::BTreeMap;

use crate::table::Table;
use crate::value::Value;

/// Where the product columns are.
struct Columns {
    year: usize,
    campaign: usize,
    catalog: usize,
    on_hand: usize,
    last_price: usize,
    regular_price: usize,
    delete_flag: usize,
    update: usize,
    /// Description, shade, size, both taxes and the earnings flag: what
    /// a baseline product with nothing on hand takes from the campaign
    /// product.
    described: [usize; 6],
    page: usize,
}

impl Columns {
    fn of(products: &Table) -> Option<Self> {
        let at = |name: &str| products.column(name);
        Some(Self {
            year: at("Products Campaign Year")?,
            campaign: at("Products Campaign Number")?,
            catalog: at("Products Catalog Number")?,
            on_hand: at("Products Quanity On Hand")?,
            last_price: at("Products Last Price")?,
            regular_price: at("Products Reg Price")?,
            delete_flag: at("Products Delete Flag")?,
            update: at("Products Baseline Update")?,
            described: [
                at("Products Description")?,
                at("Products Shade Color Fragrance")?,
                at("Products Size")?,
                at("Products Tax1")?,
                at("Products Tax2")?,
                at("Products Earnings Flag")?,
            ],
            page: at("Products Page")?,
        })
    }
}

/// A catalog number as the original's database compared it: letter
/// case does not matter.
fn catalog_key(value: &Value) -> String {
    value.text().to_uppercase()
}

/// Runs the baseline update over the Products table.
pub fn update(products: &mut Table) {
    let Some(columns) = Columns::of(products) else {
        return;
    };
    let whole = |row: &[Value], index: usize| row[index].as_int().unwrap_or(0);
    // The rows of each catalog number, and which of them is the
    // baseline.
    let mut by_catalog: BTreeMap<String, Vec<usize>> = BTreeMap::new();
    let mut baseline: BTreeMap<String, usize> = BTreeMap::new();
    for (index, row) in products.rows.iter().enumerate() {
        let key = catalog_key(&row[columns.catalog]);
        by_catalog.entry(key.clone()).or_default().push(index);
        if whole(row, columns.year) == 0 && whole(row, columns.campaign) == 0 {
            baseline.entry(key).or_insert(index);
        }
    }
    // Campaign products marked for the update, oldest campaign first,
    // so the newest campaign has the last word.
    let mut marked: Vec<usize> = (0..products.rows.len())
        .filter(|index| {
            let row = &products.rows[*index];
            whole(row, columns.year) > 0
                && whole(row, columns.campaign) > 0
                && row[columns.update].text().eq_ignore_ascii_case("Y")
        })
        .collect();
    marked.sort_by_key(|index| {
        let row = &products.rows[*index];
        (whole(row, columns.year), whole(row, columns.campaign))
    });
    for source in marked {
        let product = products.rows[source].clone();
        let key = catalog_key(&product[columns.catalog]);
        let price = product[columns.regular_price].clone();
        let target = if let Some(existing) = baseline.get(&key) {
            // Only a price that is not zero replaces the baseline's.
            if price.as_money().unwrap_or(0) != 0 {
                products.rows[*existing][columns.last_price] = price.clone();
                products.rows[*existing][columns.regular_price] = price;
            }
            *existing
        } else {
            let mut row = vec![Value::Null; products.columns.len()];
            row[columns.year] = Value::Int(0);
            row[columns.campaign] = Value::Int(0);
            row[columns.catalog] = product[columns.catalog].clone();
            row[columns.page] = product[columns.page].clone();
            for index in columns.described {
                row[index] = product[index].clone();
            }
            row[columns.on_hand] = Value::Int(0);
            row[columns.last_price] = price.clone();
            row[columns.regular_price] = price;
            row[columns.delete_flag] = Value::Int(0);
            row[columns.update] = Value::Text("N".to_owned());
            products.rows.push(row);
            let added = products.rows.len() - 1;
            baseline.insert(key.clone(), added);
            by_catalog.entry(key.clone()).or_default().push(added);
            added
        };
        // Everything on hand for the catalog number moves to the
        // baseline.
        let rows = by_catalog.get(&key).map_or(&[][..], Vec::as_slice);
        let on_hand: i64 = rows
            .iter()
            .map(|index| whole(&products.rows[*index], columns.on_hand))
            .sum();
        if on_hand > 0 {
            for index in rows {
                products.rows[*index][columns.on_hand] = Value::Int(0);
            }
            products.rows[target][columns.on_hand] = Value::Int(on_hand);
        }
        if whole(&products.rows[target], columns.on_hand) == 0 {
            for index in columns.described {
                products.rows[target][index] = product[index].clone();
            }
        }
    }
    products.set_all("Products Baseline Update", &Value::Text("N".to_owned()));
}
