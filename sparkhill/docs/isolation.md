# sparkhill: isolation

How sparkhill (the website and the Blue Eel app) would work outside this
repository, and what it shares with other projects
([project isolation](../../standards/docs/project-isolation.md)).

## Moving out

A copy of this folder needs:

1. **Tasks.** The `mise.toml` files include `standards/tasks/docs.toml`,
   `rust.toml`, `dioxus-web.toml`, `perseus-web.toml` and
   `cloudflare-pages.toml`. Copy those files into the new repo (or inline
   their tasks), with `standards/scripts/free-tiers.sh`, which the deploy
   runs first.
2. **Workflows.** CI and deploys run from the shared
   `.github/workflows/pull-request-ci.yml` and `push-main.yml`; a new repo
   needs one workflow that runs `mise run ci` on pull requests and
   `mise run deploy` on `main`.
3. **Path dependencies.** `blue_eel` and the website use
   `sparkhill_tracing` from `tracing/`, which moves with the folder. The
   management app (`blue_eel_manage` and `blue_eel_manage_worker`) uses
   `auth_sdk`, `auth_sdk_token_check`, `auth_sdk_authz`,
   `auth_sdk_access_ui` and `design_system_dioxus`; pin them to a published version or copy them.
4. **Access.** `authz/` (the schema, examples and levels, and later the
   admin's sealed grant and `recipient.pub`) moves with the folder; the
   new owner mints a new sealing key and reseals the admin grant
   (auth_sdk decision 0001 item 5). `chores authz` checks and opens
   grants: copy it or run it from a pinned build.
5. **Infrastructure.** The `blue-eel-manage` Auth0 API and application
   are defined in `infra` (`management_apis()` in
   `infra/src/stacks/mod.rs`); move those definitions to the new owner's
   own IaC or recreate them by hand.
6. **Secrets.** `CLOUDFLARE_API_TOKEN` and `CLOUDFLARE_ACCOUNT_ID`, and
   later `AUTHZ_OPEN_KEY` for the management Worker's deploy.
7. **Badges and evals.** `evals.toml` needs the `evals` CLI, and any eval
   badge points at this repo's `evals-results` branch.

## Shared resources

### Cloudflare account (`cloudflare-account`)

#### Why it is shared

Every project's Workers and Pages run in one free Cloudflare account, so
there is one deploy token to mint and rotate and one set of free-tier
budgets to guard. sparkhill uses two Pages projects
(`jimhillr-sparkhill`, `jimhillr-blue-eel`) and, for the management app,
the Worker `jimhillr-blue-eel-manage` on the shared
`jim-hill-r.workers.dev` subdomain.

The account's `jimhillr.com` zone (infra's `zones.rs`) also serves all
three on their own hosts: `sparkhill.jimhillr.com` and
`blue-eel.jimhillr.com` are Pages custom domains, and the management
Worker answers on `manage.blue-eel.jimhillr.com`
([decision 0003](decisions/0003-management-app-host.md)) and, until it is
retired, `blue-eel-manage.jimhillr.com`, both Workers custom domains.
Moving out means pointing a domain of the new owner's at the new sites
and Worker and, for a while, keeping a redirect from each `jimhillr.com`
host (SUB-006 in [subdomains](../../standards/docs/subdomains.md)).

#### Migration guide

1. Create a free Cloudflare account for the new owner (no payment method).
2. Create an API token with Pages:Edit and Workers Scripts:Edit for that
   account only, and set `CLOUDFLARE_API_TOKEN` and
   `CLOUDFLARE_ACCOUNT_ID` in the new repo.
3. Run `mise run deploy` in each deployed folder. The Pages projects and
   the Worker are created on the new account.
4. Update `DEPLOY_URL` in each `mise.toml`, the management app's Auth0
   callback and origin URLs, and any links.
5. Retire the old resources in `standards/resources.toml`.

Cost after separating: $0 (free plans). Verify: the evals pass against
the new URLs and the management app signs in.

### Auth0 tenant (`auth0-tenant`)

#### Why it is shared

Adults sign in to Blue Eel's management app with the one jimhillr Auth0
account (decision 0027), on the free plan's 25,000 monthly active users.
Blue Eel keeps only its API `blue-eel-manage` (a token audience, no roles
or permissions) and its own single-page application `blue-eel-manage` in
the tenant; who may do what lives in `authz/` and the app's own data
(sparkhill decision 0002), so nothing about Blue Eel's access has to move
out of Auth0.

#### Migration guide

1. Create a free Auth0 tenant for the new owner.
2. Create an API with the management app's audience and a Single Page
   Application allowed only on the app's origin, and turn on multi-factor
   sign-in for that audience and put the verified email in its access
   token (the `require-mfa-for-managers` and `verified-email-for-managers`
   Actions in `infra/src/stacks/auth0.rs` show how).
3. Put the new tenant's domain and client ID in the app and its Worker's
   issuer and audience.
4. Export the adults' accounts and import them into the new tenant
   ([auth0-user-export](../../auth_sdk/docs/runbooks/auth0-user-export.md));
   imported people keep their `sub` only if the import keeps the user IDs,
   otherwise reseal the admin grant and re-appoint each expert by their new
   `sub`.

Cost after separating: $0 (free plan). Verify: the admin and an expert
sign in, are asked for a second factor, and see their pages.

### Shared product database (`products-d1`)

#### Why it is shared

The management Worker keeps who the admin appointed (the domain experts,
the requests for access and the hash-chained history) in Blue Eel's own
`blue_eel_*` tables of the `jimhillr-products` D1 database
([decision 0021](../../standards/docs/decisions/0021-tenant-scoped-product-data.md),
[auth_sdk decision 0002](../../auth_sdk/docs/decisions/0002-one-admin-appoints-access-levels.md)
item 5), so the products share one of the account's ten free D1
databases. Every table name carries the tenant, the Worker binds only
this database, and its migrations
(`blue_eel_manage_worker/migrations/`) are tracked in their own
`blue_eel_d1_migrations` table, so no other product's tables or
migrations are touched. The deploy creates the database if it is missing.

#### Migration guide

1. Export Blue Eel's rows:
   `wrangler d1 export jimhillr-products --remote --table blue_eel_appointments --table blue_eel_access_requests --table blue_eel_access_history --output blue_eel.sql`.
2. On the new owner's account, create a D1 database (any name), set
   `database_name` in `blue_eel_manage_worker/wrangler.toml` to it, and run
   `mise run deploy` there: it creates the tables from `migrations/`.
3. Import the rows with `wrangler d1 execute <name> --remote --file blue_eel.sql`
   (drop its `CREATE` lines first; the migration made the tables), and
   check the history chain with the admin's People and access page, which
   shows every change.
4. Once the new app works, delete the three `blue_eel_*` tables and the
   `blue_eel_d1_migrations` table from `jimhillr-products`.

Cost after separating: $0 (D1 free plan). Verify: the admin sees the same
experts and history on the new app, and an expert still gets in.
