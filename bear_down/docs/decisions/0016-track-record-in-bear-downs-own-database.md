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
3. **Nothing serves the record over HTTP** (Jim, 2026-12-13, choosing
   "Gate the record address" over an open one). The live Worker has no
   record route, so it adds no address outside the `site` and
   `site-or-402` classes of
   [cost decision 0005](../../../cost/docs/decisions/0005-product-api-access-and-endpoint-revenue.md).
   Fans see the record only as the site shows it.
4. **The site's deploy reads it from D1 and scores it.** The release step
   runs `wrangler d1 execute jimhillr-bear-down --remote --json --command
   "SELECT entry FROM bear_down_record ORDER BY published_at"` with the
   deploy job's own Cloudflare token (the shared deploy token, which
   already holds D1 Write), and `bear_down record score --entries` turns
   the answer into `record.json`. Without the token (a PR's ci, a local
   build) or when D1 doesn't answer, `record.json` says why and the page
   says so; the build still deploys the guide. The Worker's
   `/version.json`, which the deploy reads after it ships, wakes the
   recorder.
5. **No CI write permission to the forge.** The data branch, its workflow and the
   SEC-007 allowlist line for it are gone. The only new credential use is
   the existing shared deploy token's D1 Write, which the shared
   `cloudflare-worker` deploy task now uses to find or create the database
   and apply `live/migrations/` before `wrangler deploy`, and which the
   site's deploy uses to read the record.

## Options

| Option | Cost now | Tamper evidence | New permissions | Fits the rules |
| --- | --- | --- | --- | --- |
| A. `bear-down-record` branch written by CI (the first version) | $0 | Strong: git history | CI `contents: write` on a branch | Keeps product data on GitHub; a new SEC-007 exception |
| **B. Bear Down's own D1, written by the live Worker, read by the deploy (chosen)** | $0 within D1 Free | Append-only triggers | None beyond the deploy token's D1 Write | Decision 0021 and cost 0005 |
| C. R2 objects, one per build | $0 within R2 Free | Weak: objects can be overwritten | An R2 binding | Another product to run; no query |
| D. Workers KV | $0 within KV Free | Weak | A KV namespace | 1,000 writes a day; no order or query |
| E. As B, plus an open `GET /v1/record/entries.jsonl` the deploy reads | $0 | Stronger: anyone can archive the rows | None | An open address outside cost 0005 (Jim chose against it, 2026-12-13) |

## Cost at scale

The working: a build's row is about 4 KB and Bear Down publishes a few
hundred builds a season; each deploy reads every row once. The tightest free limit is the account's 10 D1 databases: this is the
fourth (after `tofu_state`, the forge gate and Blue Eel).

| Scale | Money a month | Tightest free limit | Claude Code effort |
| --- | --- | --- | --- |
| Now (1 product with a record, about 30 projects) | $0 | D1 databases, 4 of 10; storage about 1 MB a season of 5 GB; writes about 10 rows a day of Bear Down's 10,000 | This PR |
| 5x (5 products keep records, about 150 projects) | $0 | D1 databases: one per product passes 10 at about 5x, needing Workers Paid ($5 a month, Jim's budget call, already noted in decision 0021) | About 1 session per product |
| 100x (100 products, about 3,000 projects) | $5 a month Workers Paid, shared with every other product database | Rows read: each product's deploys read their whole record, a few thousand rows a day each, well inside 5 million | About 1 session per product, plus a paged record once one passes about 20,000 builds |

## Downsides

- Weaker tamper evidence than git: someone with the account's D1 access
  could drop the triggers and edit rows. Mitigations: the triggers, the
  record's `commit` and `published_at` per row, and the scored
  `record.json` every deploy publishes; a signed daily digest is a
  possible follow-up.
- Bear Down's live Worker now holds product data that outlives a week,
  so its isolation guide gains a database export step, and a D1 outage
  shows "couldn't be read" on the page until the next build.
- One more Durable Object alarm runs all year (96 small requests a day to
  the static site, almost all of which stop at the Bears guide).
- The site's deploy now needs D1 to show the record: a D1 outage or a
  token without D1 access shows "couldn't be read" until the next deploy.
- Nobody outside can check the raw rows, only the scored record the page
  shows.
