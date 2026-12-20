# forge decision 0009: take CI off forge runners, then make GitHub private

- Status: Accepted (Jim approved PR 1255, which proposed it, on GitHub 2026-12-06 21:54 UTC)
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
   data; and one runner port with three seats for trusted CI.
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
5. **No GitHub upgrade; `main` is guarded by what we own** (Jim,
   2026-12-06: "I'm trying to reduce my dependency on GitHub not upgrade
   it"). GitHub Free stops enforcing rulesets on a private repository, so:
   GitLab protected branches (free on private projects) let only the gate
   write `main` there; agents push to GitHub only through a push guard on
   the secrets broker that refuses `main`, and never hold a GitHub write
   token themselves; and the gate compares both forges' `main` with its
   ledger, stops landings, restores a stray commit and pages Jim. Details
   in the plan, "Guarding main without rulesets".
6. **Small prebuilt binaries, and nothing waits on a runner** (Jim,
   2026-12-06: "All the cicd processes should just be simple pre-compiled
   binaries ... that can basically be run anywhere with really small
   runners and tiny images"). Every CI and CD step is a pinned, prebuilt
   static binary (decision 0006); steps that build nothing run on the
   smallest runner or a scratch image; and a step that would sit idle
   ends and hands off to an event, with waiting done in Workers and
   Workflows. That makes switching seats a switch, not a rewrite. The
   cutover to private waits until the minutes come down (Jim,
   2026-12-06).
7. **Runner seats and private-repo cap** (Jim, 2026-12-06: "implement the
   cloudflare containers option as our second vendor, but not turn it on.
   We will use GitHub until we have cash flow to support containers.";
   amended Jim, 2026-12-15: "Capping ready-PR volume to <= ~13 PRs/day at
   5 min/PR (and never running CI on draft PRs) should be the plan. We
   should ensure our left hook validations are doing all that same checks
   as CI such that CI fails incredibly rarely."): forge-hosted runners stay
   the active seat, with Cloudflare Containers built, tested locally and
   switched off in pane (\$0 spend until Jim turns it on), and a
   self-hosted Flux box designed and off. Once non-CI workflows move to
   Cloudflare Workers / Job Engine (phases 1, 3, 5) and PR CI runs only on
   ready PRs at <= 5 min/PR (phase 2), capping ready-PR volume at
   `prs_per_day = 13` (~390 PRs/month × 5 min = ~1,950 min/month) with
   full lefthook/CI parity keeps private GitHub inside GitHub Free's 2,000
   minutes/month at \$0/month — no Containers spend is required before
   flipping to private.

## Options

| Option | Money a month now | Private allowance used | Verdict |
| --- | --- | --- | --- |
| A. Move non-CI off forge runners, cap ready PRs <= 13/day at <= 5 min/PR (no draft CI, full lefthook parity), Containers built & off (Jim's choice, 2026-12-15) | \$0 (\$40 to \$60 later if/when Jim turns Containers on) | <= 1,950 of 2,000 free min/mo | Fits every rule at \$0/mo: forge only, two forges, Cloudflare first, hard cap |
| B. Trim Actions CI without capping PR volume | \$0, or overage | 2,000 a month can't hold about 30 changes a day at 5 minutes each (about 4,500) | Stalls CI within days each month |
| C. Pay GitHub (Pro for rulesets, Team, or extra minutes) | \$4 a month (Pro) or \$4 a user (Team), plus about \$0.008 a minute, about \$1,400 at today's pace | Billed, no hard cap | Rejected by Jim, 2026-12-06: less GitHub, not an upgrade |
| D. Stay public | \$0 | n/a | Leaves Jim's goal undone; still worth phases 1 to 3 for GitLab's minutes |

## Cost at scale

From the plan (31 projects now; about 30, 150 and 3,000 changes a day):

| Scale | Projects | Money a month | Tightest free limit | Claude Code effort |
| --- | --- | --- | --- | --- |
| Now | 31 | $0 while Containers is off; about $40 to $60 when on | Workers Free requests, about 5,000 of 100,000 a day | About 25 to 35 PRs once |
| 5x | 155 | $0 while off; about $200 when on | Containers spend, the point to weigh the self-hosted seat | About 4 PRs a month |
| 100x | 3,100 | About $4,000 on Containers, so the self-hosted seat ($300 to $600) and then our own FluxNodes | Runner hours and Workers Free requests (Workers Paid $5) | About 10 PRs a month |

## Downsides

- A runner we run is a new thing to keep up, and a new place for secrets.
  It holds no deploy tokens until phase 5, and self-hosted runners are only
  safe once the repository is private.
- Going private removes GitHub's free CodeQL, push protection and private
  vulnerability reporting; phase 7 waits for our replacements.
- Without rulesets, GitHub can't refuse a stray write to `main`; the
  gate finds and restores it within minutes, and nothing lands or deploys
  from it meanwhile. GitLab refuses it outright.
- Stars, watchers and public forks are lost or detached by the flip, and
  that part can't be undone.
