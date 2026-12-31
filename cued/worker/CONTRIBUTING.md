# Contributing to cued/worker

## Getting Started

```bash
cd cued/worker
mise install
mise run test   # the whole API on SQLite, in a second
mise run ci     # also clippy for wasm, and tests/e2e.rs under wrangler dev
mise run dev    # builds ../web and serves Cued at http://127.0.0.1:8787
```

`mise run dev` runs [`examples/local.rs`](examples/local.rs): the real Worker
with an empty local database, a stand-in tenant and the title sources'
recorded answers, so nothing leaves your machine. It knows the titles in
[`../catalog/tests/data/`](../catalog/tests/data/README.md) and no others.
The real sign-in page doesn't know a local build; the browser tests play it
([`../web/tests/sign-in.ts`](../web/tests/sign-in.ts)).

## Changing a table

Change `src/tables.rs` and `migrations/0001_cued.sql` together; a test
compares them. Once Cued is live, a change needs its own new migration
([product_db's guide](../../product_db/docs/user/README.md)). A table about a
person goes in `OWNED`, so it is deleted with their account.

Every query about a person filters on `account_id`. Log no account, token or
search words: `tests/e2e.rs` reads the log.
