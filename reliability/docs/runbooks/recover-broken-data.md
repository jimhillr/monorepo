# Recover a product whose data is broken

- **Kind:** on demand (a change has damaged a product's database, and a flag, a shift of traffic or a down migration won't fix it), and a drill twice a year
- **Status:** open (kept for every disaster; steps marked "by hand today" get a command as the to-dos of [reliability decision 0005](../decisions/0005-recover-a-product-whose-data-is-broken.md) land)
- **Time:** about 2 hours to serving again; winning data back can take days
- **Cost:** $0 (point-in-time restore is free; the evidence copy sits inside the included database storage)
- **Rehearsed:** never. The first drill is a [to-do](../issues/recover-5-drill-in-s1.md)

## What it's for

Getting a product back after its data is damaged: stop it, keep a copy
of the damage, restore the database, run the software that fits it,
revert the change that broke it, and win back what the restore lost.
For a lost file, a deleted database, a secret or an account, use the
[disaster recovery runbook](disaster-recovery.md) instead.

## Why a person

A restore overwrites every person's live data, and closing or reopening
a product is a call about its users. Agents prepare and run each step;
**Jim** approves the ones marked with his name.

## Before you start

- Declare an incident and name the commander
  ([incident response](../../../operate/docs/runbooks/incident-response.md)).
  Only the commander asks Jim for anything, one step at a time.
- Try the cheaper ways back first, in this order: move the flag back,
  shift traffic back, take the migration down
  ([deploy decision 0004](../../../deploy/docs/decisions/0004-deploy-deliver-distribute.md),
  items 18 and 28). Come here when they fail or can't be trusted.
- Write into the incident record: the product, its database's resource
  ID, the commit suspected, and the time the damage began (the minute
  its version first took traffic).

- **Before any risky change to a database**, not only in a disaster, save
  its bookmark in the change's record:
  `wrangler d1 time-travel info <database> --json`. A bookmark is the one
  way back that worked every time in
  [our trial](../research/2026-12-database-restore-trial.md).

## Steps

### 1. Stop

1. **Jim** sets the product's stop switch to `read-only`, then `closed`
   if reads are showing damaged data. By hand today: land a change that
   makes the Worker answer 503 (Blue Eel: `RESTORING = "on"`, see its
   [after-restore runbook](../../../sparkhill/blue_eel_manage_worker/restore/README.md)).
2. Check from outside that a write is refused and `/livez` still
   answers.

### 2. Copy

1. Record the damaged database's current bookmark:
   `wrangler d1 time-travel info <database> --json`. Put it in the record.
2. Export the damaged database and load it into a fresh evidence
   database (`chores resource-id new --type db --lifecycle p2`, with a
   record saying which incident it is for):

   ```sh
   wrangler d1 export <database> --remote -y --output <file>
   wrangler d1 create <evidence database>
   wrangler d1 execute <evidence database> --remote -y --file <file>
   ```

   About 5 seconds at 10 MB, 15 at 100 MB and 2 minutes at 1 GB. The
   export prints a link that anyone can download the data from for an
   hour: never let its output into a CI log.
3. Send the same export to the backup store.
4. Compare row counts, table by table, between the two. Do not go on
   until they match.

### 3. Restore

> **Restore by bookmark whenever there is one: it is exact.** A clock time
> goes back up to about two minutes further than asked and doesn't say so
> ([our trial](../research/2026-12-database-restore-trial.md)). It didn't
> bring damage back, but good rows from just before it can be missing.

1. Find the bookmark saved before the damage: in the change's record, or
   the one CD recorded before a remove.
2. **Jim** approves
   `wrangler d1 time-travel restore <database> --bookmark <bookmark> --json`.
   It asks for no confirmation, overwrites the database in place, and
   takes about 2 seconds at 10 MB and 9 at 1 GB.
3. Write the `previous_bookmark` it returns into the record. Restoring to
   that bookmark undoes this step.
4. Check the data before going on: the damage is gone, and the newest rows
   are from just before it. If not, undo with the bookmark from item 3.
5. Only when no bookmark was saved: **Jim** approves
   `wrangler d1 time-travel restore <database> --timestamp <good minute> --json`,
   with the last minute before the damage began, as in
   `2026-12-24T22:05:00Z`. Then do items 3 and 4. The good rows of the
   minutes before it may be missing: step 8 wins them back from the
   evidence database. "Internal error" (code 7500) means the time is from
   before the database's first restore point.

### 4. Deleted stays deleted

1. From the evidence database, read every deletion, consent withdrawal
   and account closure recorded after the good minute.
2. Apply them to the restored database, with the product's
   after-restore runbook where it has one. The product stays `closed`
   until this is done.

### 5. Run what fits

1. Read the schema the restored database is at (the newest row of its
   migrations table).
2. Pick the newest version of each of the product's Workers that needs
   that schema or an older one and passed its checks. Deliver it to
   100% (`wrangler versions deploy <version>@100% -y`). By hand today:
   run Push Main for the project with the last good commit as `ref`.
3. Pin the target so nothing newer deploys. By hand today: tell the
   coordinator to hold every landing for that project, and skip it in
   Weekly CD.
4. Check `/version.json` names the version you chose.

### 6. Revert

1. An agent opens a change reverting the broken commit. **Jim**
   approves; the gate lands it.
2. Clear the pin only after the revert is on `main`.

### 7. Reopen

1. **Jim** sets the switch to `read-only`. Run the product's smoke
   checks and data invariants against production.
2. **Jim** sets it to `open`.

### 8. Win back what was lost

1. Compare the evidence database with the restored one, table by
   table: rows added, changed and removed after the good minute.
2. Put back rows from tables the broken change never touched, as new
   history.
3. Give **Jim** the list of rows the broken change could have written,
   to accept or drop.
4. Put nothing back for a person whose deletion was replayed in step 4.
5. Record every row put back, with the incident.

### 9. Close

1. Delete the evidence database and its export when the incident
   closes, and never later than 30 days after it was made.
2. Write the retro: what was lost for good, how long each move took,
   and which step was slowest. The risk reviewer decides whether people
   must be told.

## Where secrets go

None. The backup store encrypts every copy itself
([decision 0004](../decisions/0004-backups-in-r2-with-a-key-nobody-holds.md));
nobody handles a key.

## Verify

A write and a read as a test persona work; the invariants pass; the
product's `/version.json` names the chosen version; `main` holds the
revert; a person deleted after the good minute is still gone.

## Undo or rotate

Step 3 is undone by restoring to the bookmark it returned, as long as
that is within 30 days. Steps 1, 5 and 7 are undone by setting the
switch or the pin back. Step 8 is undone row by row from its record.
