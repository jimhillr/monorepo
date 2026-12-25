# Research: what restoring a Cloudflare database does

- Date: 2026-12-25
- Asked by: the first to-do of
  [reliability decision 0005](../decisions/0005-recover-a-product-whose-data-is-broken.md),
  whose Context rested on Cloudflare's docs
- Feeds: decision 0005 (Context, item 5) and steps 2 and 3 of the
  [runbook](../runbooks/recover-broken-data.md)
- Evidence: the notices on Push Main runs
  [51674591950](https://github.com/jimhillr/monorepo/actions/runs/51674591950)
  (first, stopped early),
  [51709819151](https://github.com/jimhillr/monorepo/actions/runs/51709819151)
  (second: sizes, times and bookmarks) and
  [51732525510](https://github.com/jimhillr/monorepo/actions/runs/51732525510)
  (third: how exact a time is). The programs that made them are in
  `reliability/spikes/restore_trial`, at `a9e2b6ea` for the second run and
  `547f31db` for the third

## Short answer

- **A restore to a bookmark is exact.** It gave back the right data every
  time, at every size, and each restore could be undone.
- **A restore to a time lands early, by up to about two minutes.** It goes
  back to the last of the points Cloudflare keeps, one about every two
  minutes. It never landed after the time asked for, so damage did not
  come back, but good rows from just before it can be missing, with no
  message.

## The claims

| Claim | Holds? | What happened |
| --- | --- | --- |
| A restore is in place | Yes | The same database, by the same name, held the restored data |
| It returns a bookmark that undoes it | Yes | 3 of 3: the damaged data was back |
| An older bookmark still works after other restores | Yes | 4 of 4 |
| An export loads into a new database with the same rows | Yes | 4 of 4 (the first run included): the same row counts, sums and text lengths |
| Any minute of the last 30 days can be restored to, by time | **No**: a point about every two minutes | See the next section |

## Restoring to a time

`wrangler d1 time-travel restore --timestamp` first asks Cloudflare which
bookmark a time stands for, then restores to that bookmark.

The third run wrote a row every 10 seconds or so and restored to 18 times.
The newest row left says which moment came back (UTC):

| Before any restore: asked | Newest row | | After 12 restores: asked | Newest row |
| --- | --- | --- | --- | --- |
| 05:35:29 | refused (7500) | | 05:54:18 | 05:50:22 |
| 05:36:47 | refused (7500) | | 05:55:28 | 05:50:22 |
| 05:38:06 | 05:37:18 | | 05:56:37 | 05:55:50 |
| 05:39:33 | 05:39:11 | | 05:57:47 | 05:55:50 |
| 05:40:51 | 05:39:11 | | 05:58:57 | 05:57:52 |
| 05:42:09 | 05:41:13 | | 06:00:15 | 06:00:02 |
| 05:43:36 | 05:43:15 | | | |
| 05:44:55 | 05:43:15 | | | |
| 05:46:14 | 05:45:17 | | | |
| 05:47:41 | 05:47:10 | | | |
| 05:48:59 | 05:47:10 | | | |
| 05:50:26 | 05:49:12 | | | |

- **The points are about two minutes apart**: 05:37:18, 05:39:11, 05:41:13
  and so on. Before any restore, a time landed 17 to 105 seconds early.
- **An earlier restore changes nothing.** The first two rows on the right
  look worse only because no rows were written while the 12 restores ran.
- **"Internal error" (code 7500) means the time is before the first
  point.** The database was made at 05:35:23 and its first point was near
  05:37:18. The first run failed the same way, and
  [someone else saw it](https://github.com/cloudflare/developer-platform/issues/102)
  in October, also on new databases. This cause is our reading of the
  times; Cloudflare hasn't confirmed it.
- **It explains the second run.** Restores to a time gave the wrong data at
  100 MB and in the history test. That run kept only 30 seconds without
  writes before each time, so the point before it held older data.

`time-travel info --timestamp` returns the bookmark of that same point, so
looking a bookmark up by time later is no more exact.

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

- **Is it the same on an old, busy or quiet database?** The trial's were
  minutes old, with a write every 10 seconds. The
  [drill in `s1`](../issues/recover-5-drill-in-s1.md) checks one of ours.
