# sponsor: isolation

How the sponsorship portal would work outside this repository, and what it
shares with other projects
([project isolation](../../standards/docs/project-isolation.md)).

## Moving out

sponsor is a Rust Worker with a few static files. A copy of this folder
needs:

1. **Libraries.** It depends on `../pay/core`, `../pay/stripe` and
   `../pay/gate` (who one caller is) by path;
   copy the `pay` workspace alongside, or depend on it by git.
2. **Tasks.** `mise.toml` includes
   `../standards/tasks/cloudflare-worker-assets.toml`; copy it with
   `standards/scripts/free-tiers.sh`, which `mise run deploy` runs first.
3. **Workflows.** CI and deploys run from the shared `pull-request-ci.yml`
   and `push-main.yml`; a new repo needs one workflow running `mise run ci`
   on pull requests and `mise run deploy` on `main`.
4. **Secrets.** `CLOUDFLARE_API_TOKEN` and `CLOUDFLARE_ACCOUNT_ID` for the
   deploy, and the Worker secret `STRIPE_PORTAL_KEY`
   ([runbook](../../standards/docs/runbooks/make-stripe-restricted-keys.md)).
5. **A promoted product** that wants its own portal (cost decision 0001)
   deploys this same code with only its own row in `apps.toml`, its own
   Worker name and its own Stripe account and key.

## Shared resources

### Cloudflare account (`cloudflare-account`)

#### Why it is shared

Every project's Workers and Pages run in one free Cloudflare account, so
the portal costs nothing and shares the account's daily Workers request
cap.

The portal also answers on `sponsor.jimhillr.com`, a Workers custom
domain in the account's `jimhillr.com` zone (infra's `zones.rs`). Moving
out means pointing a domain of the new owner's at the new Worker and, for
a while, keeping a redirect from `sponsor.jimhillr.com` (SUB-006 in
[subdomains](../../standards/docs/subdomains.md)).

#### Migration guide

Create the new owner's Cloudflare account, set `CLOUDFLARE_ACCOUNT_ID` and
a deploy token for it, run `mise run deploy`, put `STRIPE_PORTAL_KEY` on
the new Worker, move the portal's route (once it has one) to the new
account's zone, then delete `jimhillr-sponsor` from the old account and
retire it in `standards/resources.toml`.
