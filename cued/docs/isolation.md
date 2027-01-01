# cued: isolation

How Cued would work outside this repository, and what it shares
with other projects
([project isolation](../../standards/docs/project-isolation.md)).

## Moving out

Cued is a Rust workspace with docs and a starter watchlist in TOML
files. A copy of this folder needs:

1. **Tasks.** The `mise.toml` files include `rust.toml`, `dioxus-web.toml`
   and `cloudflare-worker-assets.toml` from `../standards/tasks/`. Copy those
   files into the new repo (or inline their tasks).
2. **Libraries.** The crates it uses by path: `auth_sdk` with its
   `account`, `access_ui` and `token_check`, `feedback`, `design_system` (its Dioxus and privacy crates),
   `product_db` and, at build time, `jimhillr/model`.
3. **Workflows.** None run anything for it yet beyond the shared
   `pull-request-ci.yml`, which calls `mise run ci`.

Nothing else in this repo depends on it.

## Shared resources

The Worker and its database are deployed with no public address, so nobody
uses these yet.

### Cloudflare account (`cloudflare-account`)

#### Why it is shared

Every project's Workers run in one Cloudflare account, so there is one deploy
token to rotate and one set of budgets to guard. Cued has one Worker
and its own D1 database, whose names are in [resources/](resources/).

#### Migration guide

1. Export the database (`wrangler d1 export`) and import it in the new
   account.
2. Deploy `worker/` there with the new database's ID, and move the address to
   it.
3. Delete the old Worker and database.

### Auth0 tenant (`auth0-tenant`)

#### Why it is shared

People sign in with the one jimhillr account. Cued has no application or API
in the tenant until it goes live ([to-do](../issues/mvp-go-live.md)).
Deleting an account is one act for every app, so Cued asks the shared account
service (`auth_sdk/account_worker`) over a service binding.

#### Migration guide

1. Make a tenant with a Single Page Application and an API, and put its
   domain in `worker/wrangler.toml`, `web/src/session.rs` and the two
   policies (`web/src/main.rs`, `web/public/_headers`).
2. Rows are keyed by account ID, so either move the users with their IDs or
   rewrite `account_id` from a map of old to new.
3. Run a copy of `auth_sdk/account_worker` with Cued in its `PRODUCTS`, and
   bind `ACCOUNT` in `worker/wrangler.toml` to it.

### jimhillr.com zone (`jimhillr-com-zone`)

#### Why it is shared

Cued will answer at a name under `jimhillr.com`, and its mail addresses are
there.

#### Migration guide

1. Write the new address and mail domain in [product.toml](product.toml); the
   app and the Worker read them from it.
2. Redirect the old name to the new one.
