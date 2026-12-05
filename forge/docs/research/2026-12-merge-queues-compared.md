# What other merge queues do, and what the merge gate should take (2026-12-05)

Jim asked for a review of other merge queues before the next round of work
on our own merge gate ([`forge/merger`](../../merger/README.md),
[forge decision 0007](../decisions/0007-gate-pushes-to-both-forges.md)).
We keep building our own: no third-party queue lands one identical commit
on two forges, and all but one are tied to GitHub
([Build the commit once, push it twice](2026-11-two-forge-landing.md)).
This note is about ideas to copy, not products to adopt. The plan that
uses it is the [merge gate roadmap](../plans/2026-12-merge-gate-roadmap.md).

How it was checked: web searches on 2026-12-05. This session's network
could not open the vendors' own documentation sites (docs.github.com,
docs.gitlab.com, docs.mergify.com, zuul-ci.org, docs.aviator.co), so the
claims below come from search results over those pages and are marked
where a result was thin. Prices come from third-party pages and need a
check on each vendor's own pricing page before anyone relies on them.

## The queues

| Queue | Forges | How it tests | How it orders | Price for us |
| --- | --- | --- | --- | --- |
| [GitHub merge queue](https://docs.github.com/en/repositories/configuring-branches-and-merges-in-your-repository/configuring-pull-request-merges/managing-a-merge-queue) | GitHub | Builds a temporary `gh-readonly-queue/` branch for each queued PR, holding main plus every PR ahead of it, and runs the `merge_group` checks on it | First in, first out. "Jump to the front" is for admins by default on Enterprise (a 2023 GitHub changelog entry, seen only in search results) | $0 only on public repositories an organization owns; private needs Enterprise ([GitHub blog](https://github.blog/engineering/how-github-uses-merge-queue-to-ship-hundreds-of-changes-every-day/)) |
| [GitLab merge trains](https://docs.gitlab.com/ci/pipelines/merge_trains/) | GitLab | A merged-results pipeline for each MR on top of the ones ahead, up to 20 in parallel by default | First in, first out. "Merge immediately" skips the train and restarts every pipeline behind it | Premium, about $29 a user a month; not on Free |
| [rust-lang/bors](https://github.com/rust-lang/bors) (after homu and bors-ng) | GitHub | Merges the PR with main on an `auto` branch, runs CI there, then fast-forwards main to that tested commit | `r+ p=<n>`, highest number first. `rollup` batches low-impact PRs. `treeclosed=<n>` pauses everything below a priority ([commands](https://bors.rust-lang.org/help)) | $0, self-run. A GitHub App only |
| [Mergify](https://docs.mergify.com/merge-queue/) | GitHub | Speculative checks on draft PRs, in batches whose size grows with the queue; a failed batch is narrowed until the culprit is found | Priority rules. A higher-priority PR goes in just behind the ones whose checks are already running, so no CI time is thrown away | Free up to 5 users, then about $21 a seat a month |
| [Zuul](https://zuul-ci.org/docs/zuul/latest/gating.html) | Gerrit, GitHub, GitLab, Pagure in one install | Tests every change in a window on top of the ones ahead, in parallel. A failure drops that change and restarts those behind it | Order of approval inside each shared queue. The window starts at 20, grows on success and shrinks on failure, like TCP | $0 software, but it needs servers we don't have |
| [Aviator MergeQueue](https://docs.aviator.co/mergequeue) | GitHub | Parallel mode with draft PRs. "Affected targets" lets changes that touch different build targets skip each other's queue | Priority labels. Optimistic validation: a failed PR counts as passed if a later PR that contains it passes | About $20 a developer a month |
| [Trunk](https://docs.trunk.io/merge-queue), [Graphite](https://graphite.com/blog/merge-queue-batching) | GitHub | Batching, parallel queues by what a change touches, and the same flaky-test rule as Aviator | Priority; Graphite lands a whole stack as one unit | Trunk free up to 5 committers; Graphite about $40 a user a month |
| [Prow Tide](https://docs.prow.k8s.io/docs/components/core/tide/) (Kubernetes) | GitHub | Polls a pool of PRs that meet its rules, retests them against the latest main and merges, in batches when it can | The pool, not a line | $0 software, needs a cluster |
| [Uber SubmitQueue](https://www.uber.com/blog/slashing-ci-costs-at-uber/) | Internal | Speculates on which changes will pass, and a conflict analyzer lets independent changes build at the same time | Likelihood of passing | Not available |
| Forgejo | Forgejo | None. It has "merge when checks succeed" only; a queue is an open request ([issue 5102](https://codeberg.org/forgejo/forgejo/issues/5102)) | None | $0 |
| Ours today | GitHub and GitLab, the same commit on both | None at landing. It trusts the checks that ran on the PR's own branch and merges trees and lines itself | The order changes became ready | $0 on Workers Free |

Thin spots: what happens to in-flight groups when a PR jumps GitHub's
queue was not confirmed; whether Zuul's GitLab driver supports
cross-system dependencies exactly like its Gerrit and GitHub ones was
not confirmed; the Forgejo finding comes from issue threads, not its
release notes.

## Ten ideas, and where we stand on each

1. **Test what will land, not what was pushed.** Every queue above
   (except ours and Forgejo's auto-merge) runs CI on main plus the change
   before main moves. Graydon Hoare called it the "not rocket science
   rule": keep a branch that always passes all the tests, by testing the
   merged result first ([writeup](https://graydon2.dreamwidth.org/1597.html)).
   Our gate lands a change whose checks ran on an older main. That is
   our largest gap. It is already the `Land safety` epic in the
   [forge roadmap](../roadmap.md); this review moves it up.
2. **Only pay for that test when it could matter.** Aviator's affected
   targets, Trunk's parallel queues and Uber's conflict analyzer all say
   the same thing: two changes that touch unrelated parts don't need to
   be tested together. Our repository is many independent projects, so
   "which project folders did main change since this branch's base" is a
   cheap, honest version of it. A change with no overlap can land on its
   own checks; one with overlap gets a fresh run.
3. **Speculation and batching are for when CI is the bottleneck.** GitHub's
   build concurrency, GitLab's 20 parallel pipelines, Zuul's window and
   Mergify's batches all exist because a queue that tests one change at
   a time lands only as many a day as fit end to end. Our landings take
   seconds because nothing is tested at landing. The day fresh runs
   start, a 10-minute run caps one line at about 144 landings a day. We
   won't need batching until measured waits say so, and idea 2 delays
   that day.
4. **Priority goes in behind work in flight.** Mergify puts an urgent PR
   after the ones already being checked. GitHub's jump and GitLab's
   "merge immediately" rebuild everything behind them, which is why both
   restrict it. For Jim's "move a PR to the front of the line": the front
   means the front of the changes still waiting, never an interruption
   of a landing that has started.
5. **A deliberate pause, with a level.** bors has `treeclosed=<priority>`:
   nothing below that priority merges until someone reopens the tree.
   Our gate has only an accidental stop that needed a deploy to clear
   ([incident](../../../operate/docs/incidents/2026-12-05-auto-merge-bypassed-gate.md)).
   A pause a person sets and clears, which a break-glass fix can still
   pass, is the same control used on purpose.
6. **The queue owns approvals, by commit.** bors records the commit a
   reviewer approved. Gerrit, which Zuul gates, keeps votes per patch
   set and can copy them forward when a new patch set is only a rebase
   with no code change. GitHub does it differently: since June 2023 its
   stale-review setting also drops an approval whenever the PR's merge
   base changes ([changelog](https://github.blog/changelog/2023-06-06-security-enhancements-to-required-approvals-on-pull-requests/)),
   to stop a reviewed PR being re-pointed at different content. A gate
   that reads approvals itself can apply one rule on every forge.
   The measurements are in the roadmap.
7. **Events first, polling as the backstop.** GitHub, GitLab, Mergify and
   Zuul all act on webhooks. Tide polls, and still runs Kubernetes, so
   polling is a fine fallback. Ours polls one forge a minute, which is
   most of the wait Jim sees
   ([gate latency](2026-12-gate-latency.md)).
8. **Flaky tests need a rule before fresh runs start.** Aviator and Trunk
   both let a later passing run excuse an earlier failure. Without a
   rule, one flaky test in a fresh run would send a change back to its
   author for nothing.
9. **Show the line.** GitHub shows a PR's place in the queue, bors and
   Zuul have a public queue page. Ours answers JSON at `/v1/coordinator`
   and closes PRs instead of marking them merged
   ([#1142](https://github.com/jimhillr/monorepo/pull/1142) fixes the
   second).
10. **Nobody else spans forges with one history.** Zuul is the only one
    that reads several code review systems at once, and it gates a
    project that lives in one of them. Landing the same bytes on two
    forges, and later three, is ours alone, so the multi-forge part of
    the roadmap has no one to copy. The nearest lesson is Zuul's driver
    split: each system is a source (read changes), a trigger (events)
    and a reporter (write results), behind one interface.

## What we should not copy

- **A forge's own queue or merge button.** It makes a commit only that
  forge has. That is what stopped the gate on 2026-12-05.
- **Rebasing or merging main into PR branches.** GitLab trains and the
  old merger did it. It costs CI minutes and, on GitHub, the approval.
- **Draft PRs or temporary branches per attempt** (Mergify, Aviator,
  GitHub). They multiply forge writes, and our write budget is 150 an
  hour for each account.
- **Always-on servers** (Zuul, Tide, bors). The gate fits Workers Free.
