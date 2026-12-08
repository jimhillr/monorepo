# me: isolation

How Jim Hill's site would work outside this repository, and what it shares
with other projects ([project isolation](../../standards/docs/project-isolation.md)).

## Moving out

`me` is one self-contained Rust crate with its content and images. A copy
of this folder needs:

1. **Tasks.** `mise.toml` includes `../standards/tasks/cloudflare-pages.toml`.
   Copy that file into the new repo (or inline its tasks), and copy
   `standards/scripts/free-tiers.sh`, which `mise run deploy` runs first, or
   drop that step.
2. **Workflows.** CI and deploys run from the shared
   `pull-request-ci.yml` and `push-main.yml`; a new repo needs one workflow
   that runs `mise run ci` on pull requests and `mise run deploy` on `main`.
3. **Secrets.** `CLOUDFLARE_API_TOKEN` and `CLOUDFLARE_ACCOUNT_ID` (see the
   Cloudflare account below).
4. **Evals.** `evals.toml` needs the `evals` CLI.

Nothing else in this repo depends on `me`.

## Shared resources

### Cloudflare account (`cloudflare-account`)

#### Why it is shared

Every project's Pages sites and Workers run in one free Cloudflare account,
so there is one deploy token to mint and rotate and one set of free-tier
budgets to guard. `me` uses one Pages project, `jimhillr-me`, on the free
plan, with no bindings.

#### Migration guide

1. Create a free Cloudflare account for the new owner (no payment method).
2. Create an API token with Cloudflare Pages:Edit for that account only,
   and set it and the account ID as the new repo's deploy secrets.
3. Deploy from the new repo; the first `wrangler pages deploy` creates the
   Pages project. Pages names are global, so pick a new name if
   `jimhillr-me` is still taken and update `wrangler.toml` and `DEPLOY_URL`.
4. Once the new site answers, move any custom domain (such as
   `jimhillr.com`) to the new project, then delete `jimhillr-me` here
   through `standards/docs/resources.md`.
