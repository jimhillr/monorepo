# Merge gate roadmap

- Status: proposed (2026-12-05), for Jim's review
- Research: [what other merge queues do](../research/2026-12-merge-queues-compared.md),
  [where merge gate time goes](../research/2026-12-gate-latency.md),
  [build the commit once, push it twice](../research/2026-11-two-forge-landing.md)
- Builds on: [forge decision 0007](../decisions/0007-gate-pushes-to-both-forges.md),
  [two forges, no primary](2026-11-two-forges-no-primary.md), the
  [2026-12-05 incident](../../../operate/docs/incidents/2026-12-05-auto-merge-bypassed-gate.md)

Jim wants to keep iterating on our own merge gate
([`forge/merger`](../../merger/README.md)) rather than adopt a third-party
queue, and asked for a roadmap after a look at how other queues work,
including the "move a PR to the front of the line" control, the approvals
GitHub keeps dismissing, and more forges (GitHub, GitLab, later
self-hosted Forgejo).

## Goal

Jim approves a change once and it is on main, on every forge, within
about two minutes, in an order he can change, with main never broken by a
landing and never written by anything else. Losing any one forge, or
Cloudflare, costs time and never forks main. It stays $0.

How we will know, each measured by the gate itself:

| Measure | Today | Target |
| --- | --- | --- |
| Approval to landed, median | about 12 min before [#1133](https://github.com/jimhillr/monorepo/pull/1133), 2 to 5 expected after | under 2 min |
| Approvals a landed change needed | about 1.5 (31 approving reviews on 20 landed PRs, below) | 1.0 unless its content changed |
| Time a stop goes unnoticed | 44 min (2026-12-05) | under 5 min |
| Time to clear a stop | about 60 min, with a deploy | under 5 min, no deploy |
| Main red after a landing | not measured | measured, then zero from overlap |
| Forges the same commit lands on | 2 | 3 |

## Where the merge gate stands (2026-12-05)

- One coordinator (a Durable Object) is the only writer of main. It builds
  one squash commit and pushes the same bytes to GitHub and GitLab.
- It lands ready changes in the order they became ready, one at a time,
  each in seconds. There is no priority.
- It learns about approvals and checks by polling, one forge a minute.
- It never rebases a branch. The checks it trusts ran on the branch's own
  base. If main moved, it merges trees and lines itself and refuses a
  real conflict. Nothing tests the landing commit.
- It stops every merge when a forge's main holds a commit it did not
  land. On 2026-12-05 that stop lasted an hour: nothing paged, and
  clearing it took a deploy from a PR.
- New changes are reviewed and checked on GitHub only. GitLab CI is off
  for now, and Forgejo doesn't exist yet.

## What the review of other queues changes

The [comparison](../research/2026-12-merge-queues-compared.md) has ten
ideas. Four of them reorder our work:

1. Every real queue tests main plus the change before main moves. We
   don't. `Land safety` moves from "long term" to phase 4, and the cheap
   half of it (measure overlap and red mains) starts in phase 1.
2. Batching and speculation solve a problem we don't have yet, because
   our landings aren't waiting on CI. They are phase 6, behind a trigger.
3. Priority belongs behind work in flight, and a deliberate pause is
   the same control as our accidental stop. Both are small.
4. No one else lands one history on several forges. That part of the
   roadmap is our own design, with Zuul's source, trigger and reporter
   split as the shape for a forge adapter.

## Two findings measured for this plan

### Approval dismissals are mostly our own pushes

The incident record says GitHub drops Jim's approvals when main moves
under a PR, and that every landing can do it to every approved PR. The
timelines of 20 recently landed PRs (#1047 to #1137) and of #1133, which
the incident names (GitHub API, 2026-12-05), say something narrower:

| What happened | PRs | Dismissals |
| --- | --- | --- |
| No dismissal, while the gate landed other PRs around them | 15 | 0 |
| Dismissed with no message, seconds after an agent pushed to the approved branch (a merge of main, or a fix; the push was checked for three of the four) | 4 (#1047, #1073, #1128, #1129) | 5 |
| "The merge-base changed after approval." | 2 (#1131, #1133) | 4 |

Both merge-base cases were branches built on `2cb74530`, the commit that
bypassed the gate, in the minutes when the old push mirror rewound GitHub
main and the gate put it back. A normal landing only adds a commit to
main, which doesn't move an open PR's merge base, and 15 of the 21 PRs
kept their approval through many landings. So:

- **Most repeat approvals come from agents pushing to an approved
  branch**, usually a merge of main that the gate doesn't need: it merges
  main itself. The rule "don't merge main into an approved change unless
  it really conflicts" exists and isn't followed.
- **Merge-base dismissals are real but tied to main being rewritten.**
  Once only the merge gate can write main, they should stop. That needs
  confirming with a week of data, not assuming.
- [forge-approve-once-per-change](../issues/forge-approve-once-per-change.md)
  still stands, with a wider fix (phase 2).

The sample is 21 PRs over five days, one of them an incident day. Phase 1
makes the gate count this itself.

### The line is short; noticing is slow

From [gate latency](../research/2026-12-gate-latency.md): the landing
takes seconds, and the wait is the gate noticing a change is ready. So a
front-of-the-line control only matters when many changes are ready at
once (a backlog, such as the 54 PRs reopened on 2026-12-05) or once
fresh runs make each landing take minutes (phase 4). It is still worth
building now, because it is small and both of those are coming.

## Design

### Front of the line

Jim's queued ask: "move PR to front of gate line", controlled by Jim.

- **What it does.** A change marked front is read on every poll and
  sorted ahead of every waiting change when it is ready. Among front
  changes, the earliest mark wins.
- **What it never does.** It never skips approval, checks or the gate's
  rules, and never interrupts a landing that has started (Mergify's
  rule). It reorders the changes still waiting.
- **Who.** Only a human who holds a reviewer role in
  `standards/reviewers.toml`, which is Jim today. Agents can add labels,
  so the gate checks who made the mark and ignores, with one comment,
  a mark from anyone else.
- **Record.** The landing commit gets a `Gate-priority: front, <who>,
  <when>` trailer, set when the change becomes ready so both forges
  still get the same bytes.
- **The control.** Two options, both $0 (question 1):
  - A `merge-next` label on the PR or MR, the name the old GitLab merger
    used. The gate reads who added it from the forge's label events, one
    extra read for a labelled change. No new credential. It works from
    the GitHub app on a phone.
  - A button on pane that calls `POST /v1/front` behind Cloudflare
    Access. It doesn't depend on a forge being up, and it shares the
    Access application the clear-stop control needs. Access is a
    credential change, so Jim approves it.
  - Recommended: the label in phase 2, the pane button when pane gets
    its queue page.
- **Later.** When fresh runs exist (phase 4), a front change gets the
  next run. When batching exists (phase 6), it leads the next batch.

### Approve once per change

One rule on every forge, enforced by the merge gate, not by forge
settings:

1. An approval counts when it was given on the change's head commit,
   even if the forge later marked it dismissed. An approval on an older
   head never counts as is.
2. An approval carries over to a new head only when the change's own
   diff is identical: the same `git patch-id` against each head's merge
   base. That covers a merge of main and a clean rebase, which is what
   Gerrit calls a trivial rebase. Anything else needs a new approval.
   This is in the [gate merges on approval](2026-11-gate-merges-on-approval.md)
   plan and was never built for GitHub (question 2).
3. Agents stop pushing merges of main to approved branches. The gate
   comments once when it sees one that changed nothing, naming the rule.
4. GitHub's `dismiss_stale_reviews_on_push` goes off only after the
   ruleset that lets nothing but the merge gate write main is on.
   Before that, GitHub's own merge button would count a stale approval
   (question 3).
5. The `Approved-by:` trailer names the commit the approval was given
   on and, when it carried over, says so.

Carrying an approval over is a risk decision: it trusts that an
identical patch on a newer base is the change the reviewer read. The
gate's own merge already makes that assumption at landing time, and
phase 4 is what tests it.

### Stops, pauses and break-glass

- **A stop pages.** Within 5 minutes, once, with the reason, the commit,
  the changes held and the way to clear it
  ([forge-gate-stop-pages-jim](../issues/forge-gate-stop-pages-jim.md)).
  A watchdog outside the Worker polls `/v1/parity`, so a dead merge gate
  pages too.
- **A stop clears without a deploy.** An Access-protected call that
  names the exact commit to adopt or roll back to, checked as a
  fast-forward of the ledger and written to an audit record
  ([forge-gate-clear-stop](../issues/forge-gate-clear-stop.md)).
- **A pause is a stop on purpose.** bors has `treeclosed=<priority>`. Ours:
  Jim pauses landings from the same control, with a reason, and front
  changes can still land when he says so. A drill, an incident or a
  risky migration then doesn't need a deploy either.
- **Retries build the same commit.** Today a landing that pushed but
  never reported is retried with a new lease number in its trailer, so
  the commit differs and the gate stops itself. Decision 0007's build
  notes already say to store the commit bytes before the first push and
  re-send them. Do that.
- **Break-glass is written down** by the reliability plan in
  [#1151](https://github.com/jimhillr/monorepo/pull/1151); this roadmap
  only makes it rarer.

### Seeing the line

- One commit status on the head, `jimhillr/gate`, that says where the
  change is: waiting for approval, waiting for checks, ready and third
  in line, landing, held (and why), landed as `<sha>`.
- A queue page on pane fed by `/v1/coordinator`: the line, what is
  paused or stopped, each forge's main and health, and the last 20
  landings with their wait.
- Landed PRs show Merged, not Closed
  ([#1142](https://github.com/jimhillr/monorepo/pull/1142), off until
  its trial), so pane's Acknowledge page finds them.
- The gate records the numbers in the Goal table for every landing and
  serves them, so the next latency note is a query, not a study.

### Events first

GitHub and GitLab webhooks for reviews, check results, labels, pushes to
PR branches and pushes to main wake the coordinator, which reads that one
change at once. [`forge/reviewer`](../../reviewer/README.md) already
takes GitHub App webhooks with a verified signature, so the pattern is in
the repo. The minute poll stays as the backstop, and a missed event is
logged when the poll finds it first. A push to main that isn't the
gate's becomes a stop within seconds, not on the next read.

### Safe landings without rebases

> Changed by [decision 0023](../decisions/0023-fix-main-fast-not-more-checks.md)
> (Jim, 2026-12-30): the gate doesn't hold a change or run its checks again
> because main moved. Step 1 stands; steps 2 and 3 become one check
> after an overlapping landing, and step 4 repairs main instead of stopping it.

The order matters, because each step makes the next one cheaper:

1. **Measure.** For every ready change record commits and hours behind
   main, and whether main changed the same project folders since its
   base. After every landing, run the changed projects' CI on the new
   main (it already runs as Push Main) and tie a red result to the
   landing. Nothing is held yet
   ([divergence](../issues/land-safety-divergence-limits.md),
   [post-land checks](../issues/land-safety-post-land-checks.md)).
2. **Hold on overlap.** A change whose project folders main also changed
   since its base, or whose build files (`Cargo.lock`, `mise.toml`)
   overlap, waits for a fresh run
   ([file overlap](../issues/land-safety-file-overlap.md)). This is our
   "affected targets": independent projects are why most changes will
   pass straight through.
3. **Fresh run on the landing commit.** The gate builds the landing
   commit, pushes it to a `gate/<sha>` branch, CI runs the changed
   projects on it, and that same commit lands when green
   ([fresh CI](../issues/land-safety-fresh-ci.md)). One failed fresh run
   is retried once before the change goes back to its author, so a
   flaky test doesn't cost Jim an approval.
4. **Red main stops the line.** A red main after a landing pauses
   landings and opens a FIX issue naming the landing.

With the base changing between a held change's run and its landing, a
second change can't land in between without making the tested commit
stale. So held changes take turns, and unheld ones land around them only
when they don't overlap the held one. That is the whole of speculation
we need before phase 6.

### Forges as adapters, and the third forge

The coordinator's rules are already forge-neutral (`coord.rs`,
`land.rs`). The glue is not: `github_glue.rs`, `hub.rs` and the GitLab
calls are written per forge. Before Forgejo, pull them behind one port
with three parts, the way Zuul splits its drivers:

| Part | What it does | GitHub | GitLab | Forgejo |
| --- | --- | --- | --- | --- |
| Source | List open changes, approvals with their commit, check results, main | REST as the gate App | REST as `jimhillr-gate` | Gitea-style REST as the `jimhillr-gate` bot |
| Trigger | Webhook events, verified | App webhook | Project webhook | Repository webhook |
| Reporter | Status, comment, mark merged or close | REST | REST | REST |
| Git | Fetch objects, push main with compare-and-swap | Smart HTTP, the same client for all three | | |
| Protection | Only the gate writes main | Ruleset, App bypass | Protected branch | Branch protection with a push allowlist |

Rules that hold for any number of forges:

- A change is reviewed, checked and approved on one forge (no mixing).
  The gate lands it on all of them.
- Landed means on at least one forge and recorded in the ledger. The
  others are caught up with the same commit when they answer.
- A forge that is down is skipped, not waited for. A forge whose main
  holds a commit the ledger doesn't know stops everything.
- The [conformance suite](../../conformance/) runs against a forge before
  it joins, and weekly after.

Forgejo specifics to prove in a sandbox before it joins: its
smart-HTTP push accepts our hand-built pack with the same SHA; its
branch protection can refuse everyone but the bot; its review API gives
the commit an approval was made on; its stale-approval setting can be
turned off. It has no merge queue of its own to conflict with ours. It
is the self-hosted seat in the
[vendor register](../../../reliability/docs/vendors.md): designed and off
until its trigger fires (forge decision 0002 puts it on Flux).

### Cloudflare is the shared point of failure

The landing research said to make the coordinator disposable. Three
steps, cheapest first:

1. **Rebuild the ledger from the forges.** Every landing carries
   `Gate-run:` and the other trailers, so a new Durable Object can read
   both mains, find the last commit they share that the gate made, and
   start from there. Today a lost Durable Object means a hand-written
   recovery.
2. **Drill it.** [Reliability drill 0001](../../../reliability/docs/drills/0001-gitlab-outage.md)
   loses GitLab. Add one that loses the coordinator's state.
3. **A standby lander off Cloudflare.** `chores land` in a gate job on
   either forge's CI, as decision 0007 kept in reserve. It takes over
   only when a heartbeat ref on the forges is stale. Build it only if
   Cloudflare outages prove costly.

## Phases

```mermaid
flowchart LR
  P1[1. Only the gate writes main, stops are loud and short] --> P2[2. Approve once, see the line, move to the front]
  P2 --> P3[3. Events, not polling]
  P1 --> P4[4. Test what lands]
  P3 --> P4
  P2 --> P5[5. Two forges for real, then three]
  P4 --> P6[6. Batches and lanes, on a trigger]
  P5 --> P6
```

Each phase ends at a check the gate or a sandbox can make. Issue files
are linked; the ones marked new are added with this plan.

### Phase 1: only the merge gate writes main, and a stop is loud and short

The incident's follow-ups, which everything else stands on.

1. [Rulesets and protected branches](../issues/forge-only-gate-writes-main.md)
   so the forges refuse any other writer, and
   [the mirror stays off](../issues/forge-push-mirror-stays-off.md).
2. [A stop pages Jim](../issues/forge-gate-stop-pages-jim.md) and
   [clears without a deploy](../issues/forge-gate-clear-stop.md);
   [remove `ADOPT_MAIN`](../issues/forge-remove-adopt-main.md).
3. [Retries re-send stored bytes](../issues/forge-gate-idempotent-retry.md) (new).
4. [The gate measures itself](../issues/forge-gate-measures-itself.md)
   (new): waits, approvals per landing, dismissals and their cause,
   overlap and divergence, red mains.
5. [Evals for the merger](../issues/merger-evals.md), so a deploy that
   breaks a rule is caught.

Done when a test PR with auto-merge on can't merge on either forge, a
stop in a sandbox pages in under 5 minutes and is cleared in under 5
with no deploy, and `/v1/coordinator` serves a week of the Goal table's
numbers.

### Phase 2: approve once, see the line, move to the front

1. [Approve once per change](../issues/forge-approve-once-per-change.md),
   widened by the design above (approval by commit, carry-over by
   patch id, then GitHub's dismissal off).
2. [Front of the line](../issues/forge-gate-front-of-line.md) (new),
   with [a pause](../issues/forge-gate-pause.md) (new) on the same
   control.
3. Merged, not Closed: run
   [#1142](https://github.com/jimhillr/monorepo/pull/1142)'s trial and
   turn it on.
4. [The line is visible](../issues/forge-gate-queue-visible.md) (new):
   the `jimhillr/gate` status and pane's queue page.

Done when the approvals a landed change needed is 1.0 over a week for
changes whose content didn't change, and a `merge-next` change from Jim
lands ahead of five waiting ones while one from an agent is refused.

### Phase 3: events, not polling

1. [Webhooks wake the coordinator](../issues/forge-gate-webhooks.md)
   (new), GitHub first, then GitLab.
2. The poll drops to a backstop and logs every event it found first.

Done when approval to landed is under 2 minutes at the median and under
5 at the 95th percentile over a week, with the poll finding less than
one change in twenty first.

### Phase 4: test what lands

> Changed by [decision 0023](../decisions/0023-fix-main-fast-not-more-checks.md)
> (Jim, 2026-12-30): the gate doesn't hold a change or run its checks again
> because main moved. What is left is in the `Land safety` to-dos.

The four `Land safety` steps in the order under "Safe landings without
rebases": measure (phase 1 has it), hold on overlap, fresh run on the
landing commit with one retry, red main stops the line.

Done when no landing in a month turns main red for a project the change
overlapped, and fewer than one change in five needs a fresh run. If more
do, the overlap rule is too coarse and gets narrowed before phase 6.

### Phase 5: two forges for real, then three

1. Resume landing changes that were reviewed on GitLab (Jim, 2026-12-01:
   GitLab CI off is temporary), and move forge-ci's GitLab CI
   configuration into this repository on Jim-only paths.
2. Run [drill 0001](../../../reliability/docs/drills/0001-gitlab-outage.md): lose GitLab, land and
   deploy through GitHub alone, then the reverse.
3. [Forges as adapters](../issues/forge-gate-forge-port.md) (new): the
   port above, with GitHub and GitLab moved behind it and no behaviour
   change.
4. [Rebuild the ledger from the forges](../issues/forge-gate-ledger-rebuild.md)
   (new), and a drill that loses the coordinator's state.
5. Forgejo joins as the third forge
   ([phase 3: three hosts](../issues/forge-phase-3-three-hosts.md)),
   after conformance on a sandbox instance. Hosting it is forge
   decision 0002's question and Jim's sign-off, not this plan's.

Done when the same commit lands on three forges for two weeks, and each
single-forge outage drill passes.

### Phase 6: batches and lanes, on a trigger

Not built until the gate's own numbers say so: ready changes wait more
than 10 minutes at the median for a week, or more than half of changes
need a fresh run.

1. **Lanes by project.** Held changes that overlap nothing in common
   get their fresh runs at the same time and land in either order. The
   commit is still built at landing time, so SHAs stay identical.
2. **Batches.** Several held changes in one fresh run, as bors rollups
   and Mergify batches do. Each still lands as its own commit. A red
   batch is split in half and rerun until the culprit is alone.
3. **A window that grows and shrinks** with success, as Zuul's does,
   only if lanes and batches aren't enough.

[Tracked](../issues/forge-gate-batches-and-lanes.md) (new) so the
trigger is checked, not remembered.

## Downsides

- **Carrying approvals over** trusts patch identity. A change that is
  the same patch on a newer main can still behave differently. Phase 4
  is the answer, and it comes after phase 2. Until then this is the
  same trust the gate's own merge already places.
- **Turning GitHub's dismissal off** removes a forge-side safeguard. It
  is safe only while nothing but the merge gate can write main, so the
  order in phase 1 and 2 is a rule, not a preference.
- **Webhooks add an inbound path.** A forged event could only make the
  gate read a change sooner, never land one, because every decision is
  re-read from the forge. The signature check and that rule both need
  tests.
- **Fresh runs spend CI.** They are free on a public GitHub repository.
  If the repository goes private (forge decision 0008's goal), they
  draw on 2,000 Actions minutes a month, and GitLab has 400. The
  overlap rule is what keeps the count low.
- **A front-of-the-line label can be spoofed** only if the actor check
  is wrong. It is one function with tests, and a wrong mark only
  reorders approved, green changes.
- **More controls for Jim** (front, pause, clear) are more ways to be
  asked for something. Each is one tap, and none is needed on a normal
  day.
- **The sample behind the approvals finding is small.** If a week of the
  gate's own numbers shows merge-base dismissals without a main rewrite,
  phase 2 step 1 moves ahead of everything else in it.

## Cost at scale

Projects now: 30 (`ls */docs/cost.toml | wc -l`, 2026-12-05). The merge
gate is one Worker for the whole repository, so its cost follows changes
a day, not projects. Changes a day are estimates: about 30 now (20
landed from 2026-12-03 to 12-05, more on busy days), 150 at 5x (the
forge roadmap's own phase 3 figure) and 3,000 at 100x. Webhook requests
are estimated at 15 a change.

| Scale | Projects | Money a month | Tightest free limit | Claude Code effort |
| --- | --- | --- | --- | --- |
| Now | 30 | $0: Workers Free, and Actions minutes are free on a public repository | Workers subrequests, at most about 22 of 50 a landing (44%). Requests about 3,000 of 100,000 a day (3%) with polls, alarms and webhooks | Phases 1 to 3 about 14 PRs once, phase 4 about 6, phase 5 about 10. Then about 2 PRs a month |
| 5x | 150 | $0, same reasons | The forge write budget, 150 writes an hour for each account: statuses, comments and closes come to about 4 a change, so about 600 a day, with bursts near the hourly limit. Requests about 5,500 a day (6%) | Same builds. About 3 PRs a month |
| 100x | 3,000 | $0 until a limit gives, then $5 (Workers Paid), which the plan does not take without Jim | Workers requests: about 50,000 a day (50%) for the merger alone on an account every project shares. Fresh runs: one line at 10 minutes a run is 144 a day, so phase 6 is required. GitLab CI, 400 minutes a month, can't carry fresh runs at all | Phase 6 about 8 PRs. About 6 PRs a month, over a $25 budget if each costs more than about $4 |

What gives first as it grows, and what we would do then: the write
budget at 5x (batch statuses: one status per change, no comments on a
normal landing), then serial fresh runs (phase 6), then Workers requests
at 100x (drop events we don't need, or ask Jim about Workers Paid at $5
a month). A private GitHub repository changes the picture earlier:
fresh runs would then be limited by Actions minutes, and the overlap
rule's hit rate decides whether that fits.

## Questions for Jim

1. **The front-of-the-line control.** A `merge-next` label that only
   counts when you add it ($0, no new credential, phase 2), or wait for
   a pane button behind Cloudflare Access ($0, one credential change,
   later)? Recommended: the label now, the button with pane's queue
   page.
2. **Carry your approval across a merge of main** when the change's own
   diff is identical ($0)? Recommended: yes. Without it, every agent
   push to an approved branch costs you another approval, which is most
   of the repeats measured.
3. **Turn GitHub's stale-approval dismissal off**, but only after the
   ruleset that lets nothing but the merge gate write main is on ($0)?
   Recommended: yes, in that order.
4. **Hold a change for a fresh run only when main changed the same
   project folders** since its base ($0 on a public repository), rather
   than always or never? Recommended: yes, after a month of measuring
   how often that would be.
5. **The phase order.** Stops and writers first, then approvals and the
   front of the line, then events, then testing what lands, then the
   third forge. Anything you want sooner?
