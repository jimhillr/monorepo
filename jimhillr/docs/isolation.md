# jimhillr: isolation

How the jimhillr project would work outside this repository, and what it
shares with other projects ([project isolation](../../standards/docs/project-isolation.md)).

## Moving out

`model` and `workflow_tests` are tooling about this repository itself
(its workflows, `standards/reviewers.toml`, `AGENTS.md`); they read those
files and make no sense apart from it. The public site, [www](../www/README.md),
can move on its own. A copy of `www/` needs:

1. **The products' files.** It reads each product's `docs/project.toml`,
   `docs/public.toml` and icon, and `sponsor/apps.toml`, from the
   repository root (`--repo`). Outside this repo, point `--repo` at a
   folder holding those files, or keep the listings in the site itself.
2. **Tasks.** `www/mise.toml` includes
   `../../standards/tasks/cloudflare-pages.toml`. Copy that file (or
   inline its tasks) and `standards/scripts/free-tiers.sh`, which
   `mise run deploy` runs first, or drop that step.
3. **Workflows.** CI and deploys run from the shared `pull-request-ci.yml`,
   `push-main.yml` and `nightly-cd.yml`; a new repo needs one workflow that
   runs `mise run ci` on pull requests and `mise run deploy` on `main`.
4. **Secrets.** `CLOUDFLARE_API_TOKEN` and `CLOUDFLARE_ACCOUNT_ID` (see the
   Cloudflare account below).

## Shared resources

### Cloudflare account (`cloudflare-account`)

#### Why it is shared

Every project's Pages sites and Workers run in one free Cloudflare account,
so there is one deploy token to mint and rotate and one set of free-tier
budgets to guard. The site uses one Pages project, `jimhillr-www`, on the
free plan, with no bindings.

#### Migration guide

1. Create a free Cloudflare account for the new owner (no payment method).
2. Create an API token with Cloudflare Pages:Edit for that account only,
   and set it and the account ID as the new repo's deploy secrets.
3. Deploy from the new repo; the first `wrangler pages deploy` creates the
   Pages project. Pages names are global, so pick a new name if
   `jimhillr-www` is still taken and update `wrangler.toml` and
   `DEPLOY_URL`.
4. Once the new site answers, move any custom domain (such as
   `www.jimhillr.com`) to the new project, then delete `jimhillr-www` here
   through `standards/docs/resources.md`.
