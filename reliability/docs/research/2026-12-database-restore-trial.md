# Research: what restoring a Cloudflare database does

- Date: 2026-12-25 (a third run is still to come, see "Open")
- Asked by: the first to-do of
  [reliability decision 0005](../decisions/0005-recover-a-product-whose-data-is-broken.md),
  whose Context rested on Cloudflare's docs
- Feeds: decision 0005 (Context, item 5) and steps 2 and 3 of the
  [runbook](../runbooks/recover-broken-data.md)
- Evidence: the notices on Push Main runs
  [51674591950](https://github.com/jimhillr/monorepo/actions/runs/51674591950)
  (first, stopped early) and
  [51709819151](https://github.com/jimhillr/monorepo/actions/runs/51709819151)
  (second, finished). The program that made them is at `a9e2b6ea`, in
  `reliability/spikes/restore_trial`

## Short answer

**Restore by bookmark. Don't trust a restore by time until the data has
been checked.** Every restore to a bookmark gave back the right data, at
every size, and each could be undone. Restoring to a time gave the wrong
data twice out of three and said nothing about it; two other times were
refused with an internal error.

## The claims

| Claim | Holds? | What happened |
| --- | --- | --- |
| A restore is in place | Yes | The same database, by the same name, held the restored data |
| It returns a bookmark that undoes it | Yes | 3 of 3: the damaged data was back |
| An older bookmark still works after other restores | Yes | 4 of 4 |
| An export loads into a new database with the same rows | Yes | 4 of 4 (the first run included): the same row counts, sums and text lengths |
| Any minute of the last 30 days can be restored to, by time | **Not shown** | See the next table |

## Restoring to a time

`wrangler d1 time-travel restore --timestamp` first asks Cloudflare which
bookmark a time stands for, then restores to that bookmark.

| Asked for | Answer | Right data? |
| --- | --- | --- |
| The first run's good time, minutes after the database was made | Internal error, code 7500 | Nothing restored |
| The 10 MB good time, on a database 3 minutes old, and again at 17 minutes | Internal error, code 7500, 3 tries each | Nothing restored; the bookmark worked |
| The 10 MB damaged time, after three restores | A bookmark | **No** |
| The 100 MB good time | A bookmark | **No** |
| The 1 GB good time | A bookmark | Yes |

The likely cause, not proven: Cloudflare's docs speak of restoring to a
*minute*, so a time may be rounded down to its minute. The trial kept only
30 seconds without writes before each time it asked for. Rounding would also
explain the errors, if the minute began before the database existed. A
[report from October](https://github.com/cloudflare/developer-platform/issues/102)
has the same error on new databases, with no answer from Cloudflare.

## How long it takes

Seconds, as the person running the command sees them.

| Database | Export | Load into a new database | Restore |
| --- | --- | --- | --- |
| 9 MB, 2,000 rows | 3 | 2 | 2 |
| 100 MB, 3,800 rows | 6 | 9 | 3 |
| 1,004 MB, 21,800 rows | 47 | 72 | 18 by time, 9 by bookmark |

The rows were few and wide (5,000 to 50,000 characters). A database of many
small rows may load more slowly.

## The commands

`<db>` is the damaged database, `<copy>` a new, empty one.

```sh
wrangler d1 time-travel info <db> --json
wrangler d1 export <db> --remote -y --output <file>
wrangler d1 create <copy>
wrangler d1 execute <copy> --remote -y --file <file>
wrangler d1 time-travel restore <db> --bookmark <bookmark> --json
wrangler d1 time-travel restore <db> --timestamp <time> --json
```

- With `--json`, a restore asks for no confirmation.
- `export` prints a link that anyone can download the data from for an
  hour. Never let its output into a CI log.

## Open

- **How far off is a restore to a time?** The third run of the trial writes
  a row every 10 seconds or so and restores to 18 times.
- **Does it differ on an old database?** The trial's were minutes old. The
  [drill in `s1`](../issues/recover-5-drill-in-s1.md) checks one of ours.
