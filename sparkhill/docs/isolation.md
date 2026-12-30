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
   `auth_sdk_token_check`, `auth_sdk_authz`, `auth_sdk_access_ui`,
   `auth_sdk_account`, `product_db`, `pay_gate` (who one caller is) and,
   with `blue_eel`, `access_admin_area` and `telemetry_visits` (counting visits). Pane's Worker asks this one how many requests wait
   (`attention`, over a service binding on pane's side); a new owner simply
   isn't asked. The Worker also calls auth_sdk's
   account service over a service binding, which stays with the jimhillr
   accounts: a new owner runs their own copy. Pin them to a published version or copy them.
   `docs/product.toml` is Blue Eel's name, address and mail in one place
   ([product identity](../../standards/docs/product-identity.md)): start a
   move to another address there.
4. **Access.** `authz/` (the schema, examples and levels) moves with the
   folder, and the admins move with the database: they are rows in it
   (auth_sdk decision 0006). If the new owner starts with an empty
   database, their first admin is a one-off insert into
   `blue_eel_appointments`. Leave `authz/grants/` and
   `recipient.pub` behind: they only made the first admin here.
   `chores authz` checks the schema: copy it or run it from a pinned
   build.
5. **Infrastructure.** The `blue-eel-manage` Auth0 API and the `Blue Eel` application
   are defined in `infra` (`management_apis()` in
   `infra/src/stacks/mod.rs`); move those definitions to the new owner's
   own IaC or recreate them by hand.
6. **Secrets.** `CLOUDFLARE_API_TOKEN` and `CLOUDFLARE_ACCOUNT_ID`.
7. **Badges and evals.** `evals.toml` needs the `evals` CLI, and any eval
   badge points at this repo's `evals-results` branch.

## Shared resources

### Cloudflare account (`cloudflare-account`)

#### Why it is shared

Every project's Workers and Pages run in one free Cloudflare account, so
there is one deploy token to mint and rotate and one set of free-tier
budgets to guard. sparkhill uses one Pages project
(`jimhillr-sparkhill`) and, for Blue Eel's pages and API, the
Worker `jimhillr-blue-eel-api` and its own D1 database `jimhillr-blue-eel`
(the experts, guardians, learners, requests and history).

The account's `jimhillr.com` zone (infra's `zones.rs`) also serves all
three on their own hosts: `sparkhill.jimhillr.com` is a Pages custom
domain, and the Worker answers on `blue-eel.jimhillr.com` (a Workers
route) and `api.blue-eel.jimhillr.com` (a Workers custom domain, SUB-002);
it has no `workers.dev` address.
Moving out means pointing a domain of the new owner's at the new sites
and Worker and, for a while, keeping a redirect from each `jimhillr.com`
host (SUB-006 in [subdomains](../../standards/docs/subdomains.md)).

#### Migration guide

1. Create a free Cloudflare account for the new owner (no payment method).
2. Create an API token with Pages:Edit, Workers Scripts:Edit and D1:Edit
   for that account only, and set `CLOUDFLARE_API_TOKEN` and
   `CLOUDFLARE_ACCOUNT_ID` in the new repo.
3. Export Blue Eel's data:
   `wrangler d1 export jimhillr-blue-eel --remote --no-schema --output blue_eel.sql`.
4. Run `mise run deploy` in each deployed folder. The Pages project, the
   Worker and its D1 database (with its tables, from `migrations/`) are
   created on the new account. Then load the rows with
   `wrangler d1 execute jimhillr-blue-eel --remote --file blue_eel.sql`.
5. Update `DEPLOY_URL` in each `mise.toml`, Blue Eel's `API_ORIGIN`
   and CSP `connect-src`, Blue Eel's Auth0 callback and origin URLs, and
   any links.
6. Retire the old resources in `standards/resources.toml`.

Cost after separating: $0 (free plans). Verify: the evals pass against
the new URLs, Blue Eel signs an expert in, and the admin's Experts page
shows the same experts and history.

### Auth0 tenant (`auth0-tenant`)

#### Why it is shared

Adults sign in to Blue Eel (guardians and its experts' pages) with the
one jimhillr Auth0 account (decision 0027), on the free plan's 25,000 monthly active users.
Blue Eel keeps only its API `blue-eel-manage` (a token audience, no roles
or permissions) and its own single-page application `Blue Eel` in the
tenant (the management app's application was retired on 2026-12-19); who may do what lives in `authz/` and the app's own data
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
   otherwise change each admin's and expert's `sub` in
   `blue_eel_appointments` to their new one.

Cost after separating: $0 (free plan). Verify: the admin and an expert
sign in, are asked for a second factor, and see their pages.
