//! Gives every customer a helper percent for every earnings type, as
//! layout 9 began to keep them (`Gs_Set_Defaults_HelperPercents` in
//! `Av4_Load.bas`).

use std::collections::BTreeSet;

use crate::legacy::Legacy;
use crate::value::Value;

/// Adds a row for each customer and earnings type, holding the
/// customer's one helper percent. A pair that already has a row keeps
/// it.
pub fn percents_from_customers(legacy: &mut Legacy) {
    let codes: Vec<Value> = legacy.table("Earnings").map_or_else(Vec::new, |earnings| {
        earnings
            .rows
            .iter()
            .map(|row| earnings.value(row, "Earnings Type Code").clone())
            .collect()
    });
    let customers: Vec<(Value, Value)> =
        legacy
            .table("Customers")
            .map_or_else(Vec::new, |customers| {
                customers
                    .rows
                    .iter()
                    .map(|row| {
                        (
                            customers.value(row, "Customers Number").clone(),
                            customers
                                .value(row, "Customers Business Helper Percent")
                                .clone(),
                        )
                    })
                    .collect()
            });
    let percents = legacy.table_mut("HelperPercents");
    let (Some(number), Some(code), Some(percent)) = (
        percents.column("HelperPercents Customer Number"),
        percents.column("HelperPercents Earnings Type Code"),
        percents.column("HelperPercents Earnings Percent"),
    ) else {
        return;
    };
    let key = |customer: &Value, code: &Value| {
        (
            customer.as_int().unwrap_or(0),
            code.text().to_ascii_uppercase(),
        )
    };
    let mut seen: BTreeSet<(i64, String)> = percents
        .rows
        .iter()
        .map(|row| key(&row[number], &row[code]))
        .collect();
    let width = percents.columns.len();
    for (customer, helper_percent) in &customers {
        for type_code in &codes {
            if !seen.insert(key(customer, type_code)) {
                continue;
            }
            let mut row = vec![Value::Null; width];
            row[number] = customer.clone();
            row[code] = type_code.clone();
            row[percent] = helper_percent.clone();
            percents.rows.push(row);
        }
    }
}
