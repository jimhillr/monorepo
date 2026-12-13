# cookbook: isolation

How the cookbook (the public site and the curators' management app) would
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
3. **Path dependencies.** `web` and `manage` use `auth_sdk` and
   `design_system_dioxus`, and the management Worker uses
   `auth_sdk_token_check`; pin them to a published version or copy them.
4. **Infrastructure.** The `cookbook` Auth0 application, the
   `cookbook-manage` Auth0 API and role, the Web Analytics site and the
   `cookbook` and `cookbook-manage` hosts are defined in `infra`
   (`web_apps()` and `management_apis()` in `infra/src/stacks/mod.rs`,
   `zones()` in `infra/src/stacks/zones.rs`); move them to the new owner's
   own IaC or recreate them by hand.
5. **Secrets.** `CLOUDFLARE_API_TOKEN` and `CLOUDFLARE_ACCOUNT_ID`.
6. **Badges and evals.** `evals.toml` needs the `evals` CLI, and any eval
   badge points at this repo's `evals-results` branch.

## Shared resources

### Cloudflare account (`cloudflare-account`)

#### Why it is shared

Every project's Workers and Pages run in one free Cloudflare account, so
there is one deploy token to mint and rotate and one set of free-tier
budgets to guard. The cookbook uses the Pages project `jimhillr-cookbook`,
the Worker `jimhillr-cookbook-manage` and one Web Analytics site.

The public site is served at `cookbook.jimhillr.com`, a Pages custom
domain in the account's `jimhillr.com` zone, and still at
`jimhillr-cookbook.pages.dev`; the management Worker also answers on
`cookbook-manage.jimhillr.com` (infra's `zones.rs`).

#### Migration guide

1. Create a free Cloudflare account for the new owner (no payment method).
2. Create an API token with Pages:Edit and Workers Scripts:Edit for that
   account only, and set `CLOUDFLARE_API_TOKEN` and
   `CLOUDFLARE_ACCOUNT_ID` in the new repo.
3. Run `mise run deploy` in `cloudflare/` and `manage_worker/`. The Pages
   project and the Worker are created on the new account.
4. Point a domain of the new owner's at the new site and Worker, and for a
   while keep a redirect from `cookbook.jimhillr.com` and
   `cookbook-manage.jimhillr.com` to it (SUB-006 in
   [subdomains](../../standards/docs/subdomains.md)).
5. Update `DEPLOY_URL` in each `mise.toml`, `CANONICAL_ORIGIN` in
   `web/src/main.rs`, `PRODUCTION_HOST` in `web/public/posthog.js`, the
   Auth0 callback and origin URLs, and the links in the docs.
6. Retire the old resources in `standards/resources.toml`.

Cost after separating: $0 (free plans). Verify: the evals pass against the
new URLs and `/version.json` names the deployed commit on each.

### Auth0 tenant (`auth0-tenant`)

#### Why it is shared

People sign in to the cookbook with the one jimhillr Auth0 account
(decision 0027), on the free plan's 25,000 monthly active users. The
cookbook keeps its single-page application `Cookbook`, its API
`cookbook-manage`, the `manage:cookbook` permission and the
`cookbook-manager` role in the tenant.

#### Migration guide

1. Create a free Auth0 tenant for the new owner.
2. Create a Single Page Application allowed on the site's origins, and the
   management API with its permission and role; turn on multi-factor
   sign-in for that audience and put the verified email in its access
   token (the `require-mfa-for-managers` and `verified-email-for-managers`
   Actions in `infra/src/stacks/auth0.rs` show how).
3. Put the new tenant's domain and client IDs in `web/src/auth.rs`,
   `manage/src/main.rs` and the Worker's `AUTH0_ISSUER` and
   `AUTH0_AUDIENCE`, and the tenant's origin in the CSP.
4. Export the accounts and import them into the new tenant
   ([auth0-user-export](../../auth_sdk/docs/runbooks/auth0-user-export.md)),
   then give the curators the manager role again.

Cost after separating: $0 (free plan). Verify: a reader signs in on the
public site, and a curator signs in to the management app with a second
factor and sees its pages.

### PostHog project (`posthog-project`)

#### Why it is shared

Session replay for the public site (decision 0001) uses the one PostHog
project on the free plan with no card. Only the cookbook sends to it
today, from `web/public/posthog.js`.

#### Migration guide

1. Create a free PostHog project for the new owner, with session replay on
   and every input masked.
2. Put its public project token (`phc_`) in `web/public/posthog.js`.
3. Recordings stay in the old project and expire with its retention;
   nothing has to move.

Cost after separating: $0 (free plan). Verify: a visit to the production
host shows up as a recording in the new project.
