# cahokia: isolation

How Cahokia (the family tree web app, with desktop and mobile builds) would
work outside this repository, and what it shares with other projects
([project isolation](../../standards/docs/project-isolation.md)).

## Moving out

A copy of this folder needs:

1. **Tasks.** The `mise.toml` files include `standards/tasks/rust.toml`,
   `dioxus-web.toml` and `cloudflare-pages.toml`. Copy those files into the
   new repo (or inline their tasks), with `standards/scripts/free-tiers.sh`,
   which the Pages deploy runs first.
2. **Workflows.** CI and deploys run from the shared
   `.github/workflows/pull-request-ci.yml` and `push-main.yml`; a new repo
   needs one workflow that runs `mise run ci` on pull requests and
   `mise run deploy` on `main`.
3. **Path dependencies.** `web`, `desktop` and `mobile` use `auth_sdk` and
   `design_system_dioxus` (the workspace `Cargo.toml`); pin them to a
   published version or copy them.
4. **Infrastructure.** The `cahokia` Auth0 application, the Web Analytics
   site and the `cahokia` host are defined in `infra` (`web_apps()` in
   `infra/src/stacks/mod.rs`, `zones()` in `infra/src/stacks/zones.rs`);
   move them to the new owner's own IaC or recreate them by hand.
5. **Secrets.** `CLOUDFLARE_API_TOKEN` and `CLOUDFLARE_ACCOUNT_ID`.
6. **Badges and evals.** `evals.toml` needs the `evals` CLI, and the eval
   badge in the README points at this repo's `evals-results` branch.

No data moves: Cahokia stores no user data yet, only the sample family
built into the app.

## Shared resources

### Cloudflare account (`cloudflare-account`)

#### Why it is shared

Every project's Workers and Pages run in one free Cloudflare account, so
there is one deploy token to mint and rotate and one set of free-tier
budgets to guard. Cahokia uses the Pages project `jimhillr-cahokia` and one
Web Analytics site.

The site is served at `cahokia.jimhillr.com`, a Pages custom domain in the
account's `jimhillr.com` zone, and still at `jimhillr-cahokia.pages.dev`
(infra's `zones.rs`).

#### Migration guide

1. Create a free Cloudflare account for the new owner (no payment method).
2. Create an API token with Pages:Edit for that account only, and set
   `CLOUDFLARE_API_TOKEN` and `CLOUDFLARE_ACCOUNT_ID` in the new repo.
3. Run `mise run deploy` in `cloudflare/`. The Pages project is created on
   the new account.
4. Point a domain of the new owner's at the new site, and for a while keep
   a redirect from `cahokia.jimhillr.com` to it (SUB-006 in
   [subdomains](../../standards/docs/subdomains.md)).
5. Update `DEPLOY_URL` in `cloudflare/mise.toml`, `CANONICAL_ORIGIN` in
   `web/src/main.rs`, the Auth0 callback and origin URLs, and the links in
   the docs.
6. Retire the old resources in `standards/resources.toml`.

Cost after separating: $0 (free plan). Verify: the evals pass against the
new URL and `/version.json` names the deployed commit.

### Auth0 tenant (`auth0-tenant`)

#### Why it is shared

People sign in to Cahokia with the one jimhillr Auth0 account (decision
0027), on the free plan's 25,000 monthly active users. Cahokia keeps its
single-page application `Cahokia` in the tenant.

#### Migration guide

1. Create a free Auth0 tenant for the new owner.
2. Create a Single Page Application allowed on the site's origins (callback
   URLs are each origin with a trailing slash).
3. Put the new tenant's domain and client ID in `web/src/main.rs`
   (`AUTH0_DOMAIN`, `CLIENT_ID`) and the tenant's origin in the CSP there
   and in `web/public/_headers`.
4. Export the accounts and import them into the new tenant
   ([auth0-user-export](../../auth_sdk/docs/runbooks/auth0-user-export.md)).

Cost after separating: $0 (free plan). Verify: a visitor signs in on the
new site and lands back on the page they started from.
