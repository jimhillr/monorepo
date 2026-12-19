# product_db: isolation

How product_db would work outside this repository, and what it shares with
other projects ([project isolation](../../standards/docs/project-isolation.md)).

## Moving out

product_db is one Rust crate. A copy of this folder needs:

1. **Tasks.** `mise.toml` includes `../standards/tasks/rust.toml`; copy
   that file into the new repo or inline its tasks.
2. **Workflows.** CI runs from the shared `pull-request-ci.yml`; a new repo
   needs one workflow that runs `mise run ci` on pull requests, and its own
   Dependabot entry for `/product_db`.
3. **Budget.** The budget test reads `../standards/radar/limits.toml`;
   copy the `d1_product_rows_written_per_day` entry or drop the test.

## Shared resources

None. product_db holds no account, key or database: each product's own
database belongs to that product, which lists it in its own isolation
guide.
