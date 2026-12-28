# 0002. Every deployed thing answers /livez, /readyz, /startupz, /healthz and /infoz

- Status: Accepted (Jim, 2026-12-03; originally proposed 2026-11-29 14:25 UTC, with point 8 "Public, cached and rate-limited" chosen at 14:28 UTC and `/infoz` separated from `/healthz` at 14:29 UTC; merged in PR [#1051](https://github.com/jimhillr/monorepo/pull/1051) and accepted with the updated Worker inventory on 2026-12-03).
- Date: 2026-11-29
- Deciders: Jim
- Number: project-local, like forge/docs/decisions
- Builds on: [0001](0001-deploy-domain.md) (deploy owns post-deploy checks, auto-rollback and pins), the `/version.json` rule in [../../AGENTS.md](../../AGENTS.md) (MR !54), standards decision 0023 (watchdog and paging), decision 0021 (products are separate companies)

## Amendment (2026-12-28): live or degraded, never why

Jim: "When it comes to secrets we shouldn't give clues to hackers on how to
exploit us. We should merely say live or degraded. Not why." This replaces
what points 1, 2 and 8 say about naming checks:

- `/livez`, `/readyz` and `/startupz` answer `live` (`200`) or `degraded`
  (`503`). There is no `?verbose` and no `/<path>/<check>`.
- `/healthz` is `{"status": "live"}` or `{"status": "degraded"}` with the
  service's name and a link to `/infoz`: no `checks`, and no longer the IETF
  format, whose point is the list of checks.
- `/infoz` keeps the build facts and names no setting.
- The Worker logs which check failed. A product with an admin page shows it
  there. The deploy, the watchdog and pane act on the word or the status code.

The rule is number 12 in
[standards/docs/security.md](../../../standards/docs/security.md#rules).

## Context

Jim, 2026-11-29: "All deployments should include the deployed sha and time of deploy somewhere in the app/service so that agents can introspect a live app/service when debugging issues." MR !54 does that with `/version.json`. Then: "I'd like this rolled into a more significant design around status. All deployed things should have liveZ and readyZ and startupZ per kubernetes standards. But on top of that we should have a healthZ endpoint which includes a deep status including versions and such." And a minute later: "Maybe we don't include the versions on healthz but rather some other generic info endpoint as that would be easier to cache and safer."

What we deploy today: seven Cloudflare Pages sites (static files: `bear_down/cloudflare`, `cahokia/cloudflare`, `controlled_chaos`, `cookbook/cloudflare`, `design_system/preview`, `sparkhill/cloudflare`, and `sparkhill/blue_eel_cloudflare`), five Workers that serve only code (`telemetry`, `tofu_state`, `forge/merger`, `forge/reviewer`, `secrets/service`), and one Worker with static assets (`pane`, behind Cloudflare Access; plus `forge/gate`, currently local-only in phase 0). There is no Kubernetes. Probes come from three places: the post-deploy check in CD, the observability watchdog (decision 0023), and agents debugging.

Kubernetes conventions we follow: `/livez` and `/readyz` answer `200` with `ok` when healthy and a non-2xx code otherwise. `?verbose` lists each check as `[+]name ok` or `[-]name failed`, and `/readyz/<check>` runs one check (the kube-apiserver style). A startup probe has no fixed path in Kubernetes, so `/startupz` is our name for it, built the same way. Kubernetes deprecated its own `/healthz` in favor of the split endpoints. We keep the name for the deep health report Jim asked for. For build facts we use `/infoz`, after the z-pages convention (like `/statusz`) that `/livez` comes from.

## Decision

1. **Every deployed app and service answers five paths at its production URL, with no sign-in** (see point 8):

   | Path | Meaning | Healthy | Unhealthy | Changes | Caching |
   | --- | --- | --- | --- | --- | --- |
   | `/livez` | The process can answer at all. It never checks a dependency, so a database outage never looks like "restart me". | `200 ok` | `503` | Every call | `no-store` |
   | `/readyz` | It can serve real traffic now: its critical dependencies answer and its required config and secrets are present. | `200 ok` | `503`, with failing checks named under `?verbose` | Every call | `no-store`; checks cached 30 s inside the service |
   | `/startupz` | Startup finished: the deploy completed and one-time init (migrations applied, config parsed) succeeded. Probes wait on it before trusting `/livez`. | `200 ok` | `503` | Once per deploy | `no-store` |
   | `/healthz` | The deep health report, as JSON: overall status and every check. Health only, with no versions or build facts. | `200` when `status` is `pass` or `warn` | `503` when `fail` | Every call | `no-store`; checks cached 30 s inside the service |
   | `/infoz` | What is running: build and deploy facts, the same for every call until the next deploy. | `200` | `404` only if the deploy didn't write it | Only on deploy | `public, max-age=300` |

   `/livez`, `/readyz` and `/startupz` support `?verbose` and `/<path>/<check>` like Kubernetes.

2. **`/healthz` uses the IETF health check format** (`application/health+json`, draft-inadarei-api-health-check), so standard tools can read it, and it carries only health:

   ```json
   {
     "status": "pass",
     "serviceId": "telemetry",
     "checks": {
       "d1:responseTime": [{"componentType": "datastore", "observedValue": 4, "observedUnit": "ms", "status": "pass", "time": "2026-11-29T14:40:00Z"}],
       "secret:MERGE_TOKEN": [{"componentType": "config", "status": "pass"}],
       "upstream:auth0": [{"componentType": "http", "status": "pass"}]
     },
     "links": {"info": "/infoz"}
   }
   ```

   `status` is the worst check: `pass`, `warn` (degraded but serving, such as a quota above 80%) or `fail`. Check names follow the draft's `component:measurement` form. A failing check reports a short fixed reason, never internal error text. The draft's `version` and `releaseId` fields are deliberately left out: they live on `/infoz`.

3. **`/infoz` holds the versions and build facts** (Jim, 14:29 UTC). The deploy writes it once, so it never runs a check and is safe to cache:

   ```json
   {
     "serviceId": "telemetry",
     "plane": "shared", "kind": "service",
     "version": "0.3.0",
     "commit": "<full git SHA>",
     "deployed_at": "2026-11-29T02:18:48Z",
     "run": "<CI run URL>",
     "runtime": {"compatibility_date": "2026-11-01", "worker": "0.9.0"},
     "dependencies": {"crates": {"serde_json": "1.0.154"}, "services": [{"name": "auth0", "healthz": null}, {"name": "telemetry", "healthz": "https://jimhillr-telemetry.jim-hill-r.workers.dev/healthz"}]},
     "links": {"health": "/healthz", "repo": "<tree URL at commit>"}
   }
   ```

   Why separate is easier and safer: health changes every call, while info changes only on deploy. So `/infoz` can sit in Cloudflare's cache and costs nothing to read repeatedly, and `/healthz` stays small and uncacheable. Probes and the watchdog never need the version list. If versions ever have to be hidden, `/infoz` alone can move behind a token or be trimmed, and no probe breaks. `/version.json` from !54 holds a subset of `/infoz`. Phase 1 serves it as a copy of `/infoz`'s version fields, and it stays for agents that already read it.

4. **Static sites (Pages and game web builds) use static files, not Functions.** The deploy writes `livez`, `readyz` and `startupz` (each `ok`), `healthz` (a `pass` report whose checks are the build and upload facts), `infoz` and `version.json` into the upload. It also adds `_headers` rules giving the extensionless files their content types and the caching in point 1. A file that exists after a successful upload is exactly what "live, ready and started" means for a static site. Static files cost $0 and use no Workers requests, where a Pages Function would count against the Free plan's 100,000 a day and add code to every site. A site's `infoz` lists the services it calls from the browser (Auth0, telemetry) under `dependencies.services`, and the watchdog checks those itself (point 7).

5. **Workers serve them in code, from one shared library.** A new shared-plane library crate, `status` (`jimhillr_status`), gives a workers-rs Worker a router hook for the five paths. The Worker registers its checks (`d1`, `durable_object`, `secret`, `kv`, `analytics_engine`, `upstream`) for `/readyz` and `/healthz`. The library builds `/infoz` from the `DEPLOY_*` vars from !54 (PR [#1050](https://github.com/jimhillr/monorepo/pull/1050)) and a dependency list the build embeds from `Cargo.lock`, and serves `/version.json` as a subset of `/infoz` (answering `404` when `DEPLOY_COMMIT` is empty). The library has no network or service of its own, so it's a library, not a shared service (decision 0021). `pane`'s static assets get the files from point 4, and its Worker serves `/readyz` and `/healthz` so its D1 and Access checks are real. Phase 2 replaces legacy ad-hoc health routes (`GET /health` on `secrets/service`, `forge/merger` and `forge/reviewer`, and `GET /api/health` on `pane`) with `/livez`, keeping each as a temporary alias until callers and READMEs stop naming it.

6. **The deploy checks them.** CD's post-deploy step (today the "Check live version.json" step in `mise-projects.yml` and `tofu-state-deploy.yml`, later the deploy service's Workflow) waits for `/startupz`. Then it requires `/infoz` to name the deployed commit, `/readyz` to be `200`, and `/healthz` to be other than `fail`. Under decision 0001 point 8, a failure triggers the auto-rollback and the pin. Until the deploy service exists, the job fails and Jim can roll back by hand as today.

7. **The watchdog watches them** (standards decision 0023). Every 5 minutes it reads each target's `/readyz`, plus `/healthz` hourly, and checks each third-party service a target's `/infoz` lists. It pages through the existing incident path when a target fails twice in a row, or stays `warn` for an hour. That's 13 deployed targets × (288 + 24) checks a day, about 4,000 probes a day (under 2,000 Workers requests a day across the 6 deployed Workers, or at most 4% of the Free plan's daily 100,000 even if every target were a Worker). It uses one of the account's 3 budgeted cron triggers.

8. **Public, but safe to be public** (Jim, 2026-11-29 14:28 UTC: "Public, cached and rate-limited"):
   - Nothing secret appears: no secret values, no internal error text, no user data, no account IDs. Secrets are reported only as present or missing.
   - Versions and dependencies are already public, because the repository is public, so `/infoz` adds nothing an attacker couldn't read from git. Known-vulnerable dependencies are fixed through the risk domain's osv-scanner gate, not hidden.
   - `/readyz` and `/healthz` checks are cached for 30 seconds per isolate, and both paths are rate-limited, so a flood of calls can't burn D1 or Workers quotas. `/infoz` is static and edge-cached.
   - A site behind Cloudflare Access gets an Access bypass for exactly these paths and `/version.json`, as an `infra` change Jim approves (decision 0010).

9. **New projects ship with it.** The shared deploy tasks write the static files. A new Worker uses the `status` crate in its first PR, and the post-deploy check fails a deploy that lacks the endpoints. `deploy/AGENTS.md` states the rule, and the audit gains a check that every Worker project depends on the `status` crate (DEP-001).

## Phases

| Phase | What | Depends on |
| --- | --- | --- |
| 1 | Static files (`livez`, `readyz`, `startupz`, `healthz`, `infoz`, keeping `version.json` subset) and `_headers` for every Pages site and game build. The post-deploy check reads `/startupz`, `/infoz`, `/readyz` and `/healthz`. | None (!54 / PR [#1050](https://github.com/jimhillr/monorepo/pull/1050) merged) |
| 2 | The `status` crate (`jimhillr_status`), used by `telemetry`, `tofu_state`, `forge/merger`, `forge/reviewer`, `secrets/service` and `pane` (plus `forge/gate` before it deploys), with real D1, Durable Object, secret and binding checks, replacing legacy `/health` and `/api/health` routes with temporary aliases. Audit rule DEP-001. | Phase 1 |
| 3 | Access bypass for pane's status paths (Jim approves the Access change). | Phase 2 |
| 4 | Watchdog probing and paging (decision 0023). | Phase 2, the observability project |
| 5 | The deploy service uses the endpoints for auto-rollback (decision 0001 phase 2). | deploy phase 2 |

## Cost at scale

Projects now: 28 (`ls */docs/cost.toml | wc -l`, 2026-12-03), with 13 deployed targets (7 Pages sites and 6 Workers).

| Scale | Projects | Money a month | Tightest free limit | Claude Code effort |
| --- | --- | --- | --- | --- |
| Now | 28 | $0 | Workers Free requests, ~4,000/day (4% of 100,000/day); 1 of 3 cron triggers | Phases 1–2: ~2 threads once, then negligible |
| 5x | 140 | $0 | Workers Free requests, ~20,000/day (20% of 100,000/day); 1 of 3 cron triggers | Same 2 threads once, then negligible |
| 100x | 2,800 | $0 (cadence throttled) or $5/mo (Workers Paid) | Workers Free requests: ~400,000/day at 5-min cadence exceeds 100,000/day | Same 2 threads once; library maintenance ~1 PR/quarter |

Static files cost $0 and use no Workers requests, and `/infoz` on Workers is edge-cached. Cached checks cost at most one D1 or Durable Object read per 30 seconds per isolate. At 100×, rather than leaving the Free plan, the watchdog would throttle to `/readyz` every 30 minutes and `/healthz` daily to stay under the 100,000/day Workers Free cap.

## Downsides

- The static sites' `readyz` only proves the files are there. It can't prove that Auth0 or telemetry work for the user. The watchdog covers those from outside.
- A public `/healthz` shows which checks exist (for example, that a Worker uses D1). That's already visible in the public repo.
- Five endpoints plus `/version.json` is more surface than one. The shared tasks and the crate generate all of them, so no project writes them by hand.
- One more shared library that every Worker depends on. A breaking change to it touches every Worker, so it follows semver and ships with contract tests.

## Alternatives

- **Only `/version.json` (MR !54).** Too thin: it says what's running, not whether it works.
- **Versions inside `/healthz`.** That was this draft's first version. Jim moved them to `/infoz` (14:29 UTC), because a report that changes every call can't be cached, and mixing it with build facts makes it harder to protect.
- **Pages Functions for every site.** Real checks at the edge, but Workers requests and code in every site, for checks a static site doesn't have.
- **One `/status` endpoint.** Simpler, but it mixes "restart me" with "don't send traffic", which the split Kubernetes endpoints exist to keep apart. Jim asked for the Kubernetes set.
- **Signed `/healthz` and `/infoz`.** Jim chose public. Signing them would mean every agent and the watchdog needs a secret for every service, to hide facts that are already public.
