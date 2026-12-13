# chores: isolation

How chores would work outside this repository, and what it shares with
other projects ([project isolation](../../standards/docs/project-isolation.md)).

## Moving out

chores is a dev-plane admin CLI for this repository; it has no use outside
it. It depends by path on `design_system/favicon`, `auth_sdk/authz` and
`tenant_store`, which a copy would vendor or take by git.

## Shared resources

### Products database (`products-d1`)

#### Why it is shared

`chores tenant-export` reads a dump of the shared `jimhillr-products` D1
database, made by `wrangler d1 export`, and writes one product's tables
and rows (decision 0021). chores never connects to the database and holds
no binding or token for it; it only reads the file it is given.

#### Migration guide

Nothing moves with chores: a product leaving the shared database follows
the guide in [tenant_store's isolation guide](../../tenant_store/docs/isolation.md),
which uses this command once. If the database is retired, delete
`src/tenant_export.rs` and its subcommand.

Cost after separating: $0.
