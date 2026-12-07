# pane: isolation

How pane would work outside this repository, and what it shares with other
projects ([project isolation](../../standards/docs/project-isolation.md)).

## Moving out

pane is a Dioxus web app (`web/`, `model/`, `snapshot/`) served by one Rust
Worker (`cloudflare/`). A copy of this folder needs:

1. **Tasks.** `mise.toml` files include `../standards/tasks/rust.toml` and
   `../../standards/tasks/cloudflare-worker-assets.toml`. Copy those files
   (or inline their tasks), and copy `standards/scripts/free-tiers.sh`,
   which `deploy` and `deploy:prepare` run first.
2. **Workflows.** CI and deploys run from the shared
   `.github/workflows/pull-request-ci.yml` and `push-main.yml`; a new repo
   needs one workflow that runs `mise run ci` on pull requests and
   `mise run deploy` in `cloudflare/` on `main`.
3. **The repo it shows.** pane's snapshot reads this monorepo's issues,
   plans and standards at build time. Moved alone, it shows nothing until
   it is pointed at another repo with the same file layout.
4. **Secrets and Access.** `CLOUDFLARE_API_TOKEN` and `CLOUDFLARE_ACCOUNT_ID`,
   and a Cloudflare Access application for its URL (the `infra` cloudflare
   stack makes it today).

## Shared resources

### Cloudflare account (`cloudflare-account`)

#### Why it is shared

Every project's Workers run in one free Cloudflare account, so there is
one deploy token to mint and rotate, one set of free-tier budgets to
guard, and one Zero Trust team for Access. pane uses Workers with static
assets, Access and one D1 database segment (below), all on free plans.

#### Migration guide

1. Create a free Cloudflare account for the new owner and a Zero Trust
   team on its free plan (up to 50 users).
2. Create an API token with Workers Scripts:Edit, D1:Edit and Access:
   Apps and Policies:Read, for that account only, and set it with the
   account ID as the new repo's secrets.
3. Create the Access application for the new URL, allowing the owner's
   people, and any service tokens the claims API needs.
4. Run `mise run deploy` in `cloudflare/`. It creates the Worker and the
   database and applies the migrations.

Cost after separating: $0. Verify: `/version.json` names the deployed
commit and a signed-in `GET /api/health` answers `{"status":"ok"}`.

### Shared store (`store-d1`)

#### Why it is shared

The claims API ([pane decision 0002](decisions/0002-claims-api.md)) keeps
its tables in pane's segment of the one `jimhillr-store` D1 database, so
every project's data uses one of the free plan's 10 databases instead of
one each. pane owns only the `pane_` tables and the `pane_d1_migrations`
table, and only pane's Worker binds them.

#### Migration guide

1. Create a D1 database for pane alone (`wrangler d1 create jimhillr-pane`).
2. Export pane's segment: `wrangler d1 export jimhillr-store --remote
   --table pane_claim_holders --table pane_claims --output pane.sql`, and
   import it with `wrangler d1 execute jimhillr-pane --remote --file
   pane.sql`. Claims are leases of at most a day, so starting empty also
   works: holders register again.
3. Point the `STORE` binding in `cloudflare/wrangler.toml` and the
   `deploy:prepare` task at the new database, and deploy.
4. Drop the `pane_` tables from `jimhillr-store`.

Cost after separating: $0 (one more of the free plan's 10 databases).
Verify: `POST /api/claims/list` answers with the holders the export
carried, and `chores claims list` agrees.
