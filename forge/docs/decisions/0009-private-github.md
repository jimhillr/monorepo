# forge decision 0009: take CI off forge runners, then make GitHub private

- Status: Proposed (waiting on Jim)
- Date: 2026-12-06
- Deciders: Jim
- Asked by: Jim, 2026-12-06 21:23 UTC: "lets look at long term vision and
  current state and developer and plan/technical roadmap to remove as much
  from ci runners as possible and get the repo turned private."
- Plan: [Take CI off forge runners and make GitHub private](../plans/2026-12-private-github.md)
- Related: [forge roadmap](../roadmap.md#long-term-return-github-to-a-private-repository),
  [decision 0002](0002-hosting-direction-flux-oxide.md),
  [decision 0006](0006-prebuilt-ci-tools.md),
  [decision 0007](0007-gate-pushes-to-both-forges.md),
  [decision 0008](0008-reviewer-runner-and-private-github.md),
  [deploy decision 0001](../../../deploy/docs/decisions/0001-deploy-domain.md)

## Context

Jim wants `jimhillr/monorepo` on GitHub private again (forge roadmap, Jim
2026-12-02). On 2026-12-06 the repository used about 6,000 billable Actions
minutes a day, about 90 times what a private repository gets on GitHub Free
(2,000 a month). GitLab Free gives 400. On a private repository GitHub Free
also stops enforcing rulesets, and drops CodeQL and private vulnerability
reporting. Pane and the game download evals read GitHub anonymously. The
plan has the measurements and the full list.

## Decision

1. **Forges only store git and show reviews.** Bots, schedules, deploys and
   heavy CI move off forge-hosted runners to the domain that owns them:
   Cloudflare Workers for the gate, reviewer, label and summary bots
   (Workers Free); the deploy Worker for releases; product Workers for live
   data; and one runner we control for trusted CI.
2. **One trusted CI run per ready change**, `mise run //:pr-ci` on a
   pinned image with prebuilt tools (decision 0006), posting one
   `jimhillr/checks` status to whichever forge holds the change. Drafts are
   checked by the git hooks in the author's own sandbox.
3. **Forge minutes are break-glass only.** Each forge keeps a workflow that
   can run the same command when our runner is down; on a normal day it
   uses 0 minutes.
4. **Seven phases, in the plan's order.** Phases 1 to 6 are reversible and
   start on approval. Phase 7 (flipping visibility) is a human task with a
   runbook, done by Jim only after seven days in a row under 60% of the
   private allowance and with every public dependency cleared.
5. **Two later choices are asked separately**, each with its cost, when
   their phase starts: the runner seat (FluxCloud box, Cloudflare
   Containers, or stay public) at phase 4, and GitHub Pro ($4 a month, for
   rulesets on a private repository) at phase 7. Approving this decision
   spends nothing.

## Options

| Option | Money a month now | Private allowance used | Verdict |
| --- | --- | --- | --- |
| A. Move compute off forge runners, then flip (recommended) | $0 for phases 1 to 3, 5, 6; runner about $15 to $30 (box) or $40 to $60 (Containers); $4 Pro | About 0 on a normal day | Fits every rule: forge only, two forges, Cloudflare first, hard cap |
| B. Trim Actions CI only and flip | $0, or overage | 2,000 a month can't hold about 30 changes a day at even 5 minutes each (about 4,500) | Stalls CI within days each month |
| C. Pay for GitHub Team or extra minutes | $4 a user plus about $0.008 a minute, about $1,400 at today's pace | Billed, no hard cap | Breaks "GitHub only as a forge" and free plans first |
| D. Stay public | $0 | n/a | Leaves Jim's goal undone; still worth phases 1 to 3 for GitLab's minutes |

## Cost at scale

From the plan (31 projects now; about 30, 150 and 3,000 changes a day):

| Scale | Projects | Money a month | Tightest free limit | Claude Code effort |
| --- | --- | --- | --- | --- |
| Now | 31 | $4 Pro plus a $15 to $30 box (or $40 to $60 on Containers) | Runner hours, about 4 of 24 a day | About 25 to 35 PRs once |
| 5x | 155 | $4 plus $30 to $60 (two boxes) | Runner hours, about 20 a day | About 4 PRs a month |
| 100x | 3,100 | $4 plus $300 to $600, the trigger for our own FluxNodes | Runner hours and Workers Free requests (Workers Paid $5) | About 10 PRs a month |

## Downsides

- A runner we run is a new thing to keep up, and a new place for secrets.
  It holds no deploy tokens until phase 5, and self-hosted runners are only
  safe once the repository is private.
- Going private removes GitHub's free CodeQL, push protection and private
  vulnerability reporting; phase 7 waits for our replacements.
- Stars, watchers and public forks are lost or detached by the flip, and
  that part can't be undone.
