# 0036: Agent actors spend spare credits on audits, not MRs

- Status: Proposed (Jim asked for it, 2026-11-29)
- Date: 2026-11-29
- Related: [actors](../actors.md), [audits](../audits.md),
  [`run-an-actor`](../../../.agents/skills/run-an-actor/SKILL.md),
  [decision 0013](0013-credit-window-scheduler.md)

## Context

Jim, 2026-11-29: "Do we have enough work running to use up our credits?
I have a thought..if our PR budget is too slow to use all the credits, we
should establish processes that need credits but don't result in
significant PR traffic (things such as audits, deep reviews of existing
patterns, reconciliation of design flaws, etc...)" And a few minutes
later: "can we setup a set of agent actors that are focused on specific
things. Like agents who are hyper focused on each of the domains, kinds,
etc.. so they are constantly checking the state of our projects and
ensuring they are continuously improving."

We didn't. At 14:14 UTC that day one thread was working, and 35 MRs had
already been opened on GitLab since 00:00 UTC, over the 30 a day budget
(`standards/reviewers.toml`), so no more PR work could start until the
next UTC day. The budgets also allow at most 5 threads touching a forge
at once. Since the GitHub suspension the hourly credit window check
(decision 0013) is off, because its bursts of new PR threads would break
those budgets.

## Options

| Option | Money | Free-tier and budget effect | Build effort |
| --- | --- | --- | --- |
| A. Agent actors (one lens each) run audits whose findings go to an inbox in project files; one harvest MR a day lands them (chosen) | $0 | At most 1 new MR a day and a few dozen writes; credits used as fully as the credit window allows | This MR (a skill, a catalog page, this record); about 1% of the month's Claude Code budget |
| B. Each audit opens its own MR | $0 | One MR per audit, competing with product work for the 30 a day | Smaller skill, but defeats the point |
| C. Audit threads push to one shared `audits` branch | $0 | 1 MR a day, but many pushes and race conditions on one branch | Similar to A, more failure modes |
| D. Keep only PR work | $0 | Credits stay unused whenever the MR budget is spent | None |

## Decision

Option A, as written in [actors.md](../actors.md),
[`standards/actors.toml`](../../actors.toml), [audits.md](../audits.md)
and the [`run-an-actor`](../../../.agents/skills/run-an-actor/SKILL.md)
skill:

- Twenty-one agent actors, each with one lens: a product (seven), a
  domain (risk, cost, requirements, quality, docs, web, performance,
  operate, secrets, decisions), the planes, or a kind (libraries, services, tooling). Each
  run of an actor reads its charter and its last reports, picks the
  target in its scope it looked at least recently, and says how that
  target moved since. Its reports are its memory, so there is no
  standing thread per actor.
- A run makes no forge writes. It works in its own clone, makes
  up to ten issue files and a report, and leaves them as one
  `git format-patch` file in `/mnt/project-files/audits/inbox/`.
- Once a day, after the MR budget resets at 00:00 UTC, a harvest applies
  every finished patch and opens one MR.
- The catalog starts with four product audits (live UX, requirements
  against reality, user docs, end-user risk) and six cross-cutting ones
  (decision drift, pattern drift, docs truth, issue backlog, cost drift,
  performance budgets),
  which cover Jim's "deep reviews of existing patterns" and
  "reconciliation of design flaws".
- The coordinator starts actor runs for the threads decision 0013's
  rule asks for that PR work can't take (the MR budget is spent, five
  threads touch a forge, or no issue is workable), product actors first
  while product work is under half. Product actors' runs count toward
  the product share. Runs start only with headroom in both the
  five-hour and the seven-day window, at most 4 per hourly check (Jim,
  2026-11-29: "don't overdo audits unless there is both hourly window
  and weekly window headroom"; the test is in decision 0013).

## Consequences

- Credits get used on days the MR budget runs out by midday, and the
  extra MR traffic is one MR a day.
- Audit findings feed the normal issue loop, so the backlog grows with
  well-evidenced work, much of it product work.
- Findings wait up to a day in project files, outside git. The inbox is a
  staging area, like `resume-after-git/`; the committed report is the
  record.
- The pick reads the rotation from folders by hand; a `chores next-actor`
  command should replace that once the catalog settles
  ([issue](../../../chores/issues/chores-next-actor.md)).
- How actor runs are scheduled (by the credit window, or a scheduled
  task per actor) is Jim's call, asked in the thread that wrote this
  record.

## Cost at scale

| Scale | Money | MRs | Claude credits |
| --- | --- | --- | --- |
| Now (21 actors) | $0 | 1 a day | Only what the credit window leaves after PR work; a run is about 5 to 10% of a five-hour window |
| 5x projects (about 60 actors) | $0 | 1 a day, larger | Same cap; each actor runs less often, so the rotation stretches from days to weeks |
| 100x projects | $0 | 1 a day would be too large; split the harvest by plane | Same cap; actors would need to cover groups of projects, like `small_products` |

## Downsides

- A burst of audits could file more issues than agents work. The ten per
  audit cap and the `issue-backlog` audit keep that in check.
- Two audits may review the same thing. The claim file and the 24-hour
  rule make that rare, and the harvest drops duplicate issue files.
