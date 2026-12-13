# 0016. The track record lives in Bear Down's own database

- Status: Proposed; accepted by Jim's approval of the pull request that adds it
- Date: 2026-12-13
- Requirement: [BEAR-016](../requirements.md#bear-016-the-odds-are-calibrated-and-the-record-is-shown)
- Plan: [prediction model plan](../plans/2026-12-prediction-model.md), item 4
- Uses: repo [decision 0021](../../../standards/docs/decisions/0021-tenant-scoped-product-data.md)
  (one D1 database per product, through `product_db`)

## Context

BEAR-016 shows fans how good the odds have been. That only means
something if what we published is kept exactly as published: past weeks
are rebuilt with today's model, so the guides themselves can't be the
record. The first version of this work kept the record as JSON Lines on a
`bear-down-record` data branch, written by a new workflow with
`contents: write` after every deploy.

Jim, 2026-12-13: "Should we just use a database for the track record?
Seems like a branch of a source code forge seems silly. How might this be
designed differently if we had a database?" He then chose "D1 database".

The repo prefers files to databases (repo decision 0004), and a hosted
database needs a decision saying why files can't do it. Here files can,
but only by giving CI a standing write to the forge and by keeping product
data on GitHub, which the "GitHub is only a forge" rule (Jim, 2026-12-06)
asks us to avoid. The record is live product data written at runtime,
which is what decision 0004 keeps a hosted database for.

## Decision

1. **The record is a table in Bear Down's own D1 database**,
   `jimhillr-bear-down`, bound as `DB` to the live Worker
   (`jimhillr-bear-down-live`) and declared through `product_db`:
   `bear_down_record` (`published_at` key, `season`, `week`, `model`,
   `commit_sha`, `entry` as JSON). Triggers refuse every update and
   delete, so a published prediction can't be changed afterward.
2. **The live Worker records what the site shows.** A new SQLite
   Durable Object, `Recorder`, wakes every 15 minutes on its own alarm
   (no Cron Trigger: the account's are spoken for). When `/rooting.json`
   names a build it hasn't kept, it reads all 32 guides and
   `/version.json` from `https://bear-down.jimhillr.com`, refuses a
   half-deployed site, and adds one row. It reads only the public site, so
   it records what fans saw, not what a build meant to publish.
3. **Anyone can read the record** at `GET
   /v1/record/entries.jsonl` on the live Worker, as JSON Lines, oldest
   first, cached at the edge for five minutes. It is open rather than
   `site` or `site-or-402` ([cost decision 0005](../../../cost/docs/decisions/0005-product-api-access-and-endpoint-revenue.md)):
   it holds only our own predictions, which the site already serves to
   anyone as static files, and a record only we can read proves nothing.
   It is the one Bear Down product-data address outside 0005's two
   classes; Jim's approval of this decision is the exception.
4. **The site's build scores it.** `bear_down record score --entries
   https://bear-down-live.jimhillr.com/v1/record/entries.jsonl` writes
   `record.json`. When the Worker can't be read, `record.json` says why
   and the page says so; the build still deploys the guide.
5. **No CI write permission.** The data branch, its workflow and the
   SEC-007 allowlist line for it are gone. The only new credential use is
   the existing shared deploy token's D1 Write, which the shared
   `cloudflare-worker` deploy task now uses to find or create the database
   and apply `live/migrations/` before `wrangler deploy`.

## Options

| Option | Cost now | Tamper evidence | New permissions | Fits the rules |
| --- | --- | --- | --- | --- |
| A. `bear-down-record` branch written by CI (the first version) | $0 | Strong: git history | CI `contents: write` on a branch | Keeps product data on GitHub; a new SEC-007 exception |
| **B. Bear Down's own D1, written by the live Worker (chosen)** | $0 within D1 Free | Append-only triggers, open read address | None beyond the deploy token's D1 Write | Decision 0021; one open address outside cost 0005 |
| C. R2 objects, one per build | $0 within R2 Free | Weak: objects can be overwritten | An R2 binding | Another product to run; no query |
| D. Workers KV | $0 within KV Free | Weak | A KV namespace | 1,000 writes a day; no order or query |

## Cost at scale

The working: a build's row is about 4 KB and Bear Down publishes a few
hundred builds a season; each uncached read of the record reads every
row. The tightest free limit is the account's 10 D1 databases: this is the
fourth (after `tofu_state`, the forge gate and Blue Eel).

| Scale | Money a month | Tightest free limit | Claude Code effort |
| --- | --- | --- | --- |
| Now (1 product with a record, about 30 projects) | $0 | D1 databases, 4 of 10; storage about 1 MB a season of 5 GB; writes about 10 rows a day of Bear Down's 10,000 | This PR |
| 5x (5 products keep records, about 150 projects) | $0 | D1 databases: one per product passes 10 at about 5x, needing Workers Paid ($5 a month, Jim's budget call, already noted in decision 0021) | About 1 session per product |
| 100x (100 products, about 3,000 projects) | $5 a month Workers Paid, shared with every other product database | Rows read: a popular record read uncached thousands of times a day; the edge cache keeps it to one read per data center every five minutes | About 1 session per product, plus a paged record once one passes about 20,000 builds |

## Downsides

- Weaker tamper evidence than git: someone with the account's D1 access
  could drop the triggers and edit rows. Mitigations: the triggers, a
  public read address anyone can archive, and the record's `commit` and
  `published_at` per row; a signed daily digest is a possible follow-up.
- Bear Down's live Worker now holds product data that outlives a week,
  so its isolation guide gains a database export step, and a D1 outage
  shows "couldn't be read" on the page until the next build.
- One more Durable Object alarm runs all year (96 small requests a day to
  the static site, almost all of which stop at the Bears guide).
- The open read address is an exception to cost decision 0005's access
  classes; if Jim declines it, the read needs a site pass and the build
  needs another way in (a deploy-token read through `wrangler d1`).
