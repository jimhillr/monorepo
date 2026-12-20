# forge decision 0017: main moves only on a run the gate started; an author's result is a hint

- Status: Accepted (Jim, 2026-12-20 07:00 UTC, chose "Before main moves
  (0017)" on a decision card over landing first with an automatic
  revert, and over 0016 as written)
- Date: 2026-12-20
- Deciders: Jim
- Asked by: Jim, 2026-12-20 00:40 UTC: "I really believe it is possible
  to ensure a rogue agent is still beholden to a guaranteed ci run. Maybe
  if the run attaches a checksum of the actual binary that ran and the
  API could compare checksum to real binaries to ensure that it's all
  good."
- Reworked after Jim, 2026-12-20 06:47 UTC: "agents are still running it
  then we are running it again on runners that cost money. The point is
  to never duplicate work in paying for", and 06:48 UTC: "Can't lefthook
  prevent a commit from going through? ... in theory every commit is
  guaranteed to have gone through lefthook right?"
- Research: [Can a rogue agent be held to a real CI run?](../research/2026-12-guaranteed-ci-runs.md)
- Amends: [forge decision 0016](0016-signed-ci-results.md) points 3 and 4
  (tier B and revocation) and phase 3 of the
  [run CI once plan](../plans/2026-12-run-ci-once.md). The rest of 0016
  stands.
- Related: the [merge gate roadmap](../plans/2026-12-merge-gate-roadmap.md)
  phases 4 and 6, forge [0004](0004-ci-changes-through-domain-review.md),
  [0006](0006-prebuilt-ci-tools.md), [0007](0007-gate-pushes-to-both-forges.md);
  standards [0040](../../../standards/docs/decisions/0040-ci-speed-and-full-suite.md).

## Context

Decision 0016 lets an author's own run (`chores ci run` in the agent's
sandbox) count as the CI result for an ordinary change. It names the gap
itself: a session with a real token can post a pass it didn't earn, or
run a patched CLI that reports the pinned digest. Its defenses are
protected paths, a 10% random re-check and the full suite on main before
a deploy. So a faked pass reaches main about 9 times in 10, and never
reaches users.

The research looked for something stronger. Its finding: nothing a
program reports about itself from a machine the agent controls can be
believed, so no checksum, signature or challenge closes the gap. What
closes it is taking the verdict away from the session. The session
supplies a commit; the gate starts the run and reads the result.

That sounds like paying twice: the agent runs CI, then a paid runner
runs it again. It isn't, once the runs are counted (next section). We
already pay for one trusted run of every landing, on main, after it
lands, and no design that protects users can drop it. This decision
moves that one run in front of the landing and deletes every other paid
run.

## What we pay for, counted

The agent's sandbox costs no money per minute. Forge runners and
Cloudflare Containers do. So "run CI once" means one *paid* run.
Per change, with the trusted run before a deploy kept (standards
decision 0040, and user trust comes first):

| Design | In the agent's sandbox (no money) | Paid runs |
| --- | --- | --- |
| Today | Lefthook runs the affected checks | 1 PR run for each ready change, plus the main run |
| 0016 as written | The same, and it counts | About 0.37 PR runs for each change (protected paths and re-checks), plus the main run |
| 0016 with re-checks at 0% | The same, and it counts | The main run only. A bad change is found after main moved |
| This decision | The same, as a hint | The gate's run only, shared by a batch. It *is* the main run, done before main moves |
| No trusted run at all | The same, and it is the only run, deploys included | None. A faked pass reaches users. Not offered |

So the fewest paid runs any safe design can have is one per batch of
landings, and this decision has exactly that. The choice left is where
that one run sits: before main moves (this decision) or after (0016 with
re-checks at 0%, plus an automatic revert). The paid minutes are the
same.

### Why lefthook alone can't be the guarantee

Lefthook stops a commit on a machine that plays along. It is a script on
the agent's machine, so a session can skip it (`--no-verify`,
`LEFTHOOK=0`, deleting the hook, or building the commit without `git
commit`). The relay is different: every agent push goes through it and
no session controls it. So the relay can make the run impossible to
*skip*: it refuses a push whose head commit has no complete author
result. It still can't tell a true result from a typed one, which is
why one run the agent can't reach has to stay.

## Options considered

1. **0016 as written.** Author results count for ordinary changes, 10%
   re-checked. Landing takes seconds after approval. A fake pass usually
   reaches main and is caught there. Needs a protected-path list,
   re-check draws, top-up runs and revocation.
2. **Believe the reported checksum, or add signatures, challenges or
   richer evidence.** No real gain against a rogue session (research
   table).
3. **A trusted forge run for every ready change, before review.** Today's
   design. Strong, and it is the 13-ready-PRs-a-day cap on private
   GitHub.
4. **The gate starts one run on the commit that will land, shared by
   every change approved by then (chosen).** No session can write a
   verdict. Every commit on main has a trusted run of its own tree.
   One paid run for each batch, and no other. Landing waits for that run.
5. **0016 with re-checks at 0%, the main run as the only paid run, and
   an automatic revert.** The same paid minutes as option 4, and landing
   in seconds. A faked or wrong pass lands on main, breaks it for every
   agent that branches next, and is found and reverted afterward.
5. **0016 with re-checks at 0%, the main run as the only paid run, and
   an automatic revert.** The same paid minutes as option 4 and landing
   in seconds. A faked or wrong pass lands on main, breaks it for every
   agent that branches next, and is found and reverted afterward.

## Decision

1. **Sessions never write verdicts, and can't skip the run.** What
   `chores ci run` posts (0016 tier B) is stored and shown as an
   **author hint**: unverified, and never enough to move main. The
   session's token can post hints and nothing else on the results API.
   The relay refuses a push to a `claude/*` branch whose head commit has
   no complete hint (every required check passed, failed or skipped with
   a reason, clean worktree), so skipping lefthook no longer works. The
   hint costs no money and is what keeps the paid run green the first
   time.
2. **Main moves only on a run the gate started.** For each landing the
   gate builds the landing commit, pushes it to `gate/<sha>` (a branch
   namespace only the gate may write, on a forge ruleset), and a
   trusted runner runs the affected projects' checks on that commit.
   Green: the gate fast-forwards main to that same commit on both
   forges. Red: main doesn't move.
3. **The gate chooses what runs.** The run uses the CI image and
   `chores` binary pinned by digest on main (decision 0006), named by
   the gate when it starts the run. The stored result carries the
   digests the gate chose, never ones a runner reported. This is Jim's
   checksum check, done by the party that launches.
4. **Verdicts are pulled.** The gate reads the conclusion from the party
   that ran the checks: the forge's check conclusions for `gate/<sha>`,
   or the exit status of a Cloudflare Container it started. No job holds
   a token that can write a pass, a forge write token or a deploy token.
5. **Approved changes share a run.** One gate run at a time. Changes
   approved while it runs form the next batch: their squash commits are
   stacked in line order and the top one is tested. Each still lands as
   its own commit with its own trailers. A red batch is split, first by
   which projects failed, then in half, until the failing change is
   alone. It goes back to its author with the log, and one retry rules
   out a flaky test first.
6. **The gate's run is the main run, so nothing is paid for twice.** It
   runs what Push Main would run for that landing. Main then holds the
   same commit id, so Push Main goes straight to deploying it (the
   deploy-only path `chores main-deploy` already has) and no paid check
   repeats. Pull request CI on forge runners is switched off for
   agent changes.
7. **Hints keep batches green.** A change with no green hint for every
   required check is run alone, after hinted changes. An author whose
   green hint is followed by a red gate run is counted; at three in a
   week the gate stops taking that author's changes into batches and
   tells Jim. Each author has a daily budget of gate runs.
8. **Runner hardening is a rule, not a hope**: checks run as an
   unprivileged user apart from whatever reports the result, with no
   outbound network beyond an allowlist where the runner allows it;
   shared build caches are written only by runs on main.
9. **0016's phases 1 and 2 go ahead unchanged** (results API in shadow,
   `chores ci run` posting). Phase 3 becomes "gate-started runs" and
   drops the re-check draws, top-up runs and revocation. The
   protected-path list stays only as what it already is: paths whose
   changes Jim reviews.

## What this guarantees, and what it doesn't

Guaranteed, as far as we trust the forge or Cloudflare to run what the
gate starts:

- Every commit on main passed its affected projects' checks on a runner
  no session can reach, on its exact tree, before main moved.
- A session can't forge, replay or alter a verdict: it has no input to
  the run except the commit, and the commit id covers the whole history.

Not guaranteed by this or any design:

- That code which passes is safe. A rogue agent can write harmful code
  with green tests. Review and the side-effect guards cover that.
- That a commit's own code didn't tamper with the run from inside. That
  code is in the diff and reviewed; point 8 makes it harder; the main
  run is a second look. Forge CI has the same limit today.
- That GitHub, GitLab or Cloudflare run what we start. Hardware
  attestation would narrow that, and none of the three offers it to us
  for these runners (thin for Cloudflare: searches only).

## The cost Jim accepted

**Landing is no longer seconds after approval.** It is the length of one
gate run, about 5 to 10 minutes (Push Main's median was 7 minutes on
2026-12-08), plus the wait for a run in progress. The merge gate
roadmap's target is under 2 minutes from approval to landed. Approval to
*deployed* doesn't get slower, because the deploy already waited for a
run on main that this one replaces.

If that wait matters more than a main that is never broken, option 5 is
the alternative at the same paid minutes: land in seconds on the
author's result, let the main run be the one paid run, and revert what
it catches. A fake pass then reaches main every time and users never.
Option 1 (0016 as written) pays for re-checks on top and still lets 9
fakes in 10 reach main.

Jim, 2026-12-20 07:02 UTC: "I think that's good enough for now. This is
all around minimize cost and time for CI. So it's possible if we hyper
optimize our CI such that it has nearly no overhead and runs in 1-2
minutes, it might be a moot point." So making CI itself fast and cheap
comes first. A 1 to 2 minute run shrinks this wait to match, and the
to-dos here stay in the backlog behind that work.

A later tuning can win some time back: when the line is empty, start the
gate run as soon as a change has a full green hint, before Jim approves,
and land on approval if the run is done. It spends a run on changes that
are never approved, so it stays off until the minutes are measured.

## Cost at scale

Estimates. Phase 1 of 0016 (shadow) measures the real shares first.

| | Money a month | Tightest free limit | Claude Code effort |
| --- | --- | --- | --- |
| Now (~40 changes a day) | \$0 on forge runners: no per-PR run, and the gate run is the main run. On the Containers seat instead, about \$0.03 a run on a 4 vCPU instance for 5 minutes (Cloudflare's listed rates, search results 2026-12-20), so about \$15 for 15 batches a day before the included allowance: over the \$5 Cloudflare alert, so it stays off until Jim says. | Forge minutes: about what main runs use today, plus reruns for red batches (expected under 1 in 20). Zero per-PR minutes, against about 37% of today's under 0016. | About 6 thread days: gate-started run and pulled verdicts (already planned as `land-safety-fresh-ci`), one-batch-at-a-time, reuse on main, hints on the Approve page. Saves about 2 days of 0016 phase 3 (draws, top-ups, revocation). |
| 5x | \$0 on forge runners. Batches get bigger, not more frequent. | One run at a time becomes the limit: about 140 runs a day at 10 minutes each. Lanes by project (roadmap phase 6) lift it. | About 3 more days for lanes. |
| 100x | Runner cost grows with batches a day, not changes: a Containers bill in the low hundreds of dollars, or our own runner. | Batch size, and red batches costing several reruns. | The window that grows and shrinks (roadmap phase 6). |

## Risk changes

- Better than 0016 and than today: no change reaches main on an
  unverified result, and the tested tree is the landed tree (today
  checks run on the branch's old base).
- Better than 0016: no revocation, draw or protected-path logic in the
  gate to get wrong; the results API can't be used to forge a pass with
  a session token.
- New: the `gate/` branch ruleset and the batch logic guard main. Both
  are gate code on Jim-only paths. A bug in batch splitting can blame
  the wrong change, never land an untested one.
- Unchanged: end users are protected by the full suite on main before
  every deploy.

## Later, in this order

1. Pin `chores` and the CI image only when two builders (GitHub and
   GitLab) produce the same digest, so one compromised builder can't
   change what the gate launches.
2. Chain the results ledger by hash and write the chain head into each
   landing's trailers, so a result can't be rewritten later without
   main changing on both forges.
3. Treat any runner on the third host (Flux) as a source of hints until
   it can attest what it booted.
