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

## Requests and invitations

An email or a name may sit in a database only on an open request or
invitation, and closing it erases them
([standards decision 0056](../../../standards/docs/decisions/0056-account-ids-not-emails.md),
[the PID rules](../../../standards/docs/account-ids.md)). Everywhere else a
person is an account ID. A migration with a column named like an email, a
mail address or a phone number in any other table is refused with
`PID-102`.

1. **Declare it.** `Column::asker` makes the table one of requests, and
   `Column::invitee` one of invitations:

   ```rust,ignore
   use product_db::requests::{Clock, OnClose};

   pub static REQUESTS: Table = Table {
       name: "access_requests",
       columns: &[
           Column::new("id", Kind::Text),
           Column::asker("sub"),
           Column::shared_email("email"),
           Column::shared_name("name"),
           Column::new("asked_at", Kind::Integer),
           Column::ends_at("ends_at", OnClose::KeepIds, Clock::Millis),
       ],
       key: &["id"],
       indexes: &[
           Index { name: "access_requests_by_sub", columns: &["sub"] },
           Index { name: "access_requests_by_end", columns: &["ends_at"] },
       ],
   };
   ```

   - `OnClose::KeepIds` erases the email and name and keeps the row. Its
     account ID is then the table's owner column, so
     [soft delete](#soft-delete) covers it: list the table with your owned
     ones. It needs both indexes above.
   - `OnClose::DeleteRow` deletes the row, for a product whose history
     already keeps the account ID. It needs neither index.
   - `Clock` is the unit the end date is kept in. Every time you pass in is
     unix milliseconds.
   - For an old column that is `NOT NULL`, write
     `Column { required: true, ..Column::shared_email("email") }`, which
     works with `DeleteRow` only.
2. **Open one.** `requests::open(row, now_ms, ends_at_ms)?` takes an
   `Insert` with everything but the end date, and refuses an end more than
   30 days ahead. A plain `Insert` on the table is refused. When the asker
   is in the key, `or_update` renews their request.
3. **List the open ones.** `requests::open_rows(&REQUESTS, now_ms)?` is a
   `Select` you can narrow further. No query can filter on the email or
   name. Show `asked_at` beside them, since either may have changed.
4. **Close it.** `requests::close(&REQUESTS, &[id.into()])?` is the one way
   for approved, declined and withdrawn. Put it in the same `db.write` as
   what the answer changes, such as the access given or an `outcome` column
   of your own.
5. **Accept an invitation.** Read the row, check that the account's
   **confirmed** email is the one on it, then
   `requests::accept(&INVITES, &[id.into()], sub, now_ms)?` puts the account
   ID on and erases the email. The check is yours: the library can't see the
   sign-in. It changes nothing on one that is closed or out of time.
6. **Close the ended ones.** Call `db.close_ended(&[&REQUESTS, &INVITES])`
   from the Worker's cron, at least daily. An ended row keeps its email
   until that runs.
7. **When an account's email changes**, write
   `requests::cancel(&[&REQUESTS], sub)?`, which deletes their open
   requests. `db.soft_delete` does it too for the request tables you give
   it, `DeleteRow` ones included, and undo never brings one back.

The check reads column names, not contents, so an email pasted into a note
isn't caught.

## Getting help

Ask in the project's Claude thread, or add an issue file to
[`product_db/issues/`](../../issues/).
