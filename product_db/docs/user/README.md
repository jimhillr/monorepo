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
- **Read the rows on a list.** `Select::all(&FEEDBACK).any_of("id", ids)`
  is one query for up to `MAX_ANY_OF` (90) values; ask in lots for more.
  Never loop over rows with a query each: D1 allows 1,000 queries a
  request, and each one waits for the last.
- **Write.** `db.write(&[Insert::row(&FEEDBACK).value("id", id)
  .value("topic", topic).into()]).await?` runs every change in the slice as
  one transaction. `or_update(&["note"])` makes an insert an upsert, and
  `or_add(&["seen"])` a counter that adds to the row it finds;
  `Update::rows` and `Delete::rows` take the same filters as `Select`.
- **Handle the budget.** A write past the product's daily rows returns
  `Error::OverBudget` and keeps nothing; answer the person politely (a 503
  that says to try tomorrow) and never retry. `written_today()` says how
  much is used.

## Soft delete

Every product with people's data uses this for **Delete my account**
([risk decision 0004](../../../risk/docs/decisions/0004-self-serve-data-deletion.md),
PRIV-301 to PRIV-303), so no product writes its own deletes.

1. **Mark the owner.** Declare the column holding the person's account
   ID (their Auth0 `sub`) with `Column::owner("sub", Kind::Text)`. It
   must lead the key or an index, so a delete doesn't read the whole
   table. `migration` adds a `deleted_at` column and the
   `product_db_deletions` records. For a table that already exists, also
   commit `product_db::add_soft_delete(&TABLE)` once, as its own
   migration.
2. **Delete.** `db.soft_delete(&OWNED, sub, &random_id, Erase::AfterUndoWindow)`
   hides every row the person owns in the `OWNED` tables at once and
   records the request; `Erase::Now` is for **Erase now instead** and
   children's profiles. `random_id` is a fresh random ID (for example from
   `crypto.randomUUID()`); never pass the account ID.
3. **Nothing is served.** Every `Select` on an owned table leaves deleted
   owners out. Only the sweep, **Keep my account** and a restore use
   `.including_deleted()`.
4. **Undo.** At sign-in, `db.pending(sub)` says whether the person has a
   waiting delete; if so, show only **Keep my account**, which calls
   `db.undo(&OWNED, sub)`, and **Erase now instead**, which calls
   `db.erase_now(sub)`.
5. **Sweep daily.** From the Worker's daily cron, call
   `db.sweep(&OWNED, 50)`. It erases due owners one batch each (every row
   they own, then strips the account ID from the record) and stops while
   half the day's budget is still free; the rest go tomorrow.

What's left after a sweep is the record: its random ID, a SHA-256 of the
account ID (`deletion::owner_hash`, so a restore can find and erase the
rows again), and the requested, due and erased times.

## Getting help

Ask in the project's Claude thread, or add an issue file to
[`product_db/issues/`](../../issues/).
