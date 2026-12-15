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
   `sparkhill_tracing` from `tracing/`, which moves with the folder.
   `blue_eel` uses `design_system_icons` and, for its experts' pages,
   `auth_sdk_access_ui`; its API Worker (`blue_eel_manage_worker`) uses
   `auth_sdk_token_check`, `auth_sdk_authz`, `auth_sdk_access_ui` and
   `product_db`. Pin them to a published version or copy them.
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
the Worker `jimhillr-blue-eel-manage` and its own D1 database
`jimhillr-blue-eel` (the experts, requests and history) on the shared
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
2. Create an API token with Pages:Edit, Workers Scripts:Edit and D1:Edit
   for that account only, and set `CLOUDFLARE_API_TOKEN` and
   `CLOUDFLARE_ACCOUNT_ID` in the new repo.
3. Export the management app's data:
   `wrangler d1 export jimhillr-blue-eel --remote --no-schema --output blue_eel.sql`.
4. Run `mise run deploy` in each deployed folder. The Pages projects, the
   Worker and its D1 database (with its tables, from `migrations/`) are
   created on the new account. Then load the rows with
   `wrangler d1 execute jimhillr-blue-eel --remote --file blue_eel.sql`.
5. Update `DEPLOY_URL` in each `mise.toml`, the management app's Auth0
   callback and origin URLs, and any links.
6. Retire the old resources in `standards/resources.toml`.

Cost after separating: $0 (free plans). Verify: the evals pass against
the new URLs, the management app signs in, and the admin's Experts page
shows the same experts and history.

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
