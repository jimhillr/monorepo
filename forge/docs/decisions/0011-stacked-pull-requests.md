# forge decision 0011: the gate lands stacked pull requests bottom first

- Status: Proposed (waiting on Jim)
- Date: 2026-12-08
- Deciders: Jim
- Asked by: Jim, 2026-12-08 18:10 UTC, on the Blue Eel stack (#1298 to
  #1314): "Can I approve them all at once? Won't the gate merges them out
  of order? Is there a way we can support stack prs like this in our
  gate?"
- Related: [decision 0007](0007-gate-pushes-to-both-forges.md) (the gate
  builds one commit and pushes it to both forges),
  [standards decision 0014](../../../standards/docs/decisions/0014-faster-pr-approvals.md)
  (one approval per stack), [merge gate roadmap](../plans/2026-12-merge-gate-roadmap.md),
  [`forge/merger/src/stack.rs`](../../merger/src/stack.rs)

## Context

A stack is a chain of changes where each branch is built on the one below
and every pull request targets `main`, so each one's diff on GitHub holds
its own commits and all the lower ones. On 2026-12-08 the Blue Eel stack
hit three problems:

1. **Out of order.** The gate lands changes in the order they became
   ready (approved and green), not stack order. #1305 became ready before
   #1304, landed with #1304's commits inside it, and #1304 had to be
   closed as superseded.
2. **Re-merges, new CI runs and lost approvals.** The gate squashes, so
   main gets the lower change's tree but not its commits. The upper
   branch's newest commit shared with main is then the stack's old fork
   point, and the three-way merge sees the lower change's lines twice; where
   the upper change edited those lines again, it was held as a conflict.
   Agents merged main into every branch above, which restarted CI (more
   than 30 minutes a run) and sometimes cleared Jim's approval.
3. **Red flags.** Nothing stopped an upper change from carrying a lower
   change that needs Jim's own approval.

## Decision

Stacks are the exception. Jim, 2026-12-08 18:30 UTC: "We should also try
hard to never stack PRs unless we have to. Try to keep changes as
independent as possible. Sometimes we have to stack but most of the time
we dont." So agents branch each change from `main` and keep it
independent; what follows is the safe path for the stacks that can't be
avoided.

The coordinator in `forge/merger` treats stacks as stacks, with no new
reads, labels or settings:

1. **Detect.** When the gate goes to land a change, it already fetches the
   head's history (commits only, 100 deep). Any other open change's head
   in that history, above main and above anything already landed, is a
   lower change of its stack ([`stacked_on`](../../merger/src/stack.rs)).
   The coordinator learns every open change's head from each forge read it
   already makes.
2. **Land bottom first.** A change with an open lower change waits. It is
   not blocked and keeps its place in the line; it lands as soon as the
   changes below it have landed (or been closed). It is never paged as
   stuck while it waits, and its pull request gets one comment saying what
   it waits for. So Jim can approve a whole stack at once, in any order.
3. **Merge from the lower change, not the old fork point.** When a lower
   change has landed, the gate merges the upper change using the lower
   change's head as the merge base ([`stack_base`](../../merger/src/stack.rs)):
   main already has everything up to that commit, so the upper change
   brings only its own lines. A branch that merged main in since keeps
   the shared commit as its base. No agent has to touch the branch, so its
   head, green checks and approval all stand, and the next change lands in
   minutes instead of after another CI run.
4. **Jim's `merge-next` lands a stack in one step.** Jim's `merge-next`
   label (front of the line, already Jim-only) on an approved upper change
   lands it now, with the open changes below it inside the one landing
   commit. The gate then closes those lower pull requests as landed. This
   replaces the old "retarget the top PR and approve once" steps, which
   relied on GitHub auto-merge that the gate now forbids.
5. **Red flags stay with Jim.** A change can't land ahead of a lower one,
   so a red-flag lower change waits for Jim's own approval and everything
   above it waits too. The only way past it is Jim's own label or Jim
   closing it. The upper change's approval rules already see the lower
   change's files, because its diff holds them.
6. **One commit, both forges.** Nothing about the landing commit changes:
   it is built once and pushed to both forges, so their SHAs stay
   identical (decision 0007).

How agents build stacks is under "Stacked pull requests" in
[`standards/docs/pull-requests.md`](../../../standards/docs/pull-requests.md):
every pull request targets main, its branch is built on the one below, a
`Stack:` line lists the stack, and nobody merges main into a branch above a
change that just landed.

```mermaid
flowchart LR
  A[#1304 approved] --> L1[gate lands #1304]
  B[#1305 approved first] --> W[waits: stacked on #1304]
  L1 --> M[#1305 merged from #1304's head onto main]
  W --> M
```

## Options

| Option | Cost | Why or why not |
| --- | --- | --- |
| Detect from history, land bottom first, merge from the lower head (chosen) | $0; no extra reads | Works with stacks as threads build them today, keeps every approval and check |
| Hold every change whose GitHub diff overlaps another open one | $0; one files read per open change | Can't tell a stack from two unrelated changes to one file |
| Rebase each upper branch after a landing (gate pushes to the branch) | $0 | A push restarts CI and clears approvals: the problem itself |
| Only the top pull request is ever approved (the 0014 retarget) | $0 | One huge diff and one commit for the stack; still possible with `merge-next` |
| GitHub merge queue or a third-party stack tool | Free to $50 a developer a month | GitHub-only, a new vendor, and our gate must stay the one writer of main |

## Cost at scale

A stacked change costs one extra lease the first time the gate tries it
(the lease, the history fetch and the report: 3 Worker subrequests), then
nothing until the change below it lands. Each lease carries the newest 50
landings (about 4 KB). Each saved re-merge saves a CI run of the projects
the stack changes (about 30 minutes of runner time on GitHub for Blue
Eel).

| Scale | Projects | Money a month | Tightest free limit | Claude Code effort |
| --- | --- | --- | --- | --- |
| Now | 31 | $0 | Workers Free, 50 subrequests a run: a stacked change uses 3 once | This PR; agents stop re-merging stacks |
| 5x | 155 | $0 | Same; more stacks mean more one-time waits, still a few a day | None more |
| 100x | 3,100 | $0 | The gate lands one change at a time, stacked or not; stacks don't change that ([batches and lanes](../issues/forge-gate-batches-and-lanes.md)) | None more |

## Downsides

- A stack is found only when the gate first tries the upper change, so
  that one try is spent. A stack deeper than 300 commits (100 until 2026-12-22) isn't found.
- If a lower change is pushed again and the upper branch isn't merged
  forward, the old lower head is no longer open, so the upper change can
  land with the lower change's old commits. Its own approval covered them,
  and the lower change then lands its newer lines on top. Tracked in an
  issue.
- The CI fallback (`chores land` in Gate Land) doesn't know about stacks
  yet: during a Worker outage it lands in ready order, as before. Tracked
  in an issue.
- GitHub keeps showing an upper pull request's diff with the lower
  change's lines after that change lands, because the squash doesn't share
  its commits. The landing commit has only the upper change.
