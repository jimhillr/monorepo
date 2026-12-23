# Contributing to product_db

## Getting started

Install the toolchain with mise (see the root AGENTS.md "Dev commands"):

```bash
cd product_db
mise install
```

## Build and test

```bash
mise run ci     # what CI runs: fmt, clippy (host and wasm32), build, tests
mise run test   # tests only
mise run fix    # format and apply safe clippy fixes
```

## Rules for this library

- **Every statement passes `check_statement`.** A new query shape is a new
  builder method whose output the check accepts unchanged; add it to
  `every_shape` in `src/tests/statement.rs`. Never loosen the check to let
  a shape through.
- **No raw SQL in the API.** `Statement` can only be built by the
  builders, and nothing takes a SQL string from a product.
- **Values are bound, names are checked.** Only plain names (lowercase
  letters, digits and `_`) from a `Table` are written into SQL.
- **The budget comes from `standards/radar/limits.toml`.** Change
  `ROWS_WRITTEN_PER_DAY` only with that file; only Jim raises a budget.
- **The host build has one dependency,** `sha2`, for the account-ID hash
  in deletion records. `worker` and `serde` come only with `d1`, on
  wasm32.
- **Owned tables never serve soft-deleted rows.** Only the library names
  `deleted_at`; a new query shape on an owned table gets a case in
  `every_select` in `src/tests/deletion.rs`.
