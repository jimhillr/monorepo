# tenant_store

The shared-plane library every product's Worker uses for its runtime data
in the shared `jimhillr-products` D1 database
([decision 0021](../standards/docs/decisions/0021-tenant-scoped-product-data.md),
[user feedback plan](../standards/docs/plans/2026-11-user-feedback.md#data-where-product-data-lives)).
Plane `shared`, kind `library`.

D1 has no row-level security, so this library is the boundary between
products (FDBK-011):

- **Tables keyed by tenant.** A product declares each table as a
  `static Table`; `tenant_store::migration` makes it with `tenant TEXT NOT
  NULL` first in its primary key and in every index.
- **No raw SQL.** Products build queries with `Select`, `Insert` (with
  `or_update` for upserts), `Update` and `Delete`. Column names are checked
  against the table and every value is a bound parameter.
- **Every statement is scoped.** `Scope` binds the tenant as `?1`, and
  `check_scoped` refuses any statement that isn't one `SELECT`, `INSERT`,
  `UPDATE` or `DELETE` on one table limited by `tenant = ?1` (no `OR`, no
  subqueries, no joins, no literals). `TenantStore` runs it again before
  each query leaves the Worker, and the tests run it over every shape the
  builders make.
- **Daily budget.** Each write is one D1 batch that starts by charging its
  rows to the tenant's row in `tenant_usage`; a `CHECK` refuses a charge
  past the budget (`d1_products_rows_written_per_day` in
  [limits.toml](../standards/radar/limits.toml), 10,000 rows), and D1 rolls
  back the whole batch.
- **Moving out.** `chores tenant-export <tenant> --dump <file>` picks the
  tenant's tables and rows out of a `wrangler d1 export` dump, as SQL that
  builds them in a new database.

## In a Worker

Turn on the `d1` feature and give the Worker the database and its tenant
in `wrangler.toml`:

```toml
[vars]
TENANT = "blue_eel"

[[d1_databases]]
binding = "DB"
database_name = "jimhillr-products"
```

`TenantStore::open(&env)` reads both; the tenant never comes from a
request. Details and examples are in the [user guide](docs/user/README.md).

## Develop

```bash
mise run ci     # fmt, clippy (host and wasm32, with and without d1), build, tests
mise run test   # tests only
```

The tests run every statement in SQLite (`rusqlite`, bundled), the engine
D1 runs, including the budget's rollback and the export's round trip.

## Not here

- The database itself: the shared deploy creates `jimhillr-products` and
  applies each Worker's migrations (Blue Eel management phase 3c).
- Reporting each tenant's use and storage, and a workflow that runs the
  export: [issues/](issues/).
