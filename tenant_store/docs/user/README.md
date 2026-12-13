# tenant_store: user guide

## Who it's for

Developers of our products' Workers that keep runtime data people write
(feedback, support requests, access requests) in the shared
`jimhillr-products` D1 database. People who use the products never see
it; they see their app and its management app.

## Getting started

Add the crate by path, with `d1`, to the Worker's `Cargo.toml`:

```toml
tenant_store = { path = "../../tenant_store", features = ["d1"] }
```

Set `TENANT` and bind `DB` to `jimhillr-products` in its `wrangler.toml`
(see the [README](../../README.md#in-a-worker)), declare the tables, and
commit their migration:

```rust,ignore
use tenant_store::{Column, Index, Kind, Table};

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

Write `tenant_store::migration(&[&FEEDBACK])` to a file in the Worker's
`migrations/` folder (a test that compares the two keeps it current).
Table names are shared by every tenant, so a table one product already
made is the same table for the next.

## How to ...

- **Open the store.** `let store = TenantStore::open(&env)?;`
- **Read rows.** `store.all::<Row>(&Select::all(&FEEDBACK).filter("topic",
  Op::Eq, topic).order_by("created_at", Order::Desc).limit(50)).await?`,
  or `first` for one row and `.count()` for `n`.
- **Write.** `store.write(&[Insert::row(&FEEDBACK).value("id", id)
  .value("topic", topic).into()]).await?` runs every change in the slice as
  one transaction. `or_update(&["note"])` makes an insert an upsert;
  `Update::rows` and `Delete::rows` take the same filters as `Select`.
- **Handle the budget.** A write past the tenant's daily rows returns
  `Error::OverBudget` and keeps nothing; answer the person politely (a 503
  that says to try tomorrow) and never retry. `written_today()` says how
  much is used.
- **Move a product out.** Export the database with `wrangler d1 export
  jimhillr-products --remote --output dump.sql`, run `chores tenant-export
  <tenant> --dump dump.sql`, import the result into the product's own
  database, and point its `DB` binding there. No code changes.

## Getting help

Ask in the project's Claude thread, or add an issue file to
[`tenant_store/issues/`](../../issues/).
