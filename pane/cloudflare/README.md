# pane/cloudflare

Pane's Cloudflare Worker, `jimhillr-pane`, live at
<https://jimhillr-pane.jim-hill-r.workers.dev>. It serves the Dioxus build of
[`../web`](../web) as [Workers static
assets](https://developers.cloudflare.com/workers/static-assets/) and runs Rust
code (`workers-rs`) first on every request (`run_worker_first = true`) to
enforce fail-closed Cloudflare Access verification across static assets and
`/api/*`. Until Phase 3 of the [review dashboard
plan](../docs/plans/2026-11-review-dashboard.md) pane was a Cloudflare Pages
project; the Worker replaces it so pane can enforce Access in Rust and host
server routes.

## How requests are served

| Path | Served by | Counts against the free plan |
| --- | --- | --- |
| `GET`/`HEAD` `/version.json` | Worker bypasses Access and serves `version.json` from `ASSETS` with `Cache-Control: no-store` | Yes, 100,000 requests a day |
| `/api/*` | Worker verifies Access JWT and routes to [`src/api.rs`](src/api.rs) | Yes, 100,000 requests a day |
| Files in the build (`/`, `/data/snapshot.json`, `/reviews/...`) | Worker verifies Access, then serves from `ASSETS` with `Cache-Control: private, no-store` | Yes (~500/day total, <0.5% of limit) |
| Any other path (`/projects/pane`) | Worker verifies Access, then `ASSETS` serves `index.html` (`not_found_handling = "single-page-application"`) with `Cache-Control: private, no-store` | Yes |

The routes live in [`src/api.rs`](src/api.rs) and the bypass, cookie
fallback, and login-redirect helpers live in [`src/redirect.rs`](src/redirect.rs),
free of the Workers runtime so `cargo test` checks them natively. The
Cloudflare Access JWT checks (policy, claims, 10-minute in-isolate JWKS
caching, and the WebCrypto RS256 check against the team's keys) are shared with
the sites' edge Workers in
[`auth_sdk/edge_flags`](../../auth_sdk/edge_flags/README.md);
[`src/lib.rs`](src/lib.rs) connects them to the runtime. Every `/api/*`
request must pass Access verification before
reaching any route:

| Route | Answer (with verified Access JWT) |
| --- | --- |
| `GET /api/health` | `{"status":"ok"}` |
| `GET /api/v1` | The read-only API's routes ([pane decision 0003](../docs/decisions/0003-traffic-lights-and-read-only-api.md)) |
| `GET /api/v1/checks` | Every repo health check's traffic light (`pane_model::lights::Report`), worked out on each request from the latest report of each workflow in pane's D1 database, and from what the account service answers over its binding ([`src/deletions.rs`](src/deletions.rs)), whether pane's own Worker can read GitHub ([`src/github_light.rs`](src/github_light.rs), asked at most every 5 minutes), whether a live product says `live` or `degraded` at its public `/infoz` ([`src/watched.rs`](src/watched.rs)) and what our own jobs' reports in R2 say ([`job_lights.rs`](../model/src/job_lights.rs)); `missing_data: true` on a red that means a late or missing report |
| `GET /api/v1/checks/<id>` | One check's light, `404` for an unknown slug |
| `GET /api/v1/products` | A row for each product in `pane_model::products::PRODUCTS`: how many things wait for its admin, the oldest due day, whether it is late and where to open them. Asked on each request over Workers RPC (`attention()`, one `PRODUCT_*` binding per product, [standards decision 0055](../../standards/docs/decisions/0055-each-product-stands-on-its-own.md) item 8); counts and dates only, and a product that can't be asked is a row with `answered: false` |
| `GET /api/v1/scale` | The Scale page's numbers from the snapshot (`pane_model::scale::ScalePage`): the suite's cost at each number of users, each product's and service's traffic, and the price files |
| `GET /api/v1/jobs/<job>` | The job engine's latest `free-tier-usage` or `billing-check` report, as the job wrote it to operate's R2 bucket (binding `JOB_REPORTS`), or `requirements`, the eval results the job runner makes every 6 hours; `404` before its first run and for any other name |
| `POST /api/jobs/<job>/run` | Runs one of those jobs now on the job engine (`JOB_ENGINE` binding, [pane decision 0006](../docs/decisions/0006-start-checks-from-pane.md)) and answers when its report is written; JSON only, and only for a person, never a service token. `429` when it ran under a minute ago |
| `GET /api/github/*` | The read-only GitHub allowlist (`src/github_app.rs`) |
| `GET /api/github/ready` | The pull requests whose checks passed and that no person approved yet, `[{"number":2270,"head":"<sha>"}]`, by the merge gate's own record over the `GATE` service binding ([`src/gate.rs`](src/gate.rs)). GitHub's search can't answer it: our gate guards `main`, not GitHub's review rules |
| `GET /api/github/folders/<n>,<n>` | The top-level folders each of up to 50 pull requests changes, `{"2265":{"folders":["pane"]}}` ([`src/folders.rs`](src/folders.rs)); `"more": true` when GitHub lists more files than pane reads (500). One GraphQL read for all of them, up to five when some change over 100 files |
| `GET /api/privacy/requests` | The open privacy@ requests, from the privacy inbox Worker over Workers RPC (`PRIVACY_INBOX` binding, [design_system decision 0005](../../design_system/docs/decisions/0005-privacy-inbox.md)); only for a person, never a service token; `503` without the binding |
| `POST /api/privacy/requests/<id>/close` | Closes one with JSON `{"how": "answered"}` (kept two years) or `{"how": "spam"}` (erased now); same rules |
| Any other `/api/*` | `404` `{"error":"no such API route"}` |

One route skips Access, because a CI job can't sign in to it:

| Route | Answer |
| --- | --- |
| `POST /api/reports` | A health workflow's result from `.github/workflows/pane-report.yml`, proved by the job's GitHub Actions OIDC token (signature, issuer, audience `jimhillr-pane`, repository, `main`, and `pane-report.yml` as the workflow); kept in the D1 database `jhr-db-p1-1c5nk0j4` through `product_db` ([`src/reports.rs`](src/reports.rs), [pane decision 0003](../docs/decisions/0003-traffic-lights-and-read-only-api.md) point 4). `401` without a valid token, `403` for a token from anywhere else, `400` for a body that isn't one of our runs |

## Cloudflare Access

`jimhillr-pane.jim-hill-r.workers.dev` sits behind Cloudflare Access allowing
only Jim, with a Bypass policy only for `/version.json`, so post-deploy
introspection stays green, and `/api/reports`, which checks its own OIDC token ([deploy decision 0002](../../deploy/docs/decisions/0002-status-endpoints.md)).
The Access application, policies, and runtime variables are managed in
[`infra`](../../infra/README.md) IaC (never by hand in the dashboard).

As defense in depth, every request except `GET`/`HEAD` `/version.json` and
`POST /api/reports` verifies
the `Cf-Access-Jwt-Assertion` header (falling back to the `CF_Authorization`
cookie) against `https://<ACCESS_TEAM>.cloudflareaccess.com/cdn-cgi/access/certs`
(RS256) and fails closed:

- `503` when `ACCESS_TEAM` or `ACCESS_AUD` is missing, empty, or invalid
- `302` redirect to `https://<ACCESS_TEAM>.cloudflareaccess.com/cdn-cgi/access/login/<host>`
  on unauthenticated (`401`) `GET`/`HEAD` page and asset requests (outside
  `/api/*` and `/cdn-cgi/access/authorized`)
- `GET`/`HEAD` `/cdn-cgi/access/authorized` verifies the callback `token`
  against JWKS, sets `CF_Authorization` (`HttpOnly; Secure; SameSite=Lax`), and
  redirects to a sanitized relative `redirect_url`
- `401` when an assertion is missing, malformed, expired, not-yet-valid, has
  the wrong `iss`/`aud`, or fails RS256 JWKS verification on `/api/*`, non-GET/HEAD
  requests, or invalid `/cdn-cgi/access/authorized` callbacks
- `403` when optional `ACCESS_ALLOWED_EMAILS` (comma-separated) is set and the
  JWT's `email` is not in the list
- `502` when the Access certs endpoint cannot be reached
- Authenticated static assets and SPA routes are served with
  `Cache-Control: private, no-store` and `Vary: Cookie`

`wrangler.toml` sets `keep_vars = true` so `ACCESS_TEAM`, `ACCESS_AUD`, and
`ACCESS_ALLOWED_EMAILS` managed outside `wrangler.toml` are preserved across
Wrangler deploys. When `infra/scripts/tofu.sh` applies the `cloudflare` stack
in `infra-credentials`, it pushes `pane_access_team` and `pane_access_aud`
straight to the `jimhillr-pane` Worker's plain-text vars; `mise run deploy`
also resolves `ACCESS_AUD` for `ACCESS_DOMAIN` from the Cloudflare Access API
and passes `--var ACCESS_TEAM` and `--var ACCESS_AUD` to `wrangler deploy` with
no manual dashboard copy-paste.

## Prerequisites

Install the tools with mise (see "Dev commands" in the root `AGENTS.md`):
Rust with the `wasm32-unknown-unknown` target, Node, Wrangler and
`worker-build`.

## Building

`mise run release` builds the web app (`mise run release` in `../web`, which
writes `../web/dist/public`) and then the Worker (`worker-build --release`,
which writes `build/worker/`). Both outputs are gitignored.

## Testing

`mise run ci` runs the format check, clippy natively and for wasm, the wasm
build, `cargo test` (the routes, Access JWT parsing and claim validation,
redirect/cookie/bypass rules, and `tests/integration_tests.rs`, which checks
`wrangler.toml` stays a free-plan Worker with `run_worker_first = true` and
`keep_vars = true`) and [`tests/e2e.rs`](tests/e2e.rs). The end-to-end test
builds the Worker, serves it with `wrangler dev` over a stand-in assets folder,
and checks that `GET /version.json` bypasses Access while unconfigured runs fail
closed `503` across pages, `/data/snapshot.json`, client-side routes, and
`/api/*`, and configured runs redirect unauthenticated page/asset requests
(`302` to Cloudflare Access login) while `/api/*` and `/cdn-cgi/access/authorized`
fail closed (`401`).

## Deploying

Pushes to `main` deploy pane on every push (`# deploy-on-every-push` in
`mise.toml`, since its snapshot reads the whole repo). `mise run deploy`
builds as above, checks the Workers budget with
`standards/scripts/free-tiers.sh worker` and runs `wrangler deploy`, which
uploads the Worker and the assets together. CI deploys with the
`CLOUDFLARE_API_TOKEN` (Infra Mint's deploy token, which has Workers Scripts
Write) and `CLOUDFLARE_ACCOUNT_ID` secrets.

To run it locally after `mise run release`, use `mise run dev`
(`wrangler dev`).

## Cost

$0 a month on the Workers Free plan; see [`../docs/cost.toml`](../docs/cost.toml).

## Links

- [Workers static assets](https://developers.cloudflare.com/workers/static-assets/)
- [workers-rs](https://github.com/cloudflare/workers-rs)
- [Wrangler](https://developers.cloudflare.com/workers/wrangler/)
