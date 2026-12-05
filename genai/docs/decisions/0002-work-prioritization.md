# 0002. Agent effort follows Jim's weighted priorities, with a spike budget

- Status: Proposed (Jim asked for it, 2026-12-05)
- Date: 2026-12-05
- Deciders: Jim
- Number: project-local (genai)
- Plan: [2026-12 work prioritization](../plans/2026-12-work-prioritization.md)
- Builds on: [decision 0013](../../../standards/docs/decisions/0013-credit-window-scheduler.md) (product share), [decision 0006](../../../standards/docs/decisions/0006-one-file-per-issue.md) (issue files), genai decision 0001 (weekly credit pacing, [PR 1209](https://github.com/jimhillr/monorepo/pull/1209), which decides how many threads)

## Context

Jim, 2026-12-05: "I'd like to think about some formal way to ensure the
most important work is being built by our agents. This will always be
imperfect and a good balance of working multi-threaded on multi projects
while also putting the most effort into the highest priority is what we
are looking for. Also doing some design work or spikes on lower priority
might make sense." He wants it surfaced in pane.

Today `chores next-task` works projects in strict list order from
`issues/README.md`, balanced only product against platform, and Jim's
real priorities arrive in chat and go stale.

## Options

1. **Keep the ordered lists, update them more often.** No build. Strict
   order still lets project #1 take every thread and #6 none, and nothing
   shows Jim whether effort follows his ranking.
2. **Weighted shares plus a spike budget (chosen).** Jim gives each
   project a status and a weight; next-task fills each slot with the
   project furthest below its target share, under a per-project thread
   cap, after interrupts and a 10% spike budget. Pane shows targets
   against actual effort. A local command and a TOML file: $0.
3. **A scoring model per issue (value x urgency / size).** More precise
   in theory, but Jim would have to score hundreds of issues, and agents
   would score their own work. Too much upkeep for an imperfect signal.

## Decision

Option 2, as the plan describes:

- `genai/priorities.toml` holds Jim's priorities: the product/platform
  split, the spike share, and per project a status (`focus`, `active`,
  `low`, `hold`), a weight, and optional `until` and `max_threads`. It
  replaces the `# Priority Projects` and `# On Hold Projects` lists in
  `issues/README.md`. Only a human approval lands a change to it.
- The first cut is product work against other work, 50/50 (Jim,
  2026-11-28 and 2026-12-05: "The prioritization should also include
  something around 50/50 split for product work versus other work"). The
  target is `[split] product` in the file, the same number the weekly
  pacer uses; each slot goes to the half further below it, spikes and
  interrupts count toward their half, and a half with no workable issue
  gives its slot to the other rather than leaving it empty.
- Inside the half, `chores next-task` picks interrupts first, then a spike while spikes
  are under their share of the week's threads, then the project furthest
  below its target share with a workable issue and under its thread cap
  (default 2), then the usual issue order inside it. A starved `focus`
  project gets a planning spike that writes its next issues.
- Pane gets a Priorities page and a Today line showing the product and
  other work split and each project's target against actual effort, and later edits the file through a `pane-edit` PR.
- The weekly pacer decides how many threads; this decides which.

## Consequences

- Half of agent effort stays on products by rule, visible in pane.
- Jim ranks once and sees whether it holds, instead of restating
  priorities in chat.
- Several projects always move at once, and the top ones move fastest.
- Lower-priority projects still get design work and fixes, through
  spikes, without stealing focus.
- next-task, the issue format (`kind: spike`), the start-a-new-task skill
  and genai's rules change in phases 1 and 2.

## Cost at scale

| Scale | Money | Claude credits |
| --- | --- | --- |
| Now (37 projects) | $0 | About 5 threads to build; no extra cost per pick |
| 5x projects | $0 | Same; unlisted projects default to weight 1 |
| 100x projects | $0 | Same per pick; weights move to groups of projects, since Jim can't rank thousands |

## Downsides

- Effort is estimated from thread and merged-PR counts, not real usage.
- Weights can feel like false precision; pane's drag-to-order sets them.
- A stale priorities file misleads agents; `until` and `review_by` limit
  that.
