---
name: run-an-actor
description: Run one agent actor (a standing lens on a domain, plane, kind, product or kind of visitor, listed in standards/actors.toml) - pick its next target, run a read-only audit from standards/docs/audits.md, and leave the findings in the audit inbox with no MR of its own; or harvest the inbox into the day's one audits MR. Use when asked to run an actor or an audit, when credits are idle but the MR budget is spent, or for the daily harvest.
---

# Run an actor

Read `AGENTS.md`, [standards/docs/actors.md](../../../standards/docs/actors.md)
and [standards/docs/audits.md](../../../standards/docs/audits.md) first:
the roster, the audit catalog and the AUD rules. A run makes **no forge
writes** (AUD-001): no push, branch, merge request, comment or forge issue.

## 1. Pick

1. **Actor.** Use the one your thread names. Otherwise take the actor in
   `standards/actors.toml` that has gone longest without a run (a product
   actor while products are under half of the working threads, which the
   coordinator tells you).
2. **Memory.** Read the actor's charter and rules, and its last reports:
   `grep -rl "^- Actor: <actor>" */docs/audits/ */*/docs/audits/
   standards/docs/audits/` in your clone, and the same in
   `/mnt/project-files/audits/inbox/`. Note what it found last time and
   whether those issues were worked.
3. **Target and audit.** From the actor's scope (`products`, `all`, a
   plane or kind read from each project's `docs/project.toml`, or a list),
   take the target this actor has looked at least recently, never-looked
   first, skipping on-hold projects. Take the first audit in its list
   that target hasn't had from this actor, else the one longest ago.
4. **Claim.** Create
   `/mnt/project-files/audits/inbox/<YYYY-MM-DD>-<actor>-<audit>-<target>/`
   (the target with `/` turned into `-`) and write `claimed.txt` with the
   time. Read the inbox again ten seconds later; if another thread holds
   the same target from the last 24 hours, pick again.

## 2. Audit

Do what the catalog row says, deeply (AUD-007), through the actor's lens:
read every file in scope and check each claim against the code or the
live site. Read the standards in the actor's `rules` and the athenaeum
notes they cite. For live sites use the pre-installed Playwright
(screenshots into the inbox folder, not the patch). For `risk`, run
dependency scans read-only and never probe a site beyond normal use.

If a finding puts end users at risk now (AUD-006), message the coordinator
right away with the evidence, then carry on.

## 3. Write the findings

1. In your clone, on a local branch, write up to ten issue files with
   `chores new-issue` (the `write-issue` skill), each linking the report.
   Check existing issues first (`mise run //:issues`) and list duplicates
   as "already tracked".
2. Write the report at its repo path (AUD-005):
   `<target>/docs/audits/<YYYY-MM-DD>-<actor>-<audit>.md`, or
   `standards/docs/audits/` for a repo-wide target. Start it with
   `- Actor: <actor>`, `- Audit: <audit>` and `- Target: <target>` lines,
   then `## Since last look` (better, same or worse since this actor's
   last report, and why), `## Scope`, `## Findings` (each with evidence
   and its issue file), `## Smaller notes`, `## Already tracked` and
   `## Not checked`.
3. Run `mise run //:issues -- --check`, then commit locally as
   `audits: <actor> actor, <audit> of <target>` and write the patch:
   `git format-patch -1 --stdout > <inbox folder>/findings.patch`. Copy
   the report to `<inbox folder>/report.md`.
4. Write the empty `READY` file last.

Post one short reply: the actor, the target, the top three findings, and
that the daily harvest will land them. Then resolve the thread.

## Harvest (once a day)

Run when your thread says "harvest", after 00:00 UTC so the day's MR
budget is fresh.

1. Collect every inbox folder with a `READY` file. Branch from the
   latest `main` and apply each patch with `git am -3`. A patch that
   won't apply stays in the inbox with a `conflict.txt` saying why.
2. Run `mise run //:issues -- --check` and `mise run //:audit`; fix what
   fails in a commit of your own, and drop an issue file that duplicates
   another.
3. Open one draft MR, "audits: findings from <date>", with the
   `open-pull-request` skill, listing each actor, target and report. It
   is usually `docs-only`.
4. Move the applied folders to
   `/mnt/project-files/audits/harvested/<date>/`. Folders claimed more
   than 24 hours ago with no `READY` go to
   `/mnt/project-files/audits/abandoned/`.
