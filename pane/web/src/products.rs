//! Today's Products strip (standards decision 0055 item 8): a row for each
//! product with something waiting for its admin, how many of what, and a
//! link to that product's Inbox. Counts and dates only: nothing is read or
//! answered in pane.

use dioxus::prelude::*;
use pane_model::products::{PRODUCTS_URL, Row};

async fn load() -> Result<Vec<Row>, String> {
    let response = gloo_net::http::Request::get(PRODUCTS_URL)
        .send()
        .await
        .map_err(|e| e.to_string())?;
    if response.status() != 200 {
        return Err(format!("{PRODUCTS_URL} returned {}", response.status()));
    }
    let text = response.text().await.map_err(|e| e.to_string())?;
    serde_json::from_str(&text).map_err(|e| e.to_string())
}

/// The strip, as a group on Today.
#[component]
pub fn Products() -> Element {
    let loaded = use_resource(load);
    let state = loaded.read().clone();
    rsx! {
        section { class: "group", "data-testid": "today-products",
            h2 { "Products" }
            match state {
                None => rsx! { p { class: "muted", "Asking each product…" } },
                Some(Err(e)) => rsx! {
                    p { class: "muted", "Couldn't ask the products: {e}" }
                },
                Some(Ok(rows)) if !rows.iter().any(Row::listed) => rsx! {
                    p { "No product needs you." }
                },
                Some(Ok(rows)) => rsx! {
                    ul { class: "rows",
                        for row in rows.into_iter().filter(Row::listed) {
                            ProductRow { key: "{row.name}", row }
                        }
                    }
                },
            }
        }
    }
}

#[component]
fn ProductRow(row: Row) -> Element {
    let needs = if row.answered {
        row.needs.join(", ")
    } else {
        "Couldn't ask it what waits".to_owned()
    };
    let (due_class, due_word) = if row.late {
        ("badge health-red", "Late, due")
    } else {
        ("badge", "Oldest due")
    };
    rsx! {
        li { class: "product-row",
            div {
                span { class: "row-title", "{row.name}" }
                p { class: "row-text", "{needs}" }
            }
            if let Some(due) = row.oldest_due {
                span { class: due_class, "{due_word} {due}" }
            }
            a { class: "product-open", href: "{row.admin_url}", "Open {row.name} admin" }
        }
    }
}
