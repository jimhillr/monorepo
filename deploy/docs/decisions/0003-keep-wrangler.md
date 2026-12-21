# 0003. Keep Wrangler for local dev, tests and deploys

- Status: Accepted (Jim chose option A on the decision card, 2026-12-21 20:44 UTC, over the proposed option B)
- Date: 2026-12-21
- Deciders: Jim
- Asked by: Jim, 2026-12-21: "We need node for Wrangler too? Ugh. Is
  there a rust sdk for cloudflare?" and "Lets not remove Wrangler if it
  is actually adding a lot of value."
- Research: [What Wrangler does for us](../research/2026-12-wrangler-vs-rust.md)
  (inventory, API calls, sources)
- Related: [multi-forge deploys plan](../plans/2026-11-multi-forge-deploys.md)
  (upload, check, switch from a Workflow),
  [forge phase 5](../../../forge/issues/private-github-phase-5-deploys-off-runners.md),
  [iam decision 0002](../../../iam/docs/decisions/0002-deploy-token-per-project.md),
  [standards decision 0053](../../../standards/docs/decisions/0053-e2e-ui-testing.md)
  ("Node stays either way: 27 projects use `wrangler`")

## Context

Wrangler is Cloudflare's Node CLI. We use it two ways:

1. **On a laptop or runner, with no credentials:** `wrangler dev` runs
   Workers locally with simulated D1, Durable Objects, rate limits and
   assets. 62 call sites: every Worker's `dev` task, the Rust e2e tests,
   Blue Eel's guardian Playwright specs and the oha load evals.
2. **Against live Cloudflare, with the deploy token:** `wrangler deploy`
   (13 Workers), `wrangler pages deploy` (7 sites, 3 games), `d1
   migrations apply`, `d1 execute` (Bear Down release), `d1 create` and
   `secret put`.

For (1) nothing else exists; it is real value. For (2) Wrangler is a thin
layer over Cloudflare's REST API that we already work around (a copy of
`wrangler.toml` without `[build]` on every deploy, the D1 ID patched in
with `sed`), and it brings 84 npm packages (297 MB, 12 to 25 releases a
month) into the one job that holds the token. And the deploy plan already
moves uploads into a deploy Worker, where a Node CLI can't run.

There is no Cloudflare Rust SDK for this. `workers-rs` writes Workers; it
doesn't deploy them.

## Options

| | Node in deploy jobs | Local dev | Fits the deploy Worker | Work |
| --- | --- | --- | --- | --- |
| **A. Keep Wrangler for everything** | Yes | Wrangler | No: needs a Node Container step | None now |
| B. Rust for every write to Cloudflare; Wrangler only for `wrangler dev` (proposed) | No | Wrangler | Yes: the same crate compiles to wasm | One crate and about 7 to-dos |
| C. Deploy Workers through OpenTofu (`cloudflare_workers_script`) | No | Wrangler | No | Every app deploy becomes an `infra` apply for Jim; `secret_text` bindings would go into state (forbidden) |
| D. Replace `wrangler dev` too | No Node anywhere for Workers | Ours | Yes | Rewriting Miniflare; not worth it |

## Decision

Choose **A**: keep Wrangler for every Cloudflare job it does today, local
dev and tests (`wrangler dev`) and deploys alike. No Rust replacement is
built. The agent proposed B; Jim chose A on 2026-12-21.

1. Deploy tasks keep calling `wrangler deploy`, `wrangler pages deploy`,
   `wrangler d1 migrations apply`, `wrangler d1 execute` and `wrangler
   secret put`, as in
   [cloudflare-worker.toml](../../../standards/tasks/cloudflare-worker.toml),
   [cloudflare-worker-assets.toml](../../../standards/tasks/cloudflare-worker-assets.toml)
   and [cloudflare-pages.toml](../../../standards/tasks/cloudflare-pages.toml).
   [Standards decision 0038](../../../standards/docs/decisions/0038-database-migrations.md)
   point 2 stands.
2. Node stays wherever Wrangler runs, deploy jobs included, pinned to
   Wrangler 4 through `npm:wrangler` in each project's `mise.toml`, with
   telemetry off (forge decision 0020).
3. Plans that move uploads off runners (the
   [multi-forge deploys plan](../plans/2026-11-multi-forge-deploys.md),
   [forge phase 5](../../../forge/issues/private-github-phase-5-deploys-off-runners.md))
   run Wrangler where it can run: a runner or a Linux Container step
   with Node, not inside a Worker.
4. Revisit only if Cloudflare ships a Rust deploy tool, or a Wrangler
   release breaks a deploy or carries a supply-chain incident. The
   [research](../research/2026-12-wrangler-vs-rust.md) holds what B would
   take.

## Downsides

- **Node and Wrangler's 84 npm packages stay in the jobs that hold the
  Cloudflare deploy token**, with 12 to 25 Wrangler releases a month to
  pin and review.
- **The workarounds stay:** a `.wrangler.deploy.toml` copy without
  `[build]` on every deploy (SEC-008) and the D1 ID patched in with `sed`.
- **A deploy Worker can't run Wrangler**, so off-runner deploys need a
  Container step with Node instead of a plain Workflow step.
- **Pages tokens stay unscopable to one site** until those sites move to
  Workers for another reason (iam issue
  [pages-deploys-scoped](../../../iam/issues/pages-deploys-scoped.md)).

## Cost at scale

Nothing changes: no new code, vendor or job.

| Scale | Money a month | Tightest free limit | Claude Code effort |
| --- | --- | --- | --- |
| Now (13 Workers, 10 Pages sites and games, 4 D1 databases) | $0 | None new; Wrangler install time stays in each deploy job | None |
| 5x (about 65 Workers and sites) | $0 | Same | None |
| 100x (about 1,300) | $0 | Cloudflare's 1,200 API calls per 5 minutes, paced by the deploy plan's lease either way | None |
