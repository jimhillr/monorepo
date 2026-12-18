<!--
Keep any attribution lines your agent platform requires above everything else.

Six sections (Jim, 2026-11-27): Attention first, then five summaries, plus
Screenshots when the PR changes what users see (Jim, 2026-12-09). Keep the first four short and useful; put
everything else in Details or in a committed plan, decision, issue file or
doc that Details links to. `chores pr-body` writes this shape, and the PR
summary check (PR-001) warns when a section is missing, a tag is unknown
or a summary is over its limit.
See "Pull request descriptions" in standards/docs/pull-requests.md.
-->

## Attention

<Run `chores badges` and paste its bullets: one requirements, one cost, one risk and one docs tag. See "Attention tags" in standards/docs/pull-requests.md.>

## What changed

<At most 50 words: what this PR changes.>

## Why

<At most 50 words: why it changes, and any engineering tradeoffs.>

## Cost changes

<Under 25 words: money, free-tier usage or Claude budget this changes, or "None.". A PR that adds or edits a plan or decision names its cost Now, at 5x and at 100x the projects instead (standards/docs/cost.md, "Cost at scale").>

## Risk changes

<Under 25 words: risk to end users (privacy, data, security) this changes, or "None.">

## Screenshots

<Required when this PR changes what users see (before and after table from `chores screenshots publish`, or "None." and why nothing visible changes) OR changes network traffic patterns / system dependencies (screenshot of the updated system diagram in `standards/docs/system-diagrams.md`). Delete this section otherwise. See "Screenshots" in standards/docs/pull-requests.md.>

## Details

<Anything else: the issue it closes, how it was tested (hooks passed, checks that didn't run), what a reviewer should look at closely, links to the plan or decision.>
