# Check how Google sees our sites

- **Kind:** recurring (due 60 days after the last one, overdue at 90)
- **Status:** last done 2026-12-23 (the date that counts is in
  [repo-health.toml](../../repo-health.toml))
- **Time:** about 5 minutes for Jim; an agent does the rest
- **Cost:** $0

## What it's for

Google can drop, skip or flag our pages without anything here failing.
Until the search jobs run
([to-dos](../../../operate/issues/search-presence-phase-3-index-drift.md)), someone
has to look. Pane's **Google search audit** light, under Quality, says when
that last happened: green, yellow from 60 days, red from 90 (Jim,
2026-12-24).

## Why a person

Search Console opens only for an owner of the property, which is Jim
(WEB-502 in [web.md](../web.md)). Its security issues and manual actions
have no API at all.

## Before you start

- Signed in to [Search Console](https://search.google.com/search-console)
  as an owner, with the **domain** property `jimhillr.com` picked.

## Steps

1. Open **Indexing → Pages** and press **Export**. Under "Why pages aren't
   indexed", open each reason and export that too: the first export gives
   only counts, and these name the addresses.
2. Open **Security & Manual Actions**, both pages. Anything but "No issues
   detected" is an incident: follow
   [the flag runbook](search-reputation-flag.md).
3. Give the exports to a thread and say what step 2 showed.
4. An agent turns each finding into an issue file, or says why it is meant,
   as in [PR 2077](https://github.com/jimhillr/monorepo/pull/2077). In the
   same PR it sets `last` in the check's `[domain.row.review]` in
   `standards/repo-health.toml` to the day Jim looked.

An agent never moves `last` without a check behind it: that only hides the
light.

## Where secrets go

None.

## Verify

The PR that moves `last` lands and pane deploys; the light is green and
says "last checked" with the new date.

## Undo or rotate

None. If the date was wrong, put the old one back.
