# Contributing to tenant_store

## Getting started

Install the toolchain with mise (see the root AGENTS.md "Dev commands"):

```bash
cd tenant_store
mise install
```

## Build and test

```bash
mise run ci     # what CI runs: fmt, clippy (host and wasm32), build, tests
mise run test   # tests only
mise run fix    # format and apply safe clippy fixes
```

## Rules for this library

- **Every statement passes `check_scoped`.** A new query shape is a new
  builder method whose output the checker accepts unchanged; add it to
  `every_shape` in `src/tests/scope.rs`. Never loosen the checker to let a
  shape through.
- **No raw SQL in the API.** `Statement` has no public constructor, and
  nothing takes a SQL string from a product.
- **Values are bound, names are checked.** Only plain names (lowercase
  letters, digits and `_`) from a `Table` are written into SQL.
- **Budgets come from `standards/radar/limits.toml`.** Change the
  constants in `src/budget.rs` only with that file; only Jim raises a
  budget.
- **The host build has no dependencies.** `chores` uses the export filter,
  and Workers stay small; `worker` and `serde` come only with `d1`, on wasm32.
