//! Moves stock out of the products and into Inventory, which layout 16
//! brought (`Gs_Set_Defaults_Inventory` in release 5.12.8).

use crate::legacy::Legacy;
use crate::value::Value;

/// What an inventory row takes from its product.
const FROM_PRODUCT: [(&str, &str); 6] = [
    ("Inventory Catalog Number", "Products Catalog Number"),
    ("Inventory Description", "Products Description"),
    (
        "Inventory Shade Color Fragrance",
        "Products Shade Color Fragrance",
    ),
    ("Inventory Size", "Products Size"),
    ("Inventory Price", "Products Last Price"),
    ("Inventory Qty", "Products Quanity On Hand"),
];

/// Gives every product with something on hand an inventory row, then
/// sets every product's stock on hand to 0. This ran before the
/// baseline update, so a campaign product and its baseline product each
/// get their own row. The clean-up after it fills the other columns.
pub fn from_stock_on_hand(legacy: &mut Legacy) {
    let products = legacy.table_mut("Products");
    let rows: Vec<Vec<(&str, Value)>> = products
        .rows
        .iter()
        .filter(|row| {
            products
                .value(row, "Products Quanity On Hand")
                .as_int()
                .is_some_and(|on_hand| on_hand > 0)
        })
        .map(|row| {
            FROM_PRODUCT
                .iter()
                .map(|(to, from)| (*to, products.value(row, from).clone()))
                .collect()
        })
        .collect();
    products.set_all("Products Quanity On Hand", &Value::Int(0));
    let inventory = legacy.table_mut("Inventory");
    for values in rows {
        let mut row = vec![Value::Null; inventory.columns.len()];
        for (name, value) in values {
            if let Some(index) = inventory.column(name) {
                row[index] = value;
            }
        }
        inventory.rows.push(row);
    }
}
