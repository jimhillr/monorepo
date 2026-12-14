# product_db: user guide

## Who it's for

Developers of our products' Workers that keep runtime data people write
(feedback, support requests, access requests) in the product's own D1
database. People who use the products never see it; they see their app and
its management app.

## Getting started

Add the crate by path, with `d1`, to the Worker's `Cargo.toml`:

```toml
product_db = { path = "../../product_db", features = ["d1"] }
```

Bind the product's own database as `DB` in its `wrangler.toml` (see the
[README](../../README.md#in-a-worker)), declare the tables, and commit
their migration:

```rust,ignore
use product_db::{Column, Index, Kind, Table};

pub static FEEDBACK: Table = Table {
    name: "feedback",
    columns: &[
        Column::new("id", Kind::Text),
        Column::new("topic", Kind::Text),
        Column::optional("note", Kind::Text),
        Column::new("created_at", Kind::Integer),
    ],
    key: &["id"],
    indexes: &[Index { name: "feedback_by_time", columns: &["created_at"] }],
};
```

Write `product_db::migration(&[&FEEDBACK])` to a file in the Worker's
`migrations/` folder, and add a test that compares the two so it stays
current.

## How to ...

- **Open the database.** `let db = ProductDb::open(&env)?;`
- **Read rows.** `db.all::<Row>(&Select::all(&FEEDBACK).filter("topic",
  Op::Eq, topic).order_by("created_at", Order::Desc).limit(50)).await?`,
  or `first` for one row and `.count()` for `n`.
- **Write.** `db.write(&[Insert::row(&FEEDBACK).value("id", id)
  .value("topic", topic).into()]).await?` runs every change in the slice as
  one transaction. `or_update(&["note"])` makes an insert an upsert;
  `Update::rows` and `Delete::rows` take the same filters as `Select`.
- **Handle the budget.** A write past the product's daily rows returns
  `Error::OverBudget` and keeps nothing; answer the person politely (a 503
  that says to try tomorrow) and never retry. `written_today()` says how
  much is used.

## Getting help

Ask in the project's Claude thread, or add an issue file to
[`product_db/issues/`](../../issues/).
