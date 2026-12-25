# restore_trial

A one-off trial for the first to-do of
[reliability decision 0005](../../docs/decisions/0005-recover-a-product-whose-data-is-broken.md)
([to-do](../../docs/issues/recover-1-prove-restore-on-a-scratch-database.md)):
does Cloudflare's database do what our
[recovery runbook](../../docs/runbooks/recover-broken-data.md) counts on,
and how long does each step take?

It uses two throwaway databases,
[`jhr-db-s1-44r20c9x`](../../docs/resources/jhr-db-s1-44r20c9x.toml) (the
one that is damaged) and
[`jhr-db-s1-drv0mxn2`](../../docs/resources/jhr-db-s1-drv0mxn2.toml) (the
evidence copy), with made-up rows. No product, no customer data, no secret.
The PR that writes the answers into the runbook deletes this folder.

## How it runs

Agents hold no Cloudflare token, so the trial runs where deploys do: Push
Main runs `mise run release` (builds the program with no secrets) and
`mise run deploy`, which runs it. It prints one notice per size on the run's
page.

- **It deletes only what it made.** It starts only when neither name exists
  and refuses a name that isn't an `s1` database. Each database it creates is
  noted with its ID, and only those are deleted, while the name still has
  that ID.
- **It cleans up after a failure too**, a crash included. It gives up after
  an hour, well inside the job's 90 minutes. A run cancelled from outside
  leaves its databases behind, and the next one stops and says so.
- **Nothing waits for it.** Its job runs beside the other projects' deploys.

## What it tries

At 10 MB, 100 MB and 1 GB, one after the other:

| Question | How |
| --- | --- |
| Does a restore to a time bring good data back, in place? | Damage the database as a bad change would (a new column, wrong amounts, deleted rows), then `wrangler d1 time-travel restore --timestamp` to over a minute before |
| Does the restore return a bookmark that undoes it? | Restore to it; the damaged data must be back |
| Does an export load into a new database with the same rows, lengths and sums? | `wrangler d1 export`, then `wrangler d1 execute --file` into the copy |
| Is history from before a restore still there after it? | At 10 MB, restore to the time of the damage after three restores |
| How long does each step take? | Seconds, as the commander would see them |

Two databases match when each table's columns, row counts, sums and text
lengths do; a changed character of the same length could go unseen. The rows are few and wide (5,000 to 50,000
characters), so the trial writes about 50,000 rows instead of millions;
a database of many small rows may load more slowly than these times.

## Why it runs twice

The [first run](https://github.com/jimhillr/monorepo/actions/runs/51674591950)
(2026-12-24) exported and loaded 9 MB, then stopped: Cloudflare answered
"internal error" (code 7500) when asked for the restore point of a time, on a
database a few minutes old. Someone else
[reported the same](https://github.com/cloudflare/developer-platform/issues/102)
in October, where restoring to a bookmark worked. So the trial now asks for
the time three times, restores to the bookmark when the answer is still no,
writes down which one worked, and asks again at the end, when the database
is older.

## Cost

$0: about 2 GB for under an hour, and about 50,000 rows written, inside
what the account already includes.
