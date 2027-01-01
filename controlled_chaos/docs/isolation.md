# controlled_chaos: isolation

How Controlled Chaos (the web build, and the nightly macOS and Android
builds) would work outside this repository, and what it shares with other
projects ([project isolation](../../standards/docs/project-isolation.md)).

## Moving out

A copy of this folder needs:

1. **Tasks.** `mise.toml` includes `../standards/tasks/bevy-game.toml`, which
   runs `standards/scripts/bevy-release.sh` for the web, macOS and Android
   builds and `standards/scripts/free-tiers.sh` before a Pages deploy. Copy
   those files into the new repo, or inline their tasks.
2. **Workflows.** CI and the web deploy run from the shared
   `.github/workflows/pull-request-ci.yml` and `push-main.yml`, and the
   nightly macOS and Android builds from `nightly-downloads.yml` with
   `standards/scripts/downloads.sh`, which publishes them to the shared
   R2 bucket `jimhillr-artifacts` (`artifacts.jimhillr.com`, in the
   `cloudflare-account` section below). A new repo needs one workflow that
   runs `mise run ci` on pull requests and `mise run deploy` on `main`, and
   one that builds and publishes the weekly downloads.
3. **Path dependencies.** Two small crates with no dependencies of their
   own, `../design_system/palette` (the colors) and
   `../design_system/copyright` (the copyright line): copy them along.
4. **Secrets.** `CLOUDFLARE_API_TOKEN` and `CLOUDFLARE_ACCOUNT_ID` for the
   web deploy, and `ANDROID_KEYSTORE_BASE64` and `ANDROID_KEYSTORE_PASSWORD`
   for the signed APK ([android-release-key](../../standards/docs/runbooks/android-release-key.md)).
   Keep the same keystore, or players must uninstall before the next build.
5. **Infrastructure.** The Web Analytics site and the `controlled-chaos`
   host are defined in `infra` (`web_apps()` in `infra/src/stacks/mod.rs`,
   `zones()` in `infra/src/stacks/zones.rs`); move them to the new owner's
   own IaC or recreate them by hand.
6. **Badges and evals.** `evals.toml` needs the `evals` CLI, and any eval
   badge points at this repo's `evals-results` branch.

## Shared resources

### Cloudflare account (`cloudflare-account`)

#### Why it is shared

Every project's Workers and Pages run in one free Cloudflare account, so
there is one deploy token to mint and rotate and one set of free-tier
budgets to guard. Controlled Chaos uses the Pages project
`jimhillr-controlled-chaos` and one Web Analytics site.

The web build is served at `controlled-chaos.jimhillr.com`, a Pages custom
domain in the account's `jimhillr.com` zone, and still at
`jimhillr-controlled-chaos.pages.dev`.

The weekly macOS and Android builds go to the shared R2 bucket
`jimhillr-artifacts` under `controlled_chaos-nightly/`, served read-only at
`artifacts.jimhillr.com` (standards decision 0047). To move them, publish
the same files to a bucket or file host of the new owner's, then change
the download links in the docs and the `nightly-*-download` evals.

#### Migration guide

1. Create a free Cloudflare account for the new owner (no payment method).
2. Create an API token with Pages:Edit for that account only, and set
   `CLOUDFLARE_API_TOKEN` and `CLOUDFLARE_ACCOUNT_ID` in the new repo.
3. Run `mise run deploy`. The Pages project is created on the new account.
4. Point a domain of the new owner's at the new site, and for a while keep
   a redirect from `controlled-chaos.jimhillr.com` to it (SUB-006 in
   [subdomains](../../standards/docs/subdomains.md)).
5. Update `DEPLOY_URL` in `mise.toml` (the page's canonical link comes from
   it), the `url` in `docs/public.toml` and `docs/threat.toml`, and the
   links in the docs.
6. Retire the old resources in `standards/resources.toml`.

No data moves: the site is a static build. Cost after separating: $0
(Pages Free). Verify: the `cd` evals pass against the new URL and
`/version.json` names the deployed commit.

### Telemetry Worker (`telemetry-worker`)

#### Why it is shared

The web build sends gameplay and error events (`src/telemetry.rs`,
`ENDPOINT`) to the `jimhillr-telemetry` Worker, which `telemetry` runs for
every app, so the game needs no Worker of its own. Events carry
`"project":"controlled_chaos"`, so they can be exported or dropped without
touching other projects' events.

#### Migration guide

1. Deploy a copy of `telemetry` under a new name in the new owner's
   account (its own `docs/isolation.md` has the steps), or decide to drop
   the events.
2. Change `ENDPOINT` in `src/telemetry.rs` and the `connect-src` in
   `web/_headers` to the new Worker (a test keeps the two in step), or
   remove the telemetry module.
3. Export any events still needed from the `telemetry` Analytics Engine
   dataset (it keeps 3 months), filtered on `project`.

Cost after separating: $0 (Workers Free and Analytics Engine free limits).
Verify: a game in the web build shows its `session_start` event in the new
dataset.
