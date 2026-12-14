# pane/cloudflare

Pane's Cloudflare Worker, `jimhillr-pane`, live at
<https://jimhillr-pane.jim-hill-r.workers.dev>. It serves the Dioxus build of
[`../web`](../web) as [Workers static
assets](https://developers.cloudflare.com/workers/static-assets/) and runs
Rust code (workers-rs) only for `/api/*`. Until Phase 3 of the [review
dashboard plan](../docs/plans/2026-11-review-dashboard.md) pane was a
Cloudflare Pages project; the Worker replaces it so pane can have server
routes in Rust.

## How requests are served

| Path | Served by | Counts against the free plan |
| --- | --- | --- |
| `/api/*` | The Worker (`run_worker_first = ["/api/*"]` in `wrangler.toml`) | Yes, 100,000 requests a day |
| Files in the build (`/`, `/data/snapshot.json`, `/reviews/...`) | Static assets | No, free and unlimited |
| Any other path (`/projects/pane`) | `index.html` (`not_found_handling = "single-page-application"`), so the Dioxus router handles it | No |

The routes live in [`src/api.rs`](src/api.rs), free of the Workers runtime so
`cargo test` checks them natively. The Cloudflare Access JWT checks (policy,
claims, and the WebCrypto RS256 check against the team's keys) are shared with
the sites' edge Workers in
[`auth_sdk/edge_flags`](../../auth_sdk/edge_flags/README.md);
[`src/lib.rs`](src/lib.rs) connects them to the runtime. Every `/api/*`
request must pass Access verification before
reaching any route:

| Route | Answer (with verified Access JWT) |
| --- | --- |
| `GET /api/health` | `{"status":"ok"}` |
| Any other `/api/*` | `404` `{"error":"no such API route"}` |

## Cloudflare Access

`jimhillr-pane.jim-hill-r.workers.dev` sits behind Cloudflare Access allowing
only Jim, with a Bypass policy solely for `/version.json` so post-deploy
introspection stays green ([deploy decision 0002](../../deploy/docs/decisions/0002-status-endpoints.md)).
The Access application, policies, and runtime variables are managed in
[`infra`](../../infra/README.md) IaC (never by hand in the dashboard).

As defense in depth, every `/api/*` route verifies `Cf-Access-Jwt-Assertion`
against `https://<ACCESS_TEAM>.cloudflareaccess.com/cdn-cgi/access/certs`
(RS256) and fails closed:

- `503` when `ACCESS_TEAM` or `ACCESS_AUD` is missing, empty, or invalid
- `401` when `Cf-Access-Jwt-Assertion` is missing, malformed, expired,
  not-yet-valid, has the wrong `iss`/`aud`, or fails RS256 JWKS verification
- `403` when optional `ACCESS_ALLOWED_EMAILS` (comma-separated) is set and the
  JWT's `email` is not in the list
- `502` when the Access certs endpoint cannot be reached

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
build, `cargo test` (the routes, Access JWT parsing and claim validation, and
`tests/integration_tests.rs`, which checks `wrangler.toml` stays a free-plan
Worker with static assets and `keep_vars = true`) and [`tests/e2e.rs`](tests/e2e.rs).
The end-to-end test builds the Worker, serves it with `wrangler dev` over a
stand-in assets folder, and checks that pages, data, `/version.json`, and
client-side routes come from the assets while every `/api/*` route fails closed
(`503` without Access vars and `401` when configured without a valid Access
JWT).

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
