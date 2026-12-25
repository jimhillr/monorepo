# restore_trial

A one-off trial for the first to-do of
[reliability decision 0005](../../docs/decisions/0005-recover-a-product-whose-data-is-broken.md)
([to-do](../../docs/issues/recover-1-prove-restore-on-a-scratch-database.md)):
does Cloudflare's database do what our
[recovery runbook](../../docs/runbooks/recover-broken-data.md) counts on,
and how long does each step take?

It uses a throwaway database,
[`jhr-db-s1-44r20c9x`](../../docs/resources/jhr-db-s1-44r20c9x.toml), with
made-up rows. (The second run also used
[`jhr-db-s1-drv0mxn2`](../../docs/resources/jhr-db-s1-drv0mxn2.toml), as the
evidence copy.) No product, no customer data, no secret. The PR that writes
the last answers into the runbook deletes this folder.

## How it runs

Agents hold no Cloudflare token, so the trial runs where deploys do: Push
Main runs `mise run release` (builds the program with no secrets) and
`mise run deploy`, which runs it. It prints one notice per round on the run's
page.

- **It deletes only what it made.** It starts only when the name is free
  and refuses a name that isn't an `s1` database. The database it creates
  is noted with its ID, and only that one is deleted, while the name still
  has that ID.
- **It cleans up after a failure too**, a crash included. It gives up after
  an hour, well inside the job's 90 minutes. A run cancelled from outside
  leaves its database behind, and the next one stops and says so.
- **Nothing waits for it.** Its job runs beside the other projects' deploys.

## What the third run tries

The [second run](../../docs/research/2026-12-database-restore-trial.md)
answered everything but this: restoring to a **time** gave the wrong data
twice out of three, with no error. It had left 30 quiet seconds before each
time, too few if Cloudflare rounds a time down to the minute. So this run
measures how far off a restore to a time is:

1. Write a row every 10 seconds or so for 15 minutes, each holding the
   database's own clock.
2. Restore to 12 times spread over them. The newest row left says which
   moment came back.
3. Go back to the latest state by bookmark, write rows for 6 more minutes,
   and restore to 6 times among those: does an earlier restore change the
   answer?

It takes about half an hour. The database is minutes old, where a product's
is months old, so the drill in `s1` still has to check a restore to a time.

## Cost

$0: a few hundred small rows in one database.
