- Actor: services
- Audit: pattern-drift
- Target: all

# Services actor: pattern drift in how services say what they are

- Concern: how every running service tells an agent or a probe what is
  deployed (`/version.json`) and whether it works (a health route), and
  how it is kept inside the free plan (preview URLs, the shared request
  quota, evals after deploy). This is the actor's charter: observable,
  versioned, capped and safe to roll back.
- Checked against: `main` at `b80444a` (GitLab and the GitHub mirror
  agree), plus the two open MRs that set the pattern: !54 (`/version.json`
  from every deploy, branch `claude/deploy-version-json`) and !65
  (deploy decision 0002, the status endpoints, branch
  `claude/status-endpoints`). Both still merge cleanly onto main.
- Date: 2026-11-29

## Since last look

First run of the services actor, so there is nothing to compare with.
Next time, compare the table below: how many services answer
`/version.json` with a real commit, how many share one health shape, and
how many Workers set `preview_urls = false`.

## Scope

The 12 services the repo deploys (every tracked `wrangler.toml`), since
no `docs/project.toml` but secrets' says `kind = "service"` yet
(planes.md, "Where the labels live"):

| Service | Kind of deploy | `/version.json` | Health route | `preview_urls` | evals after deploy | threat model |
| --- | --- | --- | --- | --- | --- | --- |
| `secrets/service` (`jimhillr-secrets`) | Worker, Durable Object | in code, live but empty | `/health`, text `ok` | unset (on) | none (no `evals.toml`) | none |
| `forge/merger` | Worker, cron | in code, no vars on main | `/health`, JSON `{"status":"ok"}` | unset (on) | none (no `evals.toml`) | none (tracked) |
| `telemetry` | Worker, Analytics Engine | !54 adds a copy | none | unset (on) | `http` evals on `/event` | yes |
| `tofu_state` | Worker, D1, own workflow | !54 adds a copy | none | `false` | none run (tracked) | yes |
| `pane/cloudflare` | Worker with assets | !54 writes a file | `/api/health` | `false` | yes | yes |
| `bear_down`, `cahokia`, `cookbook`, `controlled_chaos`, `design_system`, `sparkhill` website and webapp | Pages | !54 writes a file | none | Pages previews (THR-003) | yes | yes |

Read in full: every `wrangler.toml`; the Worker entry points
(`secrets/service/src/{lib,glue}.rs`, `forge/merger/src/lib.rs`,
`telemetry/src/lib.rs`, `tofu_state/src/lib.rs`, `pane/cloudflare/src/api.rs`);
the broker and merger READMEs; the shared deploy tasks in
`standards/tasks/`; the deploy and plan jobs of
`.github/workflows/mise-projects.yml`; each service's `mise.toml`,
`evals.toml` and `docs/threat.toml`; `standards/docs/free-tiers.md` and
`planes.md`; and the diffs of !54 and !65, including decision 0002 and
its four phase issues. The `web.md` rules were read for the site rows,
but the sites themselves couldn't be reached (see "Not checked").

Probed live, by plain GETs only: `/`, `/version.json`, `/health`,
`/healthz`, `/livez` and `/api/health` on each service URL. Only
`jimhillr-secrets.jim-hill-r.workers.dev` was reachable from this
sandbox. The other hosts were refused by the sandbox's network policy.

## Findings

### 1. Five Workers, three health shapes, four copies of version.json

No two Workers report health the same way. The broker answers
`GET /health` with plain `ok`, the merger answers `{"status":"ok"}`, pane
answers `/api/health`, and telemetry and tofu_state have none.
`version_json()` is copied byte for byte in `secrets/service/src/lib.rs`
and `forge/merger/src/lib.rs`, and !54 adds two more copies in telemetry
and tofu_state. Only the merger and telemetry's copies send
`Cache-Control: no-store`.

The pattern to converge on is decision 0002's: the five z-pages served by
one shared-plane library crate, `status`, since a library keeps each
service independent (planes.md rule 2, decision 0021). But the decision's
inventory counts "three Workers that serve only code (telemetry,
tofu_state, forge/merger)" and phase 2 adopts the crate in those three
and pane. The broker, live since today, is missing. The decision also
doesn't say what happens to the `/health` and `/api/health` routes that
READMEs already name.

Issue: [status-endpoints-cover-broker](../../../deploy/docs/issues/status-endpoints-cover-broker.md).

### 2. The live broker says it is nothing

```
GET https://jimhillr-secrets.jim-hill-r.workers.dev/version.json
200 application/json
{"commit":"","deployed_at":"","project":"","run":""}
```

The route shipped before !54, which is what passes `DEPLOY_PROJECT`,
`DEPLOY_COMMIT`, `DEPLOY_TIME` and `DEPLOY_RUN` to `wrangler deploy`. On
main, `standards/tasks/cloudflare-worker.toml` runs a bare
`wrangler deploy`, so the broker, and by the same code the merger, serve
empty fields with a `200`. An agent following the README gets a success
that tells it nothing. Both READMEs and the doc comments cite
`deploy/AGENTS.md`, which exists only on !54's branch. !54's post-deploy
check would catch the empty commit, but only for deploys after it lands.

Issue: [version-json-empty-is-not-ok](../../../deploy/docs/issues/version-json-empty-is-not-ok.md) (fix).

### 3. Old versions stay callable

`tofu_state` and `pane` set `preview_urls = false`. The broker, the
merger and telemetry leave it unset, and with `workers_dev` on, Wrangler
then gives each uploaded version a public preview URL. That URL runs the
old code against the current secrets and bindings, so after a fix to
the broker's `/mint`, the unfixed version can still be called, and a
rollback never fully retires the version it rolled back from. No audit
rule asks for the setting. FT-005 covers `[limits]` and `usage_model`
only.

Issue: [workers-preview-urls-off](../../../issues/workers-preview-urls-off.md).

### 4. One flood stops every Worker

All five Workers are public on `*.workers.dev`, and they share one
account-wide quota of 100,000 requests a day with the Pages Functions
(`workers_requests_per_day`). free-tiers.md's budget is "rate-limit
public endpoints such as `telemetry`", and telemetry is the only one
with a limiter. A limiter inside a Worker runs after the request has
been counted, though, so it saves Analytics Engine writes but not the
quota. Anyone can send 100,000 requests to a 404 path on any of them,
and the broker (every agent's token) and pane then fail with error 1027
until 00:00 UTC, and the merger's cron may too. This is a choice for Jim,
so the issue lists three options with their costs.

Issue: [workers-request-quota-shared](../../../cost/issues/workers-request-quota-shared.md).

### 5. The merger looks healthy when it has stopped

The merger is main's only writer (forge decision 0004). Its `/health`
is a constant, and a failed cron run only does
`console_log!("merger run failed: {e}")`. A revoked `MERGE_TOKEN`, a
GitLab API change or a run that hits the 40-call cap all leave
`/health` green. The only signal is approved MRs that don't merge, and
Workers logs keep the error for 3 days. Decision 0002's `/readyz` checks
cover dependencies (`d1`, `secret`, `upstream`) but not "my cron ran".

Issue: [merger-health-shows-last-run](../../../forge/docs/issues/merger-health-shows-last-run.md).

### 6. Two dev-plane Workers with no evals or threat model

The broker and the merger hold the two strongest credentials in the
repo (the agent App's private key and a GitLab Maintainer token). Both
deploy on every push through Push Main CI/CD with a `DEPLOY_URL`, but
neither `forge` nor `secrets` has an `evals.toml`, so the cd stage
checks nothing after their deploys. Neither has a `docs/threat.toml`
(THR-001 warns), so THR-007 never asks for security headers, and their
responses send none, unlike telemetry's. secrets also has no
`docs/cost.toml` for the Worker and its Durable Object.

Issues: [merger-evals](../../../forge/docs/issues/merger-evals.md),
[broker-evals-threat-cost](../../../secrets/docs/issues/service-evals-threat-cost.md).
The forge threat model is already tracked (see below).

## Smaller notes

- The merger README says "`DRY_RUN = "1"` (the default) logs what it
  would do", but `forge/merger/wrangler.toml` ships `DRY_RUN = "0"`. The
  merger is live, so the README should say so.
- Every Worker sets `[observability] enabled = true` and none sets
  `[limits]` or `usage_model`, as FT-005 asks. That part has no drift.
- All five Workers pin `worker` 0.9.0 in their locks, but declare it
  three ways (`"0.9.0"`, `"0.9"`, and a table with features). This is
  harmless now, but a shared `status` crate will need one range.
- `compatibility_date` is `2024-12-20` for the cahokia, cookbook and
  design_system Pages projects and `2026-11-01` everywhere else. It only
  matters for Pages Functions, which none uses yet.
- `tofu_state` has no `DEPLOY_URL`, so it is outside mise-projects'
  production environment and post-deploy evals. It has its own workflow
  and smoke script.
- The "Read deploy URLs" step in `mise-projects.yml` is inline Python
  (`shell: python3 {0}`), against the Rust-only rule. MR !66's port
  issues should list it if they don't already. !54 adds a second
  inline Python step, "Check live version.json", for the port to cover.
- !54 passes vars with `wrangler deploy --var`. For the broker, check
  that this keeps the dashboard-set `GITHUB_APP_ID` (MR !71 is about
  exactly that) before both land.

## Already tracked

- Static status files for the Pages sites and the `status` crate:
  !65's `deploy/docs/issues/status-phase-1-static-files.md` and
  `status-phase-2-worker-crate.md`, which aren't on main yet.
- `/version.json` behind Cloudflare Access for pane: !54's
  `deploy/docs/issues/version-json-behind-access.md` and !65's
  `status-phase-3-access-bypass.md`.
- tofu_state's cd evals never run:
  [tofu_state/issues/run-cd-evals-after-deploy.md](../../../tofu_state/issues/run-cd-evals-after-deploy.md).
- A threat model for forge (the gate Worker and its tokens): item 4 of
  [forge/docs/issues/forge-phase-1-risk-domain.md](../../../forge/docs/issues/forge-phase-1-risk-domain.md).
- The broker's mint log and alerts: the secrets actor's
  `secrets/docs/issues/service-audit-log-and-alerts.md` (inbox, today).
- The broker and gate missing from deploy's targets and bootstrap rule:
  the operate actor's `deploy/issues/targets-miss-secrets-and-gate.md`
  (inbox, today).
- The watchdog that would read these routes: !65's
  `status-phase-4-watchdog.md` and standards decision 0023.

## Not checked

- Every live service except the broker. The sandbox's network policy
  refused `*.pages.dev` and every other `*.workers.dev` host, so the
  merger's, telemetry's, tofu_state's and pane's live routes, and the
  sites' headers, are read from code only.
- Whether old version preview URLs are actually enabled today. Finding 3
  relies on Wrangler's documented default, not on a probe, because
  guessing version URLs is beyond normal use.
- Whether a cron invocation counts toward the daily request quota
  (finding 4 says the merger "may" stop).
- Workers CPU time per request and bundle sizes. Those belong to the
  performance actor's `perf-budget` audit.
- Rollback of the broker's Durable Object migrations. The operate
  actor's ZDD issues cover that.
- `mise run //:audit` and the git hooks, since mise isn't installed in
  this sandbox. `standards/scripts/issues.sh --check` passed.
