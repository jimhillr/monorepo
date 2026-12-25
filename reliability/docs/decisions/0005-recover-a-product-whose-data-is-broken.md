# 0005. Recover a product whose data is broken: stop, copy, restore, run what fits, revert, then win back what was lost

- Status: Accepted (Jim, 2026-12-24, [#2108](https://github.com/jimhillr/monorepo/pull/2108))
- Date: 2026-12-24
- Deciders: Jim
- Asked by: Jim, 2026-12-24 06:47 UTC: "As a part of this, we should
  include disaster recovery. If we really screw up the entire system and
  the data, we need runbooks and solutions to get a backup of the
  database, stop traffic, restore the database and launch of version of
  software that works with that database and revert the broken commit
  before it breaks it again. Some data would be lost, but our disaster
  plan should make a backup before we restore the database so we can do
  a diff between the backups and try to restore lost data if possible.
  Some concept of blue green databases might make sense in this whole
  plan, but we don't want to incur too much additional cost if we can
  avoid it."
- Builds on: [decision 0003](0003-backups-and-disaster-recovery.md)
  (recovery targets, exports, drills),
  [decision 0004](0004-backups-in-r2-with-a-key-nobody-holds.md) (the
  backup store), [deploy decision 0004](../../../deploy/docs/decisions/0004-deploy-deliver-distribute.md)
  (versions, pins, `s1`, migrations that roll back),
  [risk decision 0004](../../../risk/docs/decisions/0004-self-serve-data-deletion.md)
  (deleted stays deleted), [operate decision 0001](../../../operate/docs/decisions/0001-incident-process.md)
  (one commander, one step at a time)
- Runbook: [recover-broken-data.md](../runbooks/recover-broken-data.md)
- To-dos: epic "Recover broken data" in [docs/issues](../issues/)

## Context

Deploy decision 0004 makes a bad change unlikely to reach customers'
data, and gives ways back for 30 days. This record is for the day those
fail: a change has damaged a product's database and the code that runs
on it, and the ordinary ways back (flag, traffic, down migration) are
not enough or not trusted.

Case B of the [disaster recovery runbook](../runbooks/disaster-recovery.md)
covers a restore in four lines. It does not say how traffic stops
without a deploy, which version of the software to run on the restored
database, what keeps CD from deploying the broken commit again, or how
to find and win back what the restore lost. Only Blue Eel has an
after-restore runbook, and it stops the Worker by landing a PR.

What Cloudflare's database gives us (from its docs, then
[tried on a throwaway database](../research/2026-12-database-restore-trial.md)
on 2026-12-25):

- Point-in-time restore to any minute of the last 30 days on Workers
  Paid, which we are on since 2026-12-15, at no charge
  ([limits](https://developers.cloudflare.com/d1/platform/limits/)).
  **A clock time is not exact:** in the trial it went back to a point up
  to about two minutes earlier, never later. A bookmark was exact every
  time.
- A restore is **in place**: it overwrites the database. It can't
  restore into a new one. It returns a bookmark of the state it
  replaced, so the restore itself can be undone
  ([API](https://developers.cloudflare.com/api/python/resources/d1/subresources/database/subresources/time_travel/methods/restore/)).
- A database can be exported to a SQL file and loaded into a new
  database: about 2 minutes at 1 GB.
- Storage beyond the included 5 GB is $0.75 a GB a month
  ([pricing](https://developers.cloudflare.com/d1/platform/pricing/)).

## Decision

Each item is a default, so Jim can answer "yes to all".

1. **One playbook, six moves, in this order**, per product. A disaster
   is an incident: the commander runs the playbook and Jim approves
   each step that overwrites or reopens.

   | Move | What happens | Undo |
   | --- | --- | --- |
   | **Stop** | The product stops taking writes, then traffic | Reopen |
   | **Copy** | The damaged database is saved as it is, twice | Nothing to undo |
   | **Restore** | The database goes back to the last good minute | The bookmark the restore returns |
   | **Run what fits** | The newest version of the software that matches the restored schema takes 100%, and the target is pinned | Unpin |
   | **Revert** | The broken commit is reverted through the gate before the pin comes off | A normal change |
   | **Win back** | The copy is compared with the restored database, and what was lost is put back where it is safe to | Each merged row is recorded |

2. **Stop without a deploy.** Every product Worker reads a **stop
   switch** kept outside its database (a damaged database can't be
   trusted to hold it): `open`, `read-only` (every write answers 503
   with `Retry-After`) or `closed` (a plain "we'll be back" page; the
   status endpoints still answer). Jim sets it from pane, or the
   commander does once Jim says so; it takes effect within a minute and
   needs no build. If the switch can't be read, the product stays open:
   the switch must never be the outage. Scheduled jobs and queue
   consumers obey it too.
3. **Copy before anything is overwritten, in two ways.** The commander
   records the damaged database's current bookmark, and exports it into
   a fresh **evidence database** beside it and into the backup store.
   Nothing is restored until both exist and the evidence database's row
   counts match the damaged one's.
4. **Blue/green for databases means a second database during a
   recovery, not a standing copy.** Because a restore is in place, the
   damaged data is the one that moves aside: the evidence database is
   the kept "blue", and the product's own database, restored, is the
   "green" it keeps serving from. Nothing has to be re-pointed, so no
   build or binding change sits between the restore and reopening. A
   database that has been deleted, or damage older than 30 days, takes
   the other path: load the newest good export into a new database and
   switch the binding by a landing (case B step 3 of the disaster
   recovery runbook). A standing second copy of every database, written
   to all the time, is not adopted: the database has no replication to
   another database, so we would write everything twice in our own
   code, for a recovery we can already do in an hour.
5. **Restore to a bookmark from before the damage.** A bookmark is saved
   before every risky change to a database, and CD records one before
   every remove and purge (ZDD-011). Only when there is none is the
   restore to a time, taken from the deploy records (when the broken
   version first took traffic); it can lose about two minutes more.
   Either way the data is checked before the next move. Jim approves the
   restore; the bookmark it returns is written into the incident record.
6. **Run the version that fits the restored database.** The migration
   runner's own table, restored with the rest, says which schema the
   database is at. Deploy records hold the schema each version needs,
   so the commander delivers the newest version at or below it that
   passed its checks, straight to 100%, from the last 100 versions; an
   older one is rebuilt from its commit on `main`. The target is
   **pinned** in the same step, so no landing, and no weekly rebuild,
   puts the broken commit back.
7. **Revert before unpinning.** An agent opens the revert of the broken
   change, Jim approves, the gate lands it. Only then is the pin
   cleared. A fix forward comes later, as a normal change that earns
   `s1`.
8. **Reopen in two steps.** `read-only` first: smoke checks and the
   product's data invariants (the ones `s1` uses) run against
   production. Then `open`, by Jim.
9. **Deleted stays deleted, before anyone is served.** A restore brings
   back people who asked to be deleted after the good minute. Their
   requests are in the evidence database. Before the product leaves
   `closed`, every deletion, consent withdrawal and account closure
   recorded after the good minute is read from the evidence database
   and applied again to the restored one. Blue Eel's after-restore
   runbook is the model; it becomes a step in `product_db` that every
   product gets.
10. **Win back lost data from the diff, carefully.** A tool compares
    the evidence database with the restored one, table by table, and
    lists what was added, changed and removed after the good minute.
    Then:
    - rows in tables the broken change never touched are put back, as
      new history, never by overwriting;
    - rows the broken change could have written are listed for Jim, or
      the product's manager, to accept or drop, since some of them are
      the damage;
    - nothing is put back for a person whose deletion was replayed in
      item 9;
    - every row put back is recorded with the incident it came from.
11. **The evidence database is personal data with a short life.** It is
    readable only by the recovery tool, deletion requests that arrive
    during the recovery are applied to it too, and it and its export
    are deleted when the incident closes or after 30 days, whichever is
    first. The retro says what could not be won back, and the risk
    reviewer decides whether people must be told.
12. **Rehearsed in `s1`, twice a year and after any change to the
    playbook.** The drill seeds a product's `s1` database with
    generated data, breaks it on purpose, and runs all six moves
    against the clock. A step that was never rehearsed is marked so in
    the runbook, as the break-glass plan does.
13. **Targets.** For damage found within 30 days: lose at most the
    minutes between the good minute and the stop, less whatever item 10
    wins back, and be serving again within 2 hours of Jim's first
    approval. This tightens decision 0003's tier 1 (24 hours and 4
    hours), which stays the target for the export path.

14. **Two lights on pane say whether we could recover today.** Jim,
    2026-12-24 06:49 UTC: "We should have lights in our pane dashboard
    showing when we last did a test and if we have appropriate backups
    per our plans." Pane has no backup or restore light today; its
    Data group holds only "Fan feedback export" and "Account
    deletions". Two rows join that group in
    `standards/repo-health.toml`, each fed by a report a job writes,
    never by someone's memory:
    - **Backups.** Green when every database and store in the
      [backup inventory](../backups/inventory.md) has what its plan
      promises: point-in-time restore reaching back the full window,
      and an export in the backup store no older than its plan allows,
      that decrypts and loads. Yellow when one is late by less than a
      day. Red when one is missing, late, unreadable, or not in the
      inventory at all. The drill-down lists each database with its
      newest export and its age.
    - **Restore test.** Shows the day of the last drill of this
      playbook and of the last export drill, and whether each passed.
      Green within 190 days of a passing playbook drill and 35 days of
      a passing export drill; yellow past that; red at 270 and 60 days,
      after a failed drill, or when there has never been one.

    Both will be red on the day they ship: no export runs yet and no
    drill has been held. That is the truth, and the to-dos here are
    what turn them green.

## What is missing today

| Needed | Today |
| --- | --- |
| Stop switch | Blue Eel only, by landing a PR |
| Schema level in deploy records | No deploy records yet (deploy decision 0001, phase 2); `/version.json` names only the commit |
| Migration runner that records the schema | A to-do of deploy decision 0004 |
| Evidence copy and diff tool | Nothing |
| Replay of deletions as a `product_db` step | Blue Eel's SQL file; [to-do](../issues/backups-honor-deletes.md) |
| A place to rehearse | `s1` is designed, not built |
| Nightly exports for damage older than 30 days | To-dos, not built |
| Lights on pane for backups and restore tests | None |

Until these exist the runbook says, step by step, what to do by hand
with what we have.

## Downsides

- Jim is needed at four points (stop, restore, reopen, accepting
  suspect rows). At night that is the slowest part of the 2 hours.
- The evidence database doubles a product's stored data for up to 30
  days, and holds personal data in a second place.
- Winning data back is judgment, not mechanics, for every table the
  broken change touched. Some loss is final, and the plan says so
  rather than hiding it.
- The stop switch is one more thing every Worker must read on every
  request, and one more way to close a product by mistake.
- A restore can't split by person: everyone goes back to the good
  minute, including people whose data was fine.

## Cost at scale

| | Money a month | Tightest free limit | Claude Code effort |
| --- | --- | --- | --- |
| Now (about 6 products with a database, each far under 1 GB) | $0. Point-in-time restore is free; an evidence database lives at most 30 days inside the included 5 GB; the stop switch is one cached read | The 5 GB of included database storage, if a large product were copied | About 9 PRs: the switch, the copy and diff tool, the deletion replay step, the runbook's commands, the drill, the two lights |
| 5x | $0 | Same | 1 small PR per product for its diff rules and invariants |
| 100x | $0 in a quiet month; a recovery of a 10 GB database would cost about $7.50 for its month of evidence | Database size: a restore and an export both slow down as a database nears its 10 GB limit, which is its own reason to split by then | The same per product |
