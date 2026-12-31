# product_db

The shared-plane library every product's Worker uses for its runtime data
in **its own** D1 database
([decision 0021](../standards/docs/decisions/0021-tenant-scoped-product-data.md),
amended 2026-12-13: one database per product, no product ever shares a
table). Plane `shared`, kind `library`.

Each product's Worker binds only its own database, so the binding is the
isolation between products. This library keeps what runs inside it safe
and inside the free plan:

- **Declared tables.** A product declares each table as a `static Table`
  and commits the SQL from `product_db::migration` as a D1 migration.
- **No raw SQL.** Products build queries with `Select`, `Insert` (with
  `or_update` for upserts and `or_add` for counters), `Update` and
  `Delete`. Column names are checked against the table and every value is
  a bound parameter. `any_of` reads every row on a list in one query, up
  to `MAX_ANY_OF` (90) values, because D1 binds at most
  [100 parameters a query](https://developers.cloudflare.com/d1/platform/limits/).
  `check_statement` refuses anything but one plain statement on one table
  (no `OR`, subqueries, joins, unions, `PRAGMA`, `ATTACH` or literals), and
  `ProductDb` runs it again before each query leaves the Worker.
- **Daily budget.** D1's free 100,000 rows written a day are counted over
  the whole account. Each write is one D1 batch that first charges its
  rows to today's row in `product_db_usage`; a `CHECK` refuses a charge
  past the budget (`d1_product_rows_written_per_day` in
  [limits.toml](../standards/radar/limits.toml), 10,000 rows), and D1
  rolls back the whole batch.
- **Soft delete** ([risk decision 0004](../risk/docs/decisions/0004-self-serve-data-deletion.md),
  PRIV-301 to PRIV-303). A table that marks its account-ID column with
  `Column::owner` gets a `deleted_at` column. Once that person deletes,
  every `Select` leaves their rows out; **Keep my account** brings them
  back within 90 days; a daily `sweep` then erases them in bounded
  batches and keeps only a deletion record (a random ID, a SHA-256 of the
  account ID and the dates).

- **Requests and invitations**
  ([standards decision 0056](../standards/docs/decisions/0056-account-ids-not-emails.md)).
  An email or name is kept only on an open request or invitation, for at
  most 30 days, and closing it for any reason erases both in one write. No
  query can filter on them, and a column named like an email or phone
  number in any other table is refused (`src/contact.rs` lists Blue Eel's
  older ones, until it has moved off them).

- **Scopes.** A `Scope` pins one column the table doesn't declare, such
  as personas' `sample` column (auth_sdk decision 0007), on a list of
  tables: every select, update and delete on them filters on it and every
  insert sets it, and an upsert never overwrites a row of the other side.

## In a Worker

Turn on the `d1` feature and bind the product's own database as `DB` in
`wrangler.toml`, named `jimhillr-<product>`:

```toml
[[d1_databases]]
binding = "DB"
database_name = "jimhillr-blue-eel"
```

`ProductDb::open(&env)` uses it. Details and examples are in the
[user guide](docs/user/README.md).

## Develop

```bash
mise run ci     # fmt, clippy (host and wasm32, with and without d1), build, tests
mise run test   # tests only
```

The tests run every statement in SQLite (`rusqlite`, bundled), the engine
D1 runs, including the budget's rollback.

## Not here

- The databases: the shared `cloudflare-worker-assets` deploy finds or
  creates a Worker's database and applies its migrations.
- A weekly report of each product's writes: [issues/](issues/).
