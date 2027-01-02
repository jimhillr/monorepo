# bear_down/live

Bear Down's live scoreboard: phase 2 of the
[real-time plan](../docs/plans/2026-12-real-time.md), under
[decision 0015](../docs/decisions/0015-live-data-apart-from-the-simulation.md).
A Rust Worker (workers-rs) with one SQLite-backed Durable Object.

**Deployed** by Push Main CI/CD (the Worker name in
[wrangler.toml](wrangler.toml) is a resource ID); the page reads it on
Bear Down's API host <https://api.bear-down.jimhillr.com> (a Workers
custom domain from infra's `zones.rs`, cost decision 0005 point 9). Live
scores need the BALLDONTLIE key ([runbook](../../standards/docs/runbooks/add-balldontlie-key.md));
without it the file says `no_source`. What's left is in
[the real-time to-dos](../issues/README.md#real-time).

## What it does

- **One poller.** The `Scoreboard` Durable Object is the only thing that
  calls a score source. It polls about every 10 seconds while a game is on
  and otherwise sleeps until ten minutes before the next kickoff (at most 6
  hours), on Durable Object alarms. No Cron Trigger, KV or R2.
- **No server can stop it by going silent.** A score source, Turnstile or
  the site that hasn't answered in full in 8 seconds has failed
  (`src/deadline.rs`, PERF-401): the last scores stay with their age, and
  the next poll is set as usual.
- **Our own format.** Each source's reply becomes a
  [`bear-down-live/1`](../docs/live-format.md) file, so the page never sees
  a vendor's format and swapping sources changes one adapter
  (`src/source.rs`).
- **`GET /v1/live/scoreboard.json`** serves that file with when it was
  fetched, from which source, and `next_poll_seconds`, to Bear Down's own
  page only (see [Who may read it](#who-may-read-it)).
- **`POST /v1/live/first`** answers a page that has just opened in one
  trip (PERF-304, `src/first.rs`): it sends the site passes it keeps, or a
  Turnstile token, as `text/plain` so the browser asks no permission first,
  and gets `pass` (the one to go on with), `cards` (each game's score in
  the words its card shows) and `scores` (the file). A small script in the
  page asks before the app has loaded (`web/public/first-score.js`). The
  checks and limits are those of the two routes it stands for. When none of
  its passes works and it says `"unchecked": true`, it still gets `cards`
  and `scores`, without a `pass`, so **the first score never waits for the
  visitor check**
  ([cost decision 0007](../../cost/docs/decisions/0007-first-answer-before-the-visitor-check.md)).
  A client gets 12 of those an hour and 60 a UTC day, only when `Origin` is
  the site and `Sec-Fetch-Site` is `same-site`, and only under 80% of the
  daily cap. Past that it is `403 site_only`, and the page runs the check
  first. The `FIRST_LIMITER` binding refuses an address past 20 a minute
  before the object is asked.
- **`GET /v1/live/socket`** pushes that file over a WebSocket after every
  poll, so a visit costs a few requests instead of 240 an hour
  ([cost decision 0006](../../cost/docs/decisions/0006-site-only-apis-bounded-per-client.md)
  point 5, `src/push.rs`, `src/glue/push.rs`). The page offers the
  subprotocols `bear-down-live.1` and its site pass, and `Origin` must be
  the site. One client gets 6 sockets and 30 connects an hour, everyone
  20,000. Sockets are open only while a game is on, for an hour each (then
  the page reconnects with a fresh pass), and one that sends anything is
  closed. The object holds them with the Hibernation API, so it can sleep
  while fans are connected. The daily cap counts connects, never pushes.
  The `LIVE_PUSH` var is the switch: `off` (404, every page polls), `try`
  (only a page opened with `?push=on` uses it; the setting until
  [push is proven on a game day](../issues/live-push-turn-on.md)) or `on`.
- **`GET /live/scoreboard.json`**, the old open address, is closed: it
  answers `403 site_only` like any call without a pass (`LEGACY_OPEN` is
  `false`, and stays so: BALLDONTLIE's terms forbid an open feed).
- **Finals are cross-checked.** With a `SECOND_SOURCE` set, a final is
  asked of the second source (at most once a minute) and marked
  `confirmed` or `disputed` (`src/crosscheck.rs`).
- **A hard daily cap.** At most 300,000 requests a UTC day are served;
  then the file says `paused` with no scores until midnight UTC, and the
  page keeps its kickoff clock (`src/budget.rs`). The count is kept in
  memory and written at most once a minute. Past 80% of the cap every
  page is told to ask once a minute instead of every 15 seconds.
- **Limits just above what the page needs.** The page reads 4 times a
  minute. One pass gets 6 calls a minute (`src/gate.rs`); one client (an
  IP address, or an IPv6 /64) gets 30 files a minute, 6,000 a UTC day and
  60 new site passes an hour: six screens, a busy home or a small bar, with
  room for reloads. Its answers without a pass have their own count (above).
  Too fast gets `429 slow_down`; past its day
  only that client is told `paused` (`src/clients.rs`, counted by
  `pay_gate`'s [limits](../../pay/gate/src/limits.rs)). The Durable Object
  counts a salted hash of the address in memory only, with a new random
  salt each UTC day, and never keeps the address.
- **Nothing about any one fan.** No cookies, no identifiers, Workers Logs off,
  and the Worker logs only a source's own failures and the record's (the site or the database not answering).
- **The published record** (BEAR-016,
  [decision 0016](../docs/decisions/0016-track-record-in-bear-downs-own-database.md)).
  The `Recorder` Durable Object looks at the site every 15 minutes and,
  when it shows a new build, keeps all 32 guides' odds as one row in Bear
  Down's own D1 database (`jimhillr-bear-down`, binding `DB`), which
  triggers keep append-only. The Worker never serves the rows: the site's
  deploy reads them from D1 with its own token and scores them into
  `record.json`, and `/version.json`, which the deploy reads after it
  ships, wakes the recorder ([format](../docs/rooting-json.md#the-record)).
  The table is `src/record.rs`, and `migrations/0001_bear_down_record.sql`
  is its migration, which a test keeps equal and the deploy applies.
- **The odds API** (decision 0019 points 3 to 5): the site's release step
  adds every computation's 32 guides to `bear_down_odds` and names the
  current one in `bear_down_odds_current`, with the SQL in
  `bear_down_core::odds` and its own token. The tables and read queries are
  in `src/odds.rs` (`migrations/0002_bear_down_odds.sql`; tests run them on
  SQLite and check `EXPLAIN QUERY PLAN`). `GET /v1/odds/<team>.json` serves
  the current key's guide (`Cache-Control: private, max-age=30`) and
  `GET /v1/odds/<team>/<inputs>.json` serves a past key
  (`Cache-Control: private, max-age=86400, immutable`), both with `ETag`
  set to the key (`If-None-Match` -> `304`), gated by a valid site pass
  (verified via the `Scoreboard` Durable Object's `/check` without spending
  the scoreboard's daily budget), and never answering a `provisional` row.
  The table keeps the newest 30 computations (`KEEP` in `src/odds.rs`),
  about three days of them, and always the current and the provisional
  one: triggers (`migrations/0008_bear_down_odds_bounded.sql`) remove the
  older ones when a new key is named, and an older key answers `404`. What
  each build published stays in the record for good.
- **Provisional odds for our own page** (fast-guide-refresh step 4,
  decision 0019 point 5). When a final both sources agree on (`confirmed`)
  is still missing from nflverse's `games.csv`, the `Scoreboard` hands its
  score to the `Oddsmaker` and the Container simulates with it. Those 32
  guides list the game in `provisional`, carry a provisional key nflverse's
  own `games.csv` never makes, and are written as `provisional` rows named
  by `bear_down_odds_provisional`, never by the current key
  (`migrations/0004_bear_down_odds_provisional.sql`, triggers allowing only
  a whole provisional computation). `GET /v1/site/odds/<team>.json`, the
  route the page reads, serves them while they are newer than the current
  key, and the current guide otherwise, so nflverse's final replaces them as
  soon as it is in. It is site-only for good: the score came from
  BALLDONTLIE. **It fires only once a second source exists:** production
  has no `SECOND_SOURCE`, so no final is ever `confirmed` and the route
  serves the current guide (see [Sources](#sources)).
- **The Oddsmaker** (decision 0019 point 7,
  [plan](../docs/plans/2026-12-odds-compute-on-final.md)): when a poll
  moves a game to final, the `Scoreboard` hands its nflverse id to the one
  `Oddsmaker` Durable Object, which keeps the pending finals and, on its
  own alarm (2, 5, 10, 20 and 30 minutes after the final, then hourly up
  to 6 hours), starts the odds Container (`bear_down compute serve`), asks
  it for a computation, checks the answer and writes a new key to D1 as
  one batch through the `DB` binding. It logs only counts. `ODDS_SEAT`
  switches it: `container` since phase 3, or `off` so finals aren't handed
  off (`src/oddsmaker.rs`, `src/glue/oddsmaker.rs`). The Container runs on
  Durable Object scheduling: the `Oddsmaker` starts the image named `odds`
  in `wrangler.toml` on `standard-4`. The first `Oddsmaker`'s namespace
  was renamed `RetiredOddsmaker` (migration `v4`) and deleted (`v6`):
  on this Worker no Container application was ever bound to it.
- **The morning's injury reports** (BEAR-020, `src/injuries.rs`,
  [format](../docs/injuries-json.md#every-morning)). From September to
  February the `Injuries` Durable Object asks the odds Container for the
  injuries page at 07:15 UTC, soon after nflverse updates, and hourly to
  12:15 until that day's update is in. It asks through the `Oddsmaker`, the
  Container's only caller, computes no odds and deploys nothing. `GET
  /api/injuries` on the site's own host hands the last good one to
  `/injuries`; `204` when there is none.
- **The standings between deploys** (BEAR-019, `src/standings.rs`,
  [how](../docs/rooting-json.md#between-deploys)). Once a try finds a final
  in nflverse's games, and with each morning's injury reports, the
  `Oddsmaker` asks the Container for the standings page and the season's
  finals and keeps them. `GET /api/standings` and `GET /api/results` on the
  site's own host hand them to `/standings` and to the live playoff
  picture; `204` when there are none.
- **The stats and matchups between deploys** (BEAR-021, BEAR-027,
  `src/pages.rs`, [how](../docs/rooting-json.md#stats-and-matchups)). With
  each morning's injury reports the `Oddsmaker` also asks for every stats
  page and every matchups page, and for the matchups again once a try finds
  a final. It keeps all of a section's pages or none. `GET /api/stats`,
  `GET /api/stats/CHI` and the same under `/api/matchups`, on the site's own
  host, hand each page its own; `204` when there is none.
- **What fans send** (`src/fans.rs`), on the site's own origin: a Workers
  route (infra's `worker_paths.rs`) sends only `bear-down.jimhillr.com/api/*`
  here, and Pages serves the rest. `POST /api/feedback` is the shared
  [feedback route](../../feedback/README.md#the-form-and-the-route) for
  product `bear-down`, topic `verdict`. `POST /api/exposure` takes
  `{"arm","season","week","team"}` (`team` always, the Bears too) and
  adds one to that day's count, with no row for the visit. Both answer 202,
  keep nothing from synthetic traffic, are limited per address, and stop for
  the day (503) at half the database's daily rows, so the record keeps its
  own. Tables: `migrations/0005_bear_down_feedback.sql`. Feedback is
  deleted 2 years after it was sent (90 days for what was sent before
  2026-12-28, when the page said so), as the
  [privacy page](../docs/privacy.toml) promises: the `Recorder`, awake every
  15 minutes anyway, sweeps on its first look of a UTC day, 200 rows a step
  within the fans' share of the day's writes, and a sweep that didn't
  finish goes on at the next look. The exposure counts stay. The page has
  sent here since 2026-12-24 (`web/src/feedback.rs`).
- **How many people visit** (`src/visits.rs`,
  [decision 0023](../docs/decisions/0023-count-visitors-without-tracking.md)).
  Each page load posts `{"starts":true}` or `false` to `/api/visit` on the
  site's own origin, and the `Visits` Durable Object counts the UTC day's
  different visitors and its visits. It keeps a salted sketch until
  midnight UTC, then two numbers a day for 800 days, and never an address,
  a browser name or an id. `GET /api/traffic` answers the counts to the
  admin: today so far, each finished day, and the last 30 days with the
  visitors as a range. `GET /api/problems` says how many finished days are kept.
- **The admin's routes** (`src/staff.rs`, [auth_sdk decision 0007](../../auth_sdk/docs/decisions/0007-per-user-flags-and-personas.md)),
  on the site's own origin: `/api/me`, `/api/access/request`, and for the
  admin only `/api/access` and `/api/flags`. They need a jimhillr sign-in
  token for Bear Down's API; who may do what is `../authz/` and the
  `bear_down_*` access and flag tables (`migrations/0006_bear_down_staff.sql` and `0007`). They keep a
  person's email only until their request for access is answered, or for 30
  days when nobody answers it (the `Recorder`'s daily sweep).
  The first admin is whoever signs in with the owner's verified email, the
  `AUTHZ_BOOTSTRAP_ADMIN` secret, which each deploy sets
  ([runbook](../../standards/docs/runbooks/bootstrap-first-admin.md)); with
  `/api/access/owner` the owner gets back in when no admin can sign in.
  `tests/e2e.rs` signs in for real, with a stand-in tenant. Fans never sign
  in; only [the admin's page](../admin/README.md) calls these. On the
  API host, `GET /v1/flags` says which flags are on for the caller, or for
  everyone when they aren't signed in.
- `/livez`, `/readyz`, `/healthz`, `/startupz`, `/version.json` and
  `/infoz`, open to anyone. `/infoz` says `live` or `degraded` and never why
  ([security rule 12](../../standards/docs/security.md#rules)), and
  `odds_inputs`, read by the game-day workflow's `bear_down stale --current`.
- **`GET /api/problems`**, on the site's own origin, for the admin only:
  [what is wrong](#what-is-wrong-right-now), the Worker's settings, and
  `feedback_swept_on`, the UTC date the last daily sweep (old feedback and
  unanswered requests for access) finished, `odds_seat`, `odds_tally`: the
  Oddsmaker's counts, how many finals are pending, the Container's seconds
  and how long each of the last 32 finals took to reach the odds, and when
  the kept standings, stats and matchups were read, `injuries`: when the kept report was read
  and when the next look is due, and `reply_check`, below. No game or score.

## Checking the adapter on real games

Every poll, the `Scoreboard` also checks what the adapter made of the real
reply (`src/reply_check.rs`), and `GET /api/problems` says the counts under
`reply_check`, so a game day proves the adapter with nobody watching:

- `unreadable`, `unknown`, `contradictions`, `finals.differ` and
  `finals.not_adding_up` are 0 or empty when all is well: replies it
  couldn't read, state words it doesn't know, status texts that say
  something else than our state, finals that differ from nflverse's score
  and finals whose quarters don't sum to it.
- `finals.agree`: finals with nflverse's score, compared once our current
  guide has them.
- `periods_differ`: games whose status text named another quarter than the
  latest one with a score. Not a fault: the page goes by the text, and the
  count says whether the source fills a quarter's score at its first snap or
  its first points.
- `states`: how many games were seen in each state. `starts`: seconds from
  each kickoff to the first poll that showed the game on. `shapes`: the
  status texts, each run of digits as `#`.

It names no game, team, score or clock time, because the source's terms
allow no feed (BEAR-T14).

Its first game day, Friday 2026-12-25, had all of these at 0 or empty. The
status texts it saw are the ones in [the fixture](fixtures/README.md), and the
delays from kickoff are in the [format](../docs/live-format.md#when-a-game-starts).

## Who may read it

The scores are for Bear Down's page only, never sold by 402
([cost decision 0005](../../cost/docs/decisions/0005-product-api-access-and-endpoint-revenue.md)).
BALLDONTLIE's [terms](https://www.balldontlie.io/terms) (section 6) required
that until 2026-12-20. They now allow a feed, so it is our own choice until
Jim decides ([to-do](../../cost/issues/balldontlie-terms-allow-resale.md)).

The first answer on a page needs no pass, a few times per address
(`POST /v1/live/first`, above). Everything after it does:

1. Once the first score is on screen, the page runs an invisible Cloudflare Turnstile widget (action
   `api-pass`) and posts its token to **`POST /v1/pass`**.
2. The Worker checks `Origin` (a first filter only), asks Turnstile's
   `siteverify` with the `TURNSTILE_SECRET_KEY` Worker secret and no IP
   address, and requires the site's hostname and the action.
3. The Durable Object mints a **site pass** (`pay_gate`): `v1.<payload>.<tag>`,
   HMAC-SHA-256 over `{v, aud, scope, exp, id, cb}`, 15 minutes, with a key
   it made itself and keeps (a new one daily, the old one kept a day), so
   the keys are no credential anyone holds. `cb` is 8 bytes of a keyed hash
   of the caller's address, so the pass works only from the client that got
   it ([cost decision 0006](../../cost/docs/decisions/0006-site-only-apis-bounded-per-client.md)).
4. The page keeps the pass in memory and in the browser's `localStorage`,
   so a later visit needs no new one for 12 hours (`web/src/sitepass.rs`),
   and sends it as `Authorization: Bearer`; the Worker checks it
   in constant time, with a copy of the keys it reads from the object at
   most once a minute, and the object allows 6 calls a minute per pass.
   Anything else gets `403 {"error":"site_only"}` from the Worker, with no
   Durable Object request. A new key signs nothing for its first two
   minutes, so every copy has it by then (`src/gate.rs`). A fan who changes
   network gets one `403`, and the page goes on at once with the pass it
   kept from that network, or a new one. It keeps three.

Without the Turnstile secret, `/v1/pass` answers `503 pass_unavailable`
and the page shows its first score until it is 2 minutes old, then kickoff
times and why.
The widget, the page, closing the old open address and the move to
`api.bear-down.jimhillr.com` (2026-12-22) are done.

## What is wrong right now

`GET /api/problems` has a `problems` list, empty when all is well
(`src/watch.rs`), which [the admin's page](../admin/README.md) shows at its
top, each with what to do. It names no game, team or score. Everyone else
reads only `live` or `degraded` in `/infoz`: pane's **Bear Down live** light
does each time pane loads, and points to the admin's page. Nothing pages
anyone yet ([the levels](../../operate/docs/decisions/0005-three-alarm-levels.md)).

| Key | It means | Look at |
| --- | --- | --- |
| `scores-late` | a game is on and no score was read for 5 minutes | BALLDONTLIE's status, then the `BALLDONTLIE_API_KEY` secret |
| `scores-asleep`, `no-scores`, `scores-unread` | no score read for 13 hours, no source or key, or the `Scoreboard` didn't answer | the same, then the last deploy |
| `game-not-started` | 45 minutes past kickoff, still "scheduled" | a real delay, or a stuck source |
| `game-not-over` | 5 hours past kickoff, still being played | a stuck source: its final will be late too |
| `final-not-in-odds` | a final waited 75 minutes for the odds, or a game that kicked off 5 hours ago is final and the odds are from before its end | `odds_tally` above; start the "Bear Down game day" workflow by hand |
| `standings-late` | the standings kept for the pages are from before a final, or two asks in a row failed | `odds_tally.standings` above, then the odds Container; any deploy of the site brings the pages up to date |
| `stats-late` | two asks in a row for the stats pages failed | `odds_tally.stats` above, then nflverse's stats files and the odds Container; any deploy of the site brings the pages up to date |
| `matchups-late` | the matchups kept for the pages are from before a final, or two asks in a row failed | as `standings-late`, `odds_tally.matchups` |
| `odds-unread` | D1 didn't give the current odds | Cloudflare's status, then the last migration |
| `injuries-late` | a game within 36 hours, and a report over 30 hours old | nflverse's injuries file, then the odds Container |
| `injuries-asleep`, `injuries-unread` | the morning look stopped, or its object didn't answer | open `/version.json` once, which starts it again |
| `owner-not-set` | the `AUTHZ_BOOTSTRAP_ADMIN` secret holds no email, so nobody can become the first admin | [the runbook](../../standards/docs/runbooks/bootstrap-first-admin.md) |

## Sources

`SOURCE` and `SECOND_SOURCE` in [wrangler.toml](wrangler.toml) name a seat:

| Value | Seat |
| --- | --- |
| `none` | No live scores: the file says `no_source` and the page keeps its kickoff clock (the self-hosted seat). The default. |
| `balldontlie` | BALLDONTLIE's NFL Games endpoint on its free plan (`src/balldontlie.rs`), every 15 seconds in game windows, with its key in the Worker secret `BALLDONTLIE_API_KEY`. Signed off by Jim on 2026-12-12; the production setting. Without the key it acts as `none`. |
| `fixture` | The made-up Sunday in [fixtures/](fixtures/), for `wrangler dev`, the load eval and tests. Never in production. |

ESPN and NFL.com are not seats: their terms forbid our use (decision 0015,
"ESPN dropped"). No second seat checks finals for now; nflverse does that
in the build. So provisional odds (above) stay off in practice: they start
the day a second seat is named in `SECOND_SOURCE`, with no code change.
Adding one is Jim's call (a paid seat, decision 0015).

## Commands

`mise run ci`, `mise run test`, `mise run dev` (add `--var SOURCE:fixture`
to serve the fixture), as in [CONTRIBUTING.md](CONTRIBUTING.md).

`mise run perf` runs the load evals (the `live-*-under-load` evals in
[../evals.toml](../evals.toml), PERF-101 to PERF-104): the Worker under
oha on this machine with `wrangler dev --local`, the fixture seat, no odds
Container and a local D1 seeded from [perf/seed.sql](perf/seed.sql), never
Cloudflare. The routes behind a site pass are loaded with a real one: a
stand-in on 127.0.0.1 answers for Turnstile
([perf/siteverify.json](perf/siteverify.json)), which the Worker asks only
when `JIMHILLR_PERF` is set and both the site and the stand-in are on
127.0.0.1 ([src/verifier.rs](src/verifier.rs)), never in production. It needs `wrangler` and `oha` (`"github:hatoo/oha"` in
[mise.toml](mise.toml)); PR CI runs it when this Worker changes.
