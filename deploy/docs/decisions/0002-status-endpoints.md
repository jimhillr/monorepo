# 0002. Every deployed thing answers /livez, /readyz, /startupz and /healthz

- Status: Proposed. Jim asked for it on 2026-11-29 14:25 UTC, and chose "Public, cached and rate-limited" for the deep `/healthz` on a decision card at 14:28 UTC (point 7). The rest is accepted when Jim approves this MR.
- Date: 2026-11-29
- Deciders: Jim
- Number: project-local, like forge/docs/decisions
- Builds on: [0001](0001-deploy-domain.md) (deploy owns post-deploy checks, auto-rollback and pins), the `/version.json` rule in [../../AGENTS.md](../../AGENTS.md) (MR !54), standards decision 0023 (watchdog and paging), decision 0021 (products are separate companies)

## Context

Jim, 2026-11-29: "All deployments should include the deployed sha and time of deploy somewhere in the app/service so that agents can introspect a live app/service when debugging issues." MR !54 does that with `/version.json`. Then: "I'd like this rolled into a more significant design around status. All deployed things should have liveZ and readyZ and startupZ per kubernetes standards. But on top of that we should have a healthZ endpoint which includes a deep status including versions and such."

What we deploy today: seven Cloudflare Pages sites (static files), three Workers that serve only code (`telemetry`, `tofu_state`, `forge/merger`), and one Worker with static assets (`pane`, behind Cloudflare Access). There is no Kubernetes. Probes come from three places: the post-deploy check in CD, the observability watchdog (decision 0023), and agents debugging.

Kubernetes conventions we follow: `/livez` and `/readyz` answer `200` with `ok` when healthy and a non-2xx code otherwise. `?verbose` lists each check as `[+]name ok` or `[-]name failed`, and `/readyz/<check>` runs one check (the kube-apiserver style). A startup probe has no fixed path in Kubernetes, so `/startupz` is our name for it, built the same way. Kubernetes deprecated its own `/healthz` in favour of the split endpoints. We keep the name for the deep report Jim asked for, which Kubernetes doesn't have.

## Decision

1. **Every deployed app and service answers four paths at its production URL, with no sign-in** (see point 7):

   | Path | Meaning | Healthy | Unhealthy | Cost of one call |
   | --- | --- | --- | --- | --- |
   | `/livez` | The process can answer at all. It never checks a dependency, so a database outage never looks like "restart me". | `200 ok` | `503` | No I/O |
   | `/readyz` | It can serve real traffic now: its critical dependencies answer and its required config and secrets are present. | `200 ok` | `503`, with failing checks named under `?verbose` | Cheap checks only, cached 30 s |
   | `/startupz` | Startup finished: the deploy completed and one-time init (migrations applied, config parsed) succeeded. Probes wait on it before trusting `/livez`. | `200 ok` | `503` | No I/O after the first success |
   | `/healthz` | The deep report, as JSON: what is running, every check, and what it depends on. | `200` when `status` is `pass` or `warn` | `503` when `fail` | Every check, cached 30 s |

   All four send `Cache-Control: no-store`. `/livez`, `/readyz` and `/startupz` support `?verbose` and `/<path>/<check>` like Kubernetes.

2. **`/healthz` uses the IETF health check format** (`application/health+json`, draft-inadarei-api-health-check), so standard tools can read it, with our version fields added:

   ```json
   {
     "status": "pass",
     "serviceId": "telemetry",
     "version": "0.3.0",
     "releaseId": "<full commit SHA>",
     "deployed_at": "2026-11-29T02:18:48Z",
     "run": "<CI run URL>",
     "plane": "shared", "kind": "service",
     "checks": {
       "d1:responseTime": [{"componentType": "datastore", "observedValue": 4, "observedUnit": "ms", "status": "pass", "time": "..."}],
       "secret:MERGE_TOKEN": [{"componentType": "config", "status": "pass"}],
       "uptime": [{"componentType": "system", "observedValue": 812, "observedUnit": "s", "status": "pass"}]
     },
     "dependencies": {
       "runtime": {"compatibility_date": "2026-11-01", "worker": "0.9.0"},
       "crates": {"serde_json": "1.0.154"},
       "services": [{"name": "auth0", "healthz": null}, {"name": "telemetry", "healthz": "https://jimhillr-telemetry.jim-hill-r.workers.dev/healthz"}]
     },
     "links": {"version": "/version.json", "repo": "<tree URL at releaseId>"}
   }
   ```

   `status` is the worst check: `pass`, `warn` (degraded but serving, such as a quota above 80%) or `fail`. Check names follow the draft's `component:measurement` form. `/version.json` from !54 stays as the small stable file the deploy writes, and `/healthz` repeats its fields.

3. **Static sites (Pages and game web builds) use static files, not Functions.** The deploy writes `livez`, `readyz` and `startupz` (each `ok`), `healthz` (the JSON above, with `checks` limited to the build and deploy facts) and `version.json` into the upload. It also adds `_headers` rules giving the extensionless files their content types and `no-store`. A file that exists after a successful upload is exactly what "live, ready and started" means for a static site. Static files cost $0 and use no Workers requests, where a Pages Function would count against the Free plan's 100,000 a day and add code to every site. A site's `healthz` lists the services it calls from the browser (Auth0, telemetry) under `dependencies.services`, and the watchdog checks those itself (point 6).

4. **Workers serve them in code, from one shared library.** A new shared-plane library crate, `status` (`jimhillr_status`), gives a workers-rs Worker a router hook for the four paths. The Worker registers its checks (`d1`, `secret`, `kv`, `analytics_engine`, `upstream`), and the library adds the build facts. Those are the `DEPLOY_*` vars from !54, plus a dependency list the build embeds from `Cargo.lock`. The library has no network or service of its own, so it's a library, not a shared service (decision 0021). `pane`'s static assets get the files from point 3, and its Worker serves `/readyz` and `/healthz` so its D1 and Access checks are real.

5. **The deploy checks them.** CD's post-deploy step (today the "Check live version.json" step in `mise-projects.yml` and `tofu-state-deploy.yml`, later the deploy service's Workflow) waits for `/startupz`, then requires `/readyz` to be `200` and `/healthz` to show `releaseId` equal to the deployed commit and `status` other than `fail`. Under decision 0001 point 8, a failure triggers the auto-rollback and the pin. Until the deploy service exists, the job fails and Jim can roll back by hand as today.

6. **The watchdog watches them** (standards decision 0023). Every 5 minutes it reads each target's `/readyz`, plus `/healthz` hourly, and each third-party dependency a `healthz` lists. It pages through the existing incident path when a target fails twice in a row, or goes `warn` for an hour. That's about 10 targets × 288 checks a day, about 3,000 Workers requests, or 3% of the Free plan's daily 100,000. It uses one of the account's 3 budgeted cron triggers.

7. **Public, but safe to be public** (Jim, 2026-11-29 14:28 UTC: "Public, cached and rate-limited"):
   - Nothing secret appears: no secret values, no internal error text (checks report `fail` with a short fixed reason), no user data, no account IDs. Secrets are reported only as present or missing.
   - Versions and dependencies are already public, because the repository is public, so showing which commit is live adds nothing an attacker couldn't read from git. Known-vulnerable dependencies are fixed through the risk domain's osv-scanner gate, not hidden.
   - Deep checks are cached for 30 seconds per isolate and the path is rate-limited, so a flood of `/healthz` calls can't burn D1 or Workers quotas.
   - A site behind Cloudflare Access gets an Access bypass for exactly these five paths, as an `infra` change Jim approves (decision 0010).

8. **New projects ship with it.** The shared deploy tasks write the static files. A new Worker uses the `status` crate in its first PR, and the post-deploy check fails a deploy that lacks the endpoints. `deploy/AGENTS.md` states the rule, and the audit gains a check that every Worker project depends on the `status` crate (DEP-001).

## Phases

| Phase | What | Depends on |
| --- | --- | --- |
| 1 | Static files for every Pages site and game. The post-deploy check reads `/healthz` and `/readyz`. | !54 merged |
| 2 | The `status` crate, used by `telemetry`, `tofu_state`, `forge/merger` and `pane`, with real D1, secret and binding checks. Audit rule DEP-001. | Phase 1 |
| 3 | Access bypass for pane's five paths (Jim approves the Access change). | Phase 2 |
| 4 | Watchdog probing and paging (decision 0023). | Phase 2, the observability project |
| 5 | The deploy service uses the endpoints for auto-rollback (decision 0001 phase 2). | deploy phase 2 |

## Cost

$0 on every free tier. Static files use no Workers requests. Worker probes, about 3,000 a day, are 3% of Workers Free's daily requests, and cached readiness checks cost at most one D1 read per 30 seconds per isolate. The watchdog takes 1 of the 3 budgeted cron triggers. At 5× the projects, that's about 15,000 requests a day (15%). At 100×, it's about 300,000 a day, over the Free limit, so the watchdog would then probe `/readyz` every 30 minutes and `/healthz` daily. Claude Code effort: phases 1 and 2 are each about one thread.

## Downsides

- The static sites' `readyz` only proves the files are there. It can't prove that Auth0 or telemetry work for the user. The watchdog covers those from outside.
- A public `/healthz` shows which checks exist (for example, that a Worker uses D1). That's already visible in the public repo.
- One more shared library that every Worker depends on. A breaking change to it touches every Worker, so it follows semver and ships with contract tests.

## Alternatives

- **Only `/version.json` (MR !54).** Too thin: it says what's running, not whether it works.
- **Pages Functions for every site.** Real checks at the edge, but Workers requests and code in every site, for checks a static site doesn't have.
- **One `/status` endpoint.** Simpler, but it mixes "restart me" with "don't send traffic", which the split Kubernetes endpoints exist to keep apart. Jim asked for the Kubernetes set.
- **Signed `/healthz`.** Jim chose public instead. It's safer against reconnaissance, but agents and the watchdog would need a secret for every service, and the facts it hides are already public.
