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
   `feedback_worker`, `product_db` and `pay_gate` by path. Copy those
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
`Scoreboard`, `Recorder` and `Oddsmaker` Durable Objects and the odds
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
   --table bear_down_odds --table bear_down_odds_current --output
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

### Telemetry Worker (`telemetry-worker`)

#### Why it is shared

Fan feedback ("Disagree? Tell us why") and the page's few usage events go
to the `jimhillr-telemetry` Worker (`web/src/feedback.rs`), which keeps
them in its `telemetry` Analytics Engine dataset keyed by `project`, and a
weekly export copies Bear Down's to the `feedback-data` branch. One Worker
for every project's events is free and saves a deploy and a token per
project.

#### Migration guide

1. Deploy a copy of the `telemetry` project on the new account under a new
   name (its own [isolation guide](../../telemetry/docs/isolation.md) has
   the steps), or drop events and the feedback form.
2. Point `web/src/feedback.rs` at the new Worker's URL, and the
   `live-telemetry-takes-votes` eval in `evals.toml`.
3. Copy Bear Down's rows from the `feedback-data` branch into the new repo;
   events still in the old dataset (kept 3 months) stay behind unless
   exported first with `telemetry-feedback-export.yml`.
4. Move `telemetry-feedback-export.yml` and point it at the new dataset.

Cost after separating: $0 (Workers Free and Analytics Engine's free 100,000
data points a day). Verify: sending feedback from the page answers 202,
and the export finds the new event.
