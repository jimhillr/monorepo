# Research: what Wrangler does for us, and what a Rust replacement would take

- Date: 2026-12-21
- Asked by: Jim, 2026-12-21: "We need node for Wrangler too? Ugh. Is
  there a rust sdk for cloudflare?" and then "Lets not remove Wrangler if
  it is actually adding a lot of value."
- Feeds: [deploy decision 0003](../decisions/0003-keep-wrangler.md) (Jim chose to keep Wrangler everywhere)
- Counts are from `main` at `def5093` (2026-12-21).

## Short answer

There is no Cloudflare Rust SDK for deploying. `workers-rs` (the `worker`
crate) is for writing a Worker, and Cloudflare's Rust guide still deploys
with `npx wrangler deploy`. Wrangler itself was a Rust program until v1;
Cloudflare rewrote it in TypeScript (v2, 2022) and retired the Rust one.
What Wrangler does when it deploys is call Cloudflare's public v4 REST
API, which any HTTP client can call.

Wrangler earns its keep in one place: **local dev and tests**
(`wrangler dev`, which runs Miniflare and `workerd` and simulates D1,
Durable Objects and static assets on a laptop or runner). Replacing that
means rewriting Miniflare. Everywhere else, the part we use is a thin
layer over a few REST calls, and we already work around it.

## Inventory: every Wrangler use in the repo

23 `wrangler.toml` files, 23 `"npm:wrangler" = "4"` pins in `mise.toml`
files, 385 files mentioning it. By what it does:

| Use | Where | Count | What Wrangler adds over the API |
| --- | --- | --- | --- |
| `wrangler dev` (local runtime) | `dev` tasks in [cloudflare-worker.toml](../../../standards/tasks/cloudflare-worker.toml) and [cloudflare-worker-assets.toml](../../../standards/tasks/cloudflare-worker-assets.toml); e2e tests in `pane/cloudflare`, `cookbook/manage_worker`, `sparkhill/blue_eel_manage_worker`, `tofu_state/tests/e2e.sh`, `auth_sdk/token_check` test identities, Blue Eel's Playwright guardian specs; oha `load` evals (performance decision 0002) | 62 call sites | **A lot.** Local D1 (SQLite), Durable Objects, rate limits, service bindings and assets, all offline. Nothing in Rust does this. |
| `wrangler deploy` (Worker upload) | `deploy` tasks for 7 code-only Workers (`telemetry`, `operate/job_engine`, `bear_down/live`, `forge/probe`, `forge/reviewer`, `forge/merger`, `secrets/service`), 5 Workers with assets (`jimhillr/www_worker`, `sponsor`, `pane/cloudflare`, `cookbook/manage_worker`, `sparkhill/blue_eel_manage_worker`), and `tofu_state` | 33 | Reads `wrangler.toml`, bundles JS (we don't need it: `worker-build` already built the bundle), turns config into upload metadata, uploads the script and static assets, sets crons, `workers.dev` and preview URLs. |
| `wrangler pages deploy` | [cloudflare-pages.toml](../../../standards/tasks/cloudflare-pages.toml) (7 sites: `cahokia`, `bear_down`, `me`, `cookbook`, `sparkhill` x2, `design_system/preview`) and [bevy-game.toml](../../../standards/tasks/bevy-game.toml) (3 games) | 17 | Hashing and uploading changed files only. |
| `wrangler d1 migrations apply --remote` | deploy tasks for D1 Workers (4 databases), `tofu_state` | 6 | Reads the migrations folder, keeps a `d1_migrations` table, runs pending files. [Standards decision 0038](../../../standards/docs/decisions/0038-database-migrations.md) already plans a Rust runner with the same table for committed SQLite. |
| `wrangler d1 execute --remote` | Bear Down release: reads the record and the current odds, writes 32 guides ([bear_down/cloudflare/mise.toml](../../../bear_down/cloudflare/mise.toml), `bear_down/cli`) | 14 | One POST per query. |
| `wrangler d1 create` | `free-tiers.sh d1-database` | 2 | One POST. |
| `wrangler secret put` | `AUTHZ_RELATIONSHIPS` and `TURNSTILE_SECRET_KEY` in the deploy tasks, `tofu_state` | 7 | One PUT. |
| Cloudflare Containers image build and push | Planned: Bear Down odds Container ([plan](../../../bear_down/docs/plans/2026-12-odds-compute-on-final.md)) | 0 today | Wrangler shells out to Docker for this anyway. |

Already done without Wrangler, with `curl` and the API token: the free-tier
budget checks in [free-tiers.sh](../../../standards/scripts/free-tiers.sh)
(543 lines), the Access app lookup and the `deploy:secret-types` check in
the deploy tasks, and minting in `infra/src/mint` (Rust, `ureq`).

Config surface we actually use across the 23 files: `name`, `main`,
`compatibility_date`, `workers_dev`, `preview_urls`, `[vars]`,
`keep_vars`, `[observability]`, `[assets]` (5), `[[d1_databases]]` (4),
`[[durable_objects.bindings]]` + `[[migrations]]` (6 Workers),
`[[ratelimits]]` (7), `[[services]]` (4), `[[analytics_engine_datasets]]`
(2), `[triggers] crons` (2), `[build]` (15, which we strip before every
deploy), `pages_build_output_dir` (8). No KV, R2, Queues, routes or
custom domains in `wrangler.toml`: those are in `infra`.

## What Wrangler costs us

- **Node in every deploy job.** Wrangler 4 (4.176.2 on 2026-12-21) pulls
  84 npm packages and 297 MB (`npm install --ignore-scripts`, measured
  2026-12-21), including `workerd`, `miniflare`, `esbuild`, `undici` and
  the `cloudflare` TypeScript SDK. All of it runs in the job that holds
  the Cloudflare deploy token.
- **Churn.** 12 to 25 releases a month since July 2026 (npm `time`).
  Each is a new supply-chain surface in the deploy path.
- **Workarounds.** Wrangler 4 runs `[build]` on every deploy whatever
  flags it gets, so every deploy task writes `.wrangler.deploy.toml`
  without `[build]` (SEC-008) and patches the D1 ID in with `sed`.
  Telemetry needs `WRANGLER_SEND_METRICS=false` (forge decision 0020).
- **It can't run where deploys are going.** The deploy plan
  ([multi-forge deploys](../plans/2026-11-multi-forge-deploys.md),
  [forge phase 5](../../../forge/issues/private-github-phase-5-deploys-off-runners.md),
  [operate's off-Actions plan](../../../operate/docs/plans/2026-12-off-github-actions.md))
  moves uploads into a deploy Worker and Workflow that "uploads it through
  Cloudflare's API". A Node CLI can't run in a Worker; a Rust library
  compiled to wasm can.

## What the API needs, per job

Read from Wrangler 4.176.2's own `cli.js` (the endpoints it calls) and
Cloudflare's docs.

- **Worker upload.** `PUT /accounts/{a}/workers/scripts/{name}` (or
  `POST .../versions` then `POST .../deployments` to split upload from
  switch, which the deploy plan wants) with `multipart/form-data`: one
  `metadata` JSON part (`main_module`, `compatibility_date`,
  `bindings[]`, `migrations`, `observability`, `keep_bindings`,
  `assets`) and one part per module. `worker-build` output is an ES
  module shim plus a `.wasm` module, sent as
  `application/javascript+module` and `application/wasm` parts. Then
  `POST .../subdomain` for `workers_dev` / `preview_urls` and
  `PUT .../schedules` for crons.
- **Static assets.** `POST .../workers/scripts/{name}/assets-upload-session`
  with a manifest (path, 32-hex hash, size); upload only the files the
  answer asks for to `POST /workers/assets/upload?base64=true` with the
  session JWT; send the completion token in the script upload's
  `assets` metadata (valid one hour). Wrangler's hash is BLAKE3 of the
  file's base64 plus its extension, cut to 32 hex characters; we copy it
  so unchanged files are skipped.
- **Pages.** Upload token, check-missing, upload, upsert-hashes, then a
  deployment. Cloudflare recommends Workers static assets for new static
  sites, which also lets a token be scoped to one site (iam issue
  [pages-deploys-scoped](../../../iam/issues/pages-deploys-scoped.md)).
- **D1.** `POST /accounts/{a}/d1/database/{id}/query` (and `/raw`) runs
  SQL; there is no migrations endpoint, so migrations are a runner that
  reads `d1_migrations` and runs pending files, which is what Wrangler
  does client-side.
- **Secrets.** `PUT /accounts/{a}/workers/scripts/{name}/secrets` with
  `{"name","text","type":"secret_text"}`.
- **Container images.** `POST /accounts/{a}/containers/registries/registry.cloudflare.com/credentials`
  mints a short-lived push login (needs Containers Edit); then any OCI
  push works. Wrangler shells out to Docker for the same thing.

## Options looked at for the upload path

| Option | Rust | Node in deploys | Runs in the deploy Worker | Notes |
| --- | --- | --- | --- | --- |
| Keep Wrangler for everything | No | Yes | No | No work; carries every cost above |
| Our own Rust crate over the REST API | Yes | No | Yes (wasm) | About 1,500 to 2,500 lines, ours to keep current with the API |
| OpenTofu `cloudflare_workers_script` | Via `infra` | No | No | Puts every app deploy through `infra` plans and Jim's apply approval; `secret_text` bindings would land in state, which AGENTS.md forbids; provider bugs with assets and DO migrations as late as v5.8 |
| A third-party Rust client | Yes | No | Maybe | None found that covers Workers uploads, assets and D1 |
| Rewrite `wrangler dev` too | Yes | No | n/a | Means rewriting Miniflare; no |

## Sources

- [Cloudflare Workers Rust guide](https://developers.cloudflare.com/workers/languages/rust/)
  (deploys with Wrangler)
- [Multipart upload metadata](https://developers.cloudflare.com/workers/configuration/multipart-upload-metadata/)
- [Static assets direct upload](https://developers.cloudflare.com/workers/static-assets/direct-upload/)
- [Worker script upload API](https://developers.cloudflare.com/api/operations/worker-script-upload-worker-module)
- [D1 import with the REST API](https://developers.cloudflare.com/d1/tutorials/import-to-d1-with-rest-api/)
- [Containers image management](https://developers.cloudflare.com/containers/platform-details/image-management/)
  and [registry credentials API](https://developers.cloudflare.com/api/typescript/resources/containers/subresources/registries/)
- [Terraform provider v5.8.2 notes](https://developers.cloudflare.com/changelog/2025-08-01-terraform-v582-provider/)
  (workers_script assets and DO migration fixes)
- Wrangler 4.176.2 on npm: dependency list and release dates from
  `npm view wrangler`, endpoints from `wrangler-dist/cli.js`
