# bear_down: isolation

How Bear Down would work outside this repository, and what it shares with
other projects ([project isolation](../../standards/docs/project-isolation.md)).

## Moving out

Bear Down is a Rust workspace (`core`, `cli`), a Dioxus web app (`web`)
deployed as a Cloudflare Pages site (`cloudflare`), and the live scoreboard
Worker (`live`). A copy of this folder needs:

1. **Tasks.** Each `mise.toml` includes a shared task file:
   `standards/tasks/rust.toml` (this folder), `dioxus-web.toml` (`web`),
   `cloudflare-pages.toml` (`cloudflare`) and `cloudflare-worker.toml`
   (`live`). Copy those files into the new repo, or inline their tasks, along
   with the scripts they call from `standards/scripts/` (the free-tier guard
   before each deploy and `evals.sh` for the smoke tests).
2. **Path dependencies.** `web` uses `design_system_dioxus` and `cli` uses
   `design_system_privacy` by path (`../../design_system/...`). `live` uses
   `feedback_worker`, `product_db`, `pay_gate` and three `auth_sdk` crates (`authz`, `access_ui`, `token_check`) by path. Copy those
   crates alongside, or depend on a published or git-pinned version.
3. **Workflows.** CI and deploys run from the shared
   `.github/workflows/pull-request-ci.yml`, `push-main.yml` and Weekly CD,
   so a new repo needs one workflow that runs `mise run ci` on pull requests
   and `mise run deploy` on `main` for each of `bear_down`, `web`,
   `cloudflare` and `live`, plus a nightly deploy of `cloudflare` (the guide
   is rebuilt from new results each night). Two workflows belong to Bear
   Down and move with it: `bear-down-gameday.yml` (hourly game-day rebuilds,
   [decision 0015](decisions/0015-live-data-apart-from-the-simulation.md))
   and `telemetry-feedback-export.yml` with `standards/scripts/feedback.sh`
   (the weekly export of fan feedback to the `feedback-data` branch).
4. **Secrets.** `CLOUDFLARE_API_TOKEN` and `CLOUDFLARE_ACCOUNT_ID` in the new
   repo (see the Cloudflare account below). The live Worker's
   `BALLDONTLIE_API_KEY` is a Worker secret, not a repo secret: the key's
   owner pastes it again on the new account
   ([runbook](../../standards/docs/runbooks/add-balldontlie-key.md)).
5. **Badges, data and evals.** The README's eval coverage badge points at
   this repo's `evals-results` branch; remove it or point it at the new
   repo's own results. `evals.toml` needs the `evals` CLI. Game data comes
   from nflverse's public releases, downloaded by the CLI, so nothing moves.

Nothing else in this repo depends on Bear Down's code.

## Shared resources

### Cloudflare account (`cloudflare-account`)

#### Why it is shared

Every project's Workers and Pages run in one free Cloudflare account, so
there is one deploy token to mint and rotate and one set of free-tier
budgets to guard. Bear Down owns the Pages project `jimhillr-bear-down`
and the live Worker (`live/`, named by a resource ID) with its
`Scoreboard`, `Recorder`, `Oddsmaker`, `Injuries` and `Visits` Durable Objects and the odds
Container and its own D1 database `jimhillr-bear-down`
(the published record, [decision 0016](decisions/0016-track-record-in-bear-downs-own-database.md),
and the newest computations' odds,
[decision 0019](decisions/0019-odds-computed-on-events-served-by-the-api.md)),
on Workers Paid. The live Worker's daily cap (300,000 requests, and
6,000 for any one client) keeps its worst month inside the Cloudflare
budget's $5 alert ([decision 0015](decisions/0015-live-data-apart-from-the-simulation.md#amendment-2026-12-23-the-cap-on-workers-paid)).

Both are served from the account's `jimhillr.com` zone (infra's
`zones.rs`): the site at `bear-down.jimhillr.com` (a Pages custom domain)
and the live scores at its API host `api.bear-down.jimhillr.com` (a
Workers custom domain), behind the zone's one free rate limiting rule (infra's
`rate_limit.rs`: an IP that sends it more than 20 requests in 10 seconds
is blocked for 10 seconds). A Workers route
(infra's `worker_paths.rs`) sends `bear-down.jimhillr.com/api/*` to the live
Worker, for feedback on the page's own origin, under the same rule. The zone is
shared with every other `*.jimhillr.com` project, and the old
`jimhillr-bear-down.pages.dev` address still answers.

#### Migration guide

1. Create a free Cloudflare account for the new owner (no payment method),
   and add the new owner's domain to it as a zone.
2. Create an API token for that account only, with Pages:Edit and Workers
   Scripts:Edit and D1:Edit (and Zone DNS:Edit on the new zone for the
   custom domains).
3. Set `CLOUDFLARE_API_TOKEN` and `CLOUDFLARE_ACCOUNT_ID` as secrets in the
   new repo.
4. Export the record and the odds first: `wrangler d1 export
   jimhillr-bear-down --remote --no-schema --table bear_down_record
   --table bear_down_odds --table bear_down_odds_current
   --table bear_down_appointments --table bear_down_access_history
   --table bear_down_flag_states --table bear_down_flag_users
   --table bear_down_flag_history --output
   bear-down.sql` on the old account (rows only: the new account's
   migrations make the tables and their triggers). Deploy `live`
   (`mise run deploy` in `live`; the Durable Objects come from the `v1`
   and `v2` migrations, and the deploy creates `jimhillr-bear-down` and
   applies `live/migrations/`), then load the rows with `wrangler d1
   execute jimhillr-bear-down --remote --file bear-down.sql` on the new
   account, have the key's owner add
   `BALLDONTLIE_API_KEY`, and point a host on the new domain at it. Change
   `ALLOWED_ORIGIN` in `live/wrangler.toml` to the new site's origin.
5. Point the page's live scores URL (`web/src/live.rs`) at the new host,
   then deploy `cloudflare`, which creates `jimhillr-bear-down` on the new
   account (rename it to the new owner's naming), and add the site's custom
   domain.
6. Add a rate limiting rule for the new live host, like the one on
   `api.bear-down.jimhillr.com` (20 requests per IP in 10 seconds).
   Add a Workers route from the new site's `/api/*` to the live Worker, and
   export the `feedback` and `exposures` tables with the record in step 4.
7. Update `DEPLOY_URL` in `cloudflare/mise.toml` and `live/mise.toml`, and
   the URLs in `evals.toml`.
8. Keep redirects from `bear-down.jimhillr.com` and
   `api.bear-down.jimhillr.com` for a while (SUB-006 in
   [subdomains](../../standards/docs/subdomains.md)), then retire the old
   Pages project, Worker and hosts in `standards/resources.toml`.

Cost after separating: $0 (Pages Free: 500 builds a month, but deploys are
direct uploads; Workers Free: 100,000 requests a day; one SQLite Durable
Object on the free plan; a zone's first rate limiting rule is free). Data:
the scoreboard keeps only the current week's scores, which the new Worker
fetches again at its first alarm; the record and the odds move with the
export in step 4 (the record about 1 MB a season, the odds about 1 MB a
computation and about 30 MB in all, since only the newest 30 are kept; D1
Free holds 5 GB).
Load `bear_down_odds` before `bear_down_odds_current`, as the export
does, since the current key may name only a whole computation. Verify: `mise run
evals` passes against the new URLs, and `/live/scoreboard.json` on the new
host says `"format":"bear-down-live/1"`, and
`wrangler d1 execute jimhillr-bear-down --remote --command "SELECT
COUNT(*) FROM bear_down_record"` and `"SELECT COUNT(*) FROM
bear_down_odds"` give the same counts on both accounts, and `"SELECT
inputs FROM bear_down_odds_current"` the same key.

### Auth0 tenant (`auth0-tenant`)

#### Why it is shared

Bear Down's admins and testers sign in with the one jimhillr Auth0 account
(decision 0027), on the free plan's 25,000 monthly active users. Fans never
sign in. The live Worker checks each token against the tenant's public keys
(`AUTH0_ISSUER` and `AUTH0_AUDIENCE` in `live/wrangler.toml`); who is an
admin or a tester is in Bear Down's own database, not in Auth0. The tenant
holds an API (`bear-down-manage`) and an application (`Bear Down`) for it,
both from infra's `auth0` stack (`management_apis` in
`infra/src/stacks/mod.rs`). Only
[the admin's page](../admin/README.md) has a Sign in button.

#### Migration guide

1. Create a free Auth0 tenant for the new owner.
2. Create an API with the identifier in `AUTH0_AUDIENCE`, a Single Page
   Application allowed only on the site's origin, and the Post-Login Action
   that puts a verified email in the API's tokens (infra's `auth0` stack).
3. Set the Worker's `AUTH0_ISSUER` to the new tenant, and `AUTH0_DOMAIN` and
   `CLIENT_ID` in `admin/src/session.rs` to its address and the new
   application's client ID.
4. Export the accounts and import them into the new tenant
   ([auth0-user-export](../../auth_sdk/docs/runbooks/auth0-user-export.md)),
   keeping their user IDs, which the exported appointments and flags name.

Cost after separating: $0 (free plan). Verify: `/api/me` answers 401 with no
token, and an admin's token gets their rights.

### Telemetry Worker (`telemetry-worker`)

#### Why it is shared

Nothing the page sends goes there any more: since 2026-12-24 fan feedback
and exposures go to Bear Down's own live Worker and database
(`live/src/fans.rs`). What the page sent before then is still in the
`jimhillr-telemetry` Worker's `telemetry` Analytics Engine dataset for its
90 days, and the weekly export copies its counts to the `feedback-data`
branch. The [weekly summary to-do](../issues/user-feedback-phase-7-arm-summary.md)
moves the export to our own tables and ends this sharing.

#### Migration guide

1. Copy Bear Down's rows from the `feedback-data` branch into the new repo;
   events still in the old dataset (kept 3 months) stay behind unless
   exported first with `telemetry-feedback-export.yml`.

Cost after separating: $0. Verify: sending feedback from the page answers
202.
