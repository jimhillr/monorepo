# After a D1 restore: replay the deletes

- **Kind:** on demand, inside case B of the
  [disaster recovery runbook](../../../reliability/docs/runbooks/disaster-recovery.md),
  for Blue Eel's `jimhillr-blue-eel` database
- **Time:** about 10 minutes on top of the restore
- **Cost:** $0 (a few hundred D1 rows read and written)

## Why

A guardian's delete is final ([sparkhill decision 0006](../../docs/decisions/0006-guardian-learner-expert-rights.md)
item 7), but D1 Time Travel and the R2 backups bring back the database
as it was before it. The learner history (item 9) records every
delete, and is kept three years, so it says what to delete again. An account
in its 90 days to undo is only hidden, and `product_db_deletions` says
which ones are ([risk decision 0004](../../../risk/docs/decisions/0004-self-serve-data-deletion.md)).
The restore takes both back too, so they are saved first and put back
before [`replay-deletes.sql`](replay-deletes.sql) runs.
The Worker must not serve in between, or a restored learner could be
seen or practiced with again.

## Steps

An agent runs each step; **Jim** approves the restore itself (DR case
B step 2 or 3).

1. **Stop the Worker.** Open a PR setting `RESTORING = "on"` in
   [`wrangler.toml`](../wrangler.toml): every `/api` call then answers
   503, the account service's too, and the hourly run does nothing. The
   account service tries again every hour, so a delete asked for
   meanwhile isn't lost. This is DR case B step 1 for Blue Eel. Wait
   until the deploy is live.
2. **Save the history and the deleted accounts as they are now**, before
   anything is restored:

   ```bash
   wrangler d1 export jimhillr-blue-eel --remote \
     --table blue_eel_learner_history --no-schema --output history-now.sql
   wrangler d1 export jimhillr-blue-eel --remote \
     --table product_db_deletions --no-schema --output deletions-now.sql
   ```

   The files hold learner IDs, account IDs, dates and event names, never
   a nickname or an email. Keep them out of git and delete them at
   step 6.
3. **Restore** as DR case B step 2 or 3 says (Jim approves).
4. **Put the newer history back** (rows the restore kept are skipped)
   and **the deleted accounts as they were** (the restored list is
   dropped whole, or an account kept or erased since would look
   deleted again), then **replay the deletes and pauses**:

   ```bash
   sed 's/^INSERT INTO /INSERT OR IGNORE INTO /' history-now.sql > history-back.sql
   wrangler d1 execute jimhillr-blue-eel --remote --file history-back.sql
   wrangler d1 execute jimhillr-blue-eel --remote \
     --command "DELETE FROM product_db_deletions"
   wrangler d1 execute jimhillr-blue-eel --remote --file deletions-now.sql
   wrangler d1 execute jimhillr-blue-eel --remote --file replay-deletes.sql
   ```

   For a restore into a new database (R2, DR case B step 3), name that
   database instead.
5. **Check** that nothing deleted is back: this answers `0`.

   ```bash
   wrangler d1 execute jimhillr-blue-eel --remote --command \
     "SELECT COUNT(*) FROM blue_eel_learners WHERE learner_id IN
      (SELECT learner_id FROM blue_eel_learner_history WHERE event = 'learner_deleted')"
   ```

   And no deleted account shows: this answers `0` too.

   ```bash
   wrangler d1 execute jimhillr-blue-eel --remote --command \
     "SELECT COUNT(*) FROM blue_eel_adults WHERE deleted_at IS NULL AND sub IN
      (SELECT owner FROM product_db_deletions WHERE owner IS NOT NULL)"
   ```

6. **Serve again:** a PR setting `RESTORING` back to `off`. Delete
   `history-now.sql`, `history-back.sql` and `deletions-now.sql`.

## What a restore can't bring back

Corrections are not replayed: the history never holds a nickname, so a
nickname or picture changed after the restore point shows its older
value until the guardian corrects it again. Grants approved or renewed
after the restore point are not replayed either: the guardian approves
them again. Deletes, a guardian leaving, account deletes, pauses, ended
grants and declined requests (rights phase 3) are replayed, and so are
programs: a deleted learner's, one taken off a learner, one its maker
removed, and every program of a deleted account (a renamed or changed
program is not, as corrections aren't).

An account in its 90 days is hidden again, and one erased since is
erased again. An expert's appointment, request or own flag choices set
aside while their account is deleted come back with **Keep my account**
only if the restore point holds them; otherwise the admin appoints them
again.

## Tested

`src/guardians/tests/rights.rs` runs `replay-deletes.sql` on SQLite
after putting deleted rows back, and checks each is gone again.
`src/grants/tests.rs` does the same for grants and requests, and
`src/closing/tests.rs` for accounts hidden, erased and kept again. The
`wrangler d1 export` format (`INSERT INTO "table" (...) VALUES(...);`)
and the steps above were run on a local D1 on 2026-12-21.
