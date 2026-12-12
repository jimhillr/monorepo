# Move the Workers off jim-hill-r.workers.dev

- Status: accepted (Jim picked option C on 2026-12-12)
- Date: 2026-12-12
- Asked by: Jim
- Builds on: [standards 0031](../../../standards/docs/decisions/0031-jimhillr-com.md)
  (every web app lands on a `jimhillr.com` subdomain), standards 0043 and
  its subdomains standard (PR
  [#1436](https://github.com/jimhillr/monorepo/pull/1436), any deployed
  app may have `<project>.jimhillr.com`), the `jimhillr.com` zone as code
  ([zones.rs](../../src/stacks/zones.rs), PR
  [#1404](https://github.com/jimhillr/monorepo/pull/1404))

## Why

Jim (2026-12-08): rename the Cloudflare account's `workers.dev`
subdomain from `jim-hill-r` to `jimhillr`, "but not this credit cycle".
Jim (2026-12-12): "the one I am thinking about was changing worker domain
to jimhillr instead of jim-hill-r". Given the options below, he chose
(2026-12-12) to move every Worker to its `jimhillr.com` host and then
turn `workers.dev` off, instead of renaming.

Two reasons beyond the name rule in `AGENTS.md` ("Name things
`jimhillr`"): every Worker URL names Jim personally, which the
[Bear Down risk audit](../../../bear_down/docs/audits/2026-11-29-risk-risk.md)
flagged as a privacy point, and the subdomain is the one part of every
Worker URL we can't change without breaking all of them at once.

## What a rename would do

The subdomain is one account-level setting
(`PUT /accounts/{account_id}/workers/subdomain`, or Workers & Pages >
**Your subdomain** > **Change** in the dashboard). Changing it:

- **breaks every `<worker>.jim-hill-r.workers.dev` URL at once.**
  Cloudflare keeps no redirect from the old name, and the old name is
  released, so anyone could claim it and serve pages at our old URLs;
- moves every Worker that has `workers_dev = true`, and every preview
  URL, to `<worker>.jimhillr.workers.dev` with nothing redeployed;
- can't be done by OpenTofu: the Cloudflare provider we pin (5.29.0) has
  `cloudflare_workers_script_subdomain` (a Worker's `workers.dev` on or
  off) and `cloudflare_workers_custom_domain`, but no resource for the
  account's subdomain, so it would be a dashboard step for Jim.

Turning `workers.dev` off per Worker (`workers_dev = false` in its
`wrangler.toml`, applied by its deploy) gets the same result for
everything public with no hand step: no URL names Jim, and the
`jim-hill-r` subdomain stays ours, answering nothing, so nobody else can
claim it.

## Who holds a workers.dev URL today

Counted on `main` at
[c8bf0e5](https://github.com/jimhillr/monorepo/commit/c8bf0e5) (about
110 lines in 75 files, most of them docs). The rows that break something
when the URL changes:

| Worker (project) | New host | Holders that break | Jim's part |
| --- | --- | --- | --- |
| `jimhillr-secrets` ([secrets/broker](../../../secrets/broker/wrangler.toml)) | `secrets.jimhillr.com` | `BROKER` in [chores/src/creds.rs](../../../chores/src/creds.rs), the fallback origin in [glue_sessions.rs](../../../secrets/broker/src/glue_sessions.rs), the hand-made Access app `jimhillr-secrets admin` ([issue](../../../secrets/issues/admin-access-app-in-infra.md)), the Claude environment's network secret and allowed host, Antigravity allow-lists | Change the network secret's host ([runbook](../../../forge/docs/runbooks/jimhillr-environment.md)); approve the Access change. **Until then every agent session loses its forge tokens.** |
| `jimhillr-forge-merger` ([forge/merger](../../../forge/merger/wrangler.toml)) | `forge-merger.jimhillr.com` | `COORDINATOR` in [gate-land.yml](../../../.github/workflows/gate-land.yml), the `jimhillr-gate` App's webhook URL ([setting](../../../standards/settings.toml), [runbook](../../../standards/docs/runbooks/gate-webhook.md)) | Change the App's webhook URL. **Until then the gate lands nothing.** |
| `jimhillr-forge-reviewer` ([forge/reviewer](../../../forge/reviewer/wrangler.toml)) | `forge-reviewer.jimhillr.com` | The reviewer App's webhook URL ([runbook](../../../standards/docs/runbooks/reviewer-app-webhook.md)) | Change the App's webhook URL |
| `jimhillr-tofu-state` ([tofu_state](../../../tofu_state/wrangler.toml)) | `tofu-state.jimhillr.com` | The `TOFU_STATE_ORIGIN` repo variable, which every infra plan and apply reads; [evals](../../../tofu_state/evals.toml), [threat model](../../../tofu_state/docs/threat.toml) | Run Infra Mint, which sets the variable |
| `jimhillr-pane` ([pane/cloudflare](../../../pane/cloudflare/wrangler.toml)) | `pane.jimhillr.com` | The Access app and its `/version.json` bypass in [stacks/mod.rs](../../src/stacks/mod.rs), `ACCESS_DOMAIN` and `DEPLOY_URL` in [mise.toml](../../../pane/cloudflare/mise.toml), the project's `deploy_url` in [pane/model](../../../pane/model/src/lib.rs) | Approve the Access change (a credential change) |
| `jimhillr-telemetry` ([telemetry](../../../telemetry/wrangler.toml)) | `telemetry.jimhillr.com` | `TELEMETRY_URL` and the privacy text in [bear_down/web](../../../bear_down/web/src/feedback.rs), `ENDPOINT` and the CSP `connect-src` in [controlled_chaos](../../../controlled_chaos/src/telemetry.rs) ([_headers](../../../controlled_chaos/web/_headers)), both apps' evals | None |
| `jimhillr-sponsor` ([sponsor](../../../sponsor/wrangler.toml)) | `sponsor.jimhillr.com` ([name check](../../../sponsor/docs/names/sponsor-jimhillr-com.md)) | `PORTAL_ORIGIN` (Stripe's return URLs), `SPONSOR_URL` in [me](../../../me/src/lib.rs) and [jimhillr/www](../../../jimhillr/www/src/lib.rs) | None |
| `jimhillr-blue-eel-manage` ([sparkhill](../../../sparkhill/blue_eel_manage_worker/wrangler.toml)) | `manage.blue-eel.jimhillr.com` (sparkhill decision 0003) | Its Auth0 callbacks and allowed origins (`served_at` in [stacks/mod.rs](../../src/stacks/mod.rs)) | Approve the Auth0 change (a credential change) |
| `jimhillr-cookbook-manage` ([cookbook](../../../cookbook/manage_worker/wrangler.toml)) | `manage.cookbook.jimhillr.com` (sparkhill decision 0003) | Evals and threat model only; its sign-in isn't set up yet ([issue](../../../cookbook/issues/manage-auth0-spa-client.md)) | None |

Planned Workers (`jimhillr-obs`, `jimhillr-deploy`) start on their
`jimhillr.com` host instead and never get a `workers.dev` URL into a doc.
`jimhillr-gate` already has `workers_dev = false`.

The rest are docs, runbooks and audit reports that quote a URL. They
change with their project's issue, and audit reports, which record what
was true on their date, stay as they are.

## Options

| Option | Money | Free limit | Jim's part | Claude Code effort |
| --- | --- | --- | --- | --- |
| A. `jimhillr.com` hosts first, then rename | $0 | About 10 more of the zone's 200 DNS records | The steps in the table, one at a time while both URLs work, then the rename (2 minutes) | About 8 small PRs: the Worker target, the hosts, one per project, the cleanup |
| B. Rename now in one cutover | $0 | None | All the steps in the same hour, while the broker, the gate and Blue Eel manage sign-in are down | One PR |
| **C. `jimhillr.com` hosts first, then `workers_dev = false` everywhere, no rename (chosen)** | $0 | Same as A | The steps in the table, without the rename | Same as A |

A and C both keep the old URL working until nothing uses it, so each
step can be checked and undone. C also takes every `workers.dev` and
preview URL off the internet, which closes the
[preview URLs issue](../../../issues/workers-preview-urls-off.md), and
never releases the old name.

## Order

Each phase is issue files with the `Workers off workers.dev` epic.

1. **A Worker target in `zones.rs`**, a `Target::Worker` making a
   `cloudflare_workers_custom_domain` that waits for any Access
   application guarding the Worker. Done 2026-12-12, together with phase 2.
2. **One host per Worker** in the table, in one infra PR, each claimed in
   its project's threat model (SUB-006), and the Access applications for
   pane, the broker's `/admin` and the merger's state cover the new hosts
   too. Both addresses work from here on. Done 2026-12-12 (`bear_down`'s
   live Worker, added that day and not deployed yet, takes its host with
   its first deploy).
3. **Each project moves its holders to the new host**, one PR each:
   [telemetry](../../../telemetry/issues/workers-dev-off-telemetry-host.md),
   [sponsor](../../../sponsor/issues/workers-dev-off-sponsor-host.md),
   [pane](../../../pane/issues/workers-dev-off-pane-host.md),
   [Blue Eel manage](../../../sparkhill/issues/workers-dev-off-blue-eel-manage-host.md),
   [cookbook manage](../../../cookbook/issues/workers-dev-off-cookbook-manage-host.md),
   [tofu_state](../../../tofu_state/issues/workers-dev-off-tofu-state-host.md),
   [merger and reviewer](../../../forge/issues/workers-dev-off-gate-hosts.md)
   and the [broker](../../../secrets/issues/workers-dev-off-broker-host.md).
   Credential changes (Access, Auth0) list both hosts first. The broker,
   merger and reviewer go last and one at a time, each with Jim's setting
   change (a human task) on the same day.
4. **`workers.dev` off** for every Worker
   ([issue](../../issues/workers-dev-off-everywhere.md)), once
   `rg jim-hill-r.workers.dev` finds only audit reports and this plan:
   `workers_dev = false` and `preview_urls = false`, threat model surfaces
   on the new hosts (the live check learns to count a custom domain), and
   the old hosts dropped from Access and Auth0.

## Downsides

- **The broker is the riskiest step.** Every agent session reaches it
  through a network secret bound to one host. Changing it is Jim's, in
  the environment settings; between the deploy of the new host and his
  change, sessions keep using the old one, so the old URL must stay up
  until he reports it done.
- **No fallback address.** Once `workers.dev` is off, the broker, gate and
  state Worker answer only on `jimhillr.com`, so a zone outage or a bad
  DNS apply reaches the dev plane. The break-glass runbooks then turn
  `workers.dev` back on for the one Worker (a one-line deploy) rather
  than wait.
- **The account subdomain still says `jim-hill-r`** in the dashboard and
  the API. Nothing public shows it; renaming it later stays possible and
  costs nothing once no Worker uses it.

## Cost at scale

Projects now: about 30 (2026-12-12), 9 of them with a live Worker.
Workers custom domains, their certificates and the subdomain change are
free on the Free plan.

| Scale | Projects | Money a month | Tightest free limit | Claude Code effort |
| --- | --- | --- | --- | --- |
| Now | ~30 (9 Workers) | $0 | `jimhillr.com` zone: about 23 of 200 DNS records with these hosts | About 11 small PRs over a week (hosts, eight projects, `workers.dev` off), then one line per new Worker |
| 5x | ~150 (~45 Workers) | $0 | About 115 of 200 records | One line in `zones.rs` per new Worker |
| 100x | ~3,000 (~900 Workers) | $0 to $25: past 200 records, either one router Worker on a wildcard route or the $25 Pro plan, as the [jimhillr.com plan](../../../standards/docs/plans/2026-11-jimhillr-com.md#cost-at-scale) says | 200 records | Same, plus the router Worker once |
