# 0002. Agent effort follows Jim's usage percentages inside a 50/50 split

- Status: Accepted (Jim approved PR 1210, 2026-12-05 21:42 UTC)
- Date: 2026-12-05
- Deciders: Jim
- Number: project-local (genai)
- Plan: [2026-12 work prioritization](../plans/2026-12-work-prioritization.md)
- Builds on: [decision 0013](../../../standards/docs/decisions/0013-credit-window-scheduler.md) (product share), [decision 0006](../../../standards/docs/decisions/0006-one-file-per-issue.md) (issue files), [genai decision 0001](0001-weekly-credit-pacing.md) (weekly credit pacing, which decides how many threads)

## Context

Jim, 2026-12-05: "I'd like to think about some formal way to ensure the
most important work is being built by our agents. This will always be
imperfect and a good balance of working multi-threaded on multi projects
while also putting the most effort into the highest priority is what we
are looking for. Also doing some design work or spikes on lower priority
might make sense." He wants it surfaced in pane.

Today `chores next-task` works projects in strict list order from
`issues/README.md`, balanced only product against platform, and Jim's
real priorities arrive in chat and go stale. Jim then added: "The
prioritization should also include something around 50/50 split for
product work versus other work", and "Maybe the prioritization feature
in pane can include how much work is outstanding by project and some
estimate of how many weeks of Claude usage would be required to finish.
Then the prioritization UI could let me decided what percentage of usage
to use capping the total at 50% for product and 50% for other."

## Options

1. **Keep the ordered lists, update them more often.** No build. Strict
   order still lets project #1 take every thread and #6 none, and nothing
   shows Jim whether effort follows his ranking.
2. **Usage percentages per project inside a 50/50 split, plus spike rows
   (chosen).** Jim sets a percentage of the week's usage per project,
   capped at 50% for product and 50% for other work; next-task fills
   each slot from the half further below target, then the project
   furthest below its percentage, under a per-project thread cap. Pane
   shows outstanding work, weeks to finish and target against actual. A
   local command and a TOML file: $0.
3. **A scoring model per issue (value x urgency / size).** More precise
   in theory, but Jim would have to score hundreds of issues, and agents
   would score their own work. Too much upkeep for an imperfect signal.

## Decision

Option 2, as the plan describes:

- `genai/priorities.toml` holds Jim's priorities: the product share
  (`[split] product = 50`, the same number the weekly pacer uses), a
  spike percentage per half (5% + 5%), and per project a `usage`
  percentage or a status (`low`, `hold`), with optional `until` and
  `max_threads`. Product percentages plus product spikes may not exceed
  the product share, and the same for other work; the audit checks it.
  A half's unallocated percentage is shared by its unlisted (`active`)
  projects. The file replaces the `# Priority Projects` and `# On Hold
  Projects` lists in `issues/README.md`. Only a human approval lands a
  change to it.
- Each slot first goes to the half further below its target; spikes and
  interrupts count toward their half, and a half with no workable issue
  gives its slot to the other rather than leaving it empty.
- Inside the half, `chores next-task` picks interrupts first, then a
  spike while that half's spikes are under their percentage, then the
  project furthest below its percentage with a workable issue and under
  its thread cap (default 2), then the usual issue order inside it. A
  starved `focus` project gets a planning spike that writes its next
  issues.
- `chores priorities` estimates each project's outstanding work (its
  workable issue files, sized `s`, `m` or `l`) and weeks to finish at
  its percentage, from how many threads a week of usage buys.
- Pane gets a Priorities page and a Today line: the product and other
  work split gauge, and per project its percentage, actual usage,
  outstanding work and weeks to finish. Later Jim edits it there with
  sliders capped per half, saved as a `pane-edit` PR.
- The weekly pacer decides how many threads; this decides which.

## Amendment: to-dos wait for each other (Jim, 2026-12-26)

"We need to introduce some kinda of sequencing into our todos such that we do
most valuable work first without churning on polish. Some todos can be blocked
by others." Percentages choose between projects; `blocked_by` and
`replaced_by` now order the to-dos themselves
([Which to-do comes first](../../../standards/docs/issue-management.md#which-to-do-comes-first)).
Option 3, a score per issue, stays rejected: a link is a fact an agent can
check, a score is a guess. Polish has a level of its own, `polish`, which every project's other work
goes ahead of ([Polish comes last](../../../standards/docs/issue-management.md#polish-comes-last)).

## Consequences

- Half of agent effort stays on products by rule, visible in pane.
- Jim sets percentages once, sees what each costs in weeks, and sees
  whether effort follows them, instead of restating priorities in chat.
- Several projects always move at once, and the top ones move fastest.
- Lower-priority projects still get design work and fixes, through
  spikes, without stealing focus.
- next-task, the issue format (`kind: spike`, optional `size`), the
  start-a-new-task skill and genai's rules change in phases 1 and 2.

## Cost at scale

| Scale | Money | Claude credits |
| --- | --- | --- |
| Now (37 projects) | $0 | About 5 threads to build; no extra cost per pick |
| 5x projects | $0 | Same; unlisted projects share their half's unallocated percentage |
| 100x projects | $0 | Same per pick; percentages move to groups of projects, since Jim can't set thousands |

## Downsides

- Usage is estimated from thread and merged-PR counts, not real usage,
  and weeks to finish only counts work already written as issues.
- Percentages can feel more exact than they are; pane shows them as
  targets beside the actual.
- A stale priorities file misleads agents; `until` and `review_by` limit
  that.
