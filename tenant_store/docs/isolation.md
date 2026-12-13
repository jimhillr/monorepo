# tenant_store: isolation

How tenant_store would work outside this repository, and what it shares
with other projects ([project isolation](../../standards/docs/project-isolation.md)).

## Moving out

tenant_store is one Rust crate. A copy of this folder needs:

1. **Tasks.** `mise.toml` includes `../standards/tasks/rust.toml`; copy
   that file into the new repo or inline its tasks.
2. **Workflows.** CI runs from the shared `pull-request-ci.yml`; a new repo
   needs one workflow that runs `mise run ci` on pull requests, and its own
   Dependabot entry for `/tenant_store`.
3. **Budgets.** The budget test reads
   `../standards/radar/limits.toml`; copy the two
   `d1_products_*` entries or drop the test.
4. **Users.** `chores tenant-export` uses the `export` module by path.

## Shared resources

tenant_store holds no account, key or database itself. It is how products
share one.

### Products database (`products-d1`)

#### Why it is shared

Every product keeps its runtime data in the one `jimhillr-products` D1
database, in tables keyed by tenant, so the account's ten free D1
databases aren't spent one per product (decision 0021). Each product's
Worker binds it as `DB`; this library is the only code that queries it,
and holds each tenant to its own rows and its daily budget.

#### Migration guide

For a product leaving the shared database (the product's own
`docs/isolation.md` lists its binding):

1. Create a D1 database for the product (free plan).
2. Export the shared database (`wrangler d1 export jimhillr-products
   --remote --output dump.sql`) and run `chores tenant-export <tenant>
   --dump dump.sql`.
3. Import the result into the new database (`wrangler d1 execute <new>
   --remote --file <tenant>.sql`).
4. Point the product Worker's `DB` binding at the new database and
   redeploy. No code changes: the tables and queries stay the same.
5. Delete the tenant's rows from the shared database.

Cost after separating: $0 (one more of the ten free D1 databases).
Verify: the product's evals pass and its management app shows the same
data.
