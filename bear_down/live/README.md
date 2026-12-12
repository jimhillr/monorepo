# bear_down/live

Bear Down's live scoreboard: phase 2 of the
[real-time plan](../docs/plans/2026-12-real-time.md), under
[decision 0015](../docs/decisions/0015-live-data-apart-from-the-simulation.md).
A Rust Worker (workers-rs) with one SQLite-backed Durable Object.

**Not deployed yet.** No score source is signed off, so the Worker has
nothing to poll; `mise run deploy` only says so. The remaining steps are in
[issues/live-scores-service.md](../issues/live-scores-service.md).

## What it does

- **One poller.** The `Scoreboard` Durable Object is the only thing that
  calls a score source. It polls about every 10 seconds while a game is on
  and otherwise sleeps until ten minutes before the next kickoff (at most 6
  hours), on Durable Object alarms. No Cron Trigger, KV or R2.
- **Our own format.** Each source's reply becomes a
  [`bear-down-live/1`](../docs/live-format.md) file, so the page never sees
  a vendor's format and swapping sources changes one adapter
  (`src/source.rs`).
- **`GET /live/scoreboard.json`** serves that file with when it was
  fetched, from which source, and `next_poll_seconds`. Only the page's
  origin (`ALLOWED_ORIGIN`) may read it from a browser.
- **Finals are cross-checked.** With a `SECOND_SOURCE` set, a final is
  asked of the second source (at most once a minute) and marked
  `confirmed` or `disputed` (`src/crosscheck.rs`).
- **A hard daily cap.** At most 30,000 requests a UTC day are served; then
  the file says `paused` with no scores until midnight UTC, and the page
  keeps its kickoff clock (`src/budget.rs`). Past 80% of the cap every
  page is told to ask once a minute instead of every 15 seconds.
- **Nothing about fans.** No cookies, no identifiers, Workers Logs off,
  and the Worker logs only a source's own failures.
- `/livez`, `/readyz`, `/healthz`, `/startupz`, `/infoz` and
  `/version.json`.

## Sources

`SOURCE` and `SECOND_SOURCE` in [wrangler.toml](wrangler.toml) name a seat:

| Value | Seat |
| --- | --- |
| `none` | No live scores: the file says `no_source` and the page keeps its kickoff clock (the self-hosted seat). The default. |
| `fixture` | The recorded Sunday in [fixtures/](fixtures/), for `wrangler dev`, the load eval and tests. Never in production. |

Vendor seats (ESPN shown, a keyed API checking finals) are added once Jim
signs off the keyed vendor.

## Commands

`mise run ci`, `mise run test`, `mise run dev` (add `--var SOURCE:fixture`
to serve the fixture), as in [CONTRIBUTING.md](CONTRIBUTING.md).
