# Where merge gate time goes (2026-12-05)

Jim, 2026-12-05 06:11 UTC, after approving #1128 and #1129: "Seems like the
merge queue is still pretty slow." This note measures the time from a human
approval to a closed pull request on the gate coordinator
([forge decision 0007](../decisions/0007-gate-pushes-to-both-forges.md),
[`forge/merger`](../../merger/README.md)) and lists what slows it.

## What was measured

The 20 pull requests the gate landed from 2026-12-03 to 2026-12-05
(#1072 to #1126), plus #1130. For each:

- **Ready**: the later of its last approval on the head and its `CI result`
  check finishing (GitHub API).
- **Landed**: when `Push Main CI/CD` started for the landed commit, which is
  within seconds of the gate's push to GitHub.
- **Closed**: when `jimhillr-gate[bot]` closed the pull request.

| Step | Median | Range |
| --- | --- | --- |
| Ready to landed | about 9 min | 0 to 56 min |
| Landed to closed | about 3 min | 2 to 7 min |
| Approval to closed (what Jim sees) | about 12 min | 1 to 58 min |

The landing itself takes seconds: the Durable Object's alarm lands a lease
as soon as one is ready. Almost all the time is spent before the
coordinator *notices* a change is ready, and after it lands, before the
pull request is closed.

## Bottlenecks

1. **The gate stopped (2026-12-05, 05:27 UTC on).** An agent turned on
   GitHub auto-merge for #1130, as AGENTS.md's "Auto-merge on ready" rule
   says. GitHub squashed it itself the moment Jim approved, so GitHub's main
   became `2cb74530`, a commit the coordinator's ledger never landed. The
   coordinator stops every merge on that, as designed, and nothing told
   anyone: #1128 was ready at 05:59 and sat behind the stop. This is the
   "slow queue" Jim saw on 2026-12-05. The recovery (adopting `2cb74530`)
   is [#1131](https://github.com/jimhillr/monorepo/pull/1131).
2. **Rotation reads.** GitHub is read only on odd minutes, 5 pull requests a
   read, in turns over every non-draft open pull request. An approval the
   coordinator hasn't seen yet waits for its pull request's turn: with 10
   open that is up to 4 minutes, with the 50 reopened on 2026-12-05 up to 20.
   The bridge minute (every 5th minute) also took one in five GitHub reads.
3. **Closing on the bridge minute.** A landed pull request was queued to
   close only when a later GitHub read saw it still open, then closed on the
   next minute ending in 2 or 7: 2 to 7 minutes after it had landed.
4. **Unexplained long waits.** #1121 waited 56 minutes after it was ready
   and #1122 18. Logs from 2026-12-03 are past the observability window, so
   the cause (a failed tree merge, a lease that ran out) wasn't found.

## Fixes

In the pull request that adds this note (`forge/merger`):

- Pull requests updated in the last 10 minutes are read first, like the
  ones the coordinator already wants. An approval moves `updated_at`, so a
  fresh approval is read on the next GitHub minute (at most about 2 minutes).
- Live, the bridge minute is gone. GitHub is read every odd minute without
  a gap. A landing queues its pull request to close at once, and the next
  even minute with anything to close spends its run on that instead of
  the GitLab read, so a landed pull request closes within about 2 minutes.
- **A stop is said out loud.** While merges are stopped, the coordinator
  comments once on each approved pull request or MR the stop holds up, with
  the reason and where to look. The approver is notified within minutes.

Expected: approval to closed about 2 to 5 minutes when nothing is stopped,
from about 12 minutes median.

## Proposed next

- **Stop GitHub merging by itself.** GitHub's Default ruleset lets a
  squash through as soon as a human approves, so any agent that turns on
  auto-merge, or anyone pressing Merge, bypasses the gate and stops it.
  Turning off the repository's "Allow auto-merge" setting and retiring the
  AGENTS.md "Auto-merge on ready" rule for gate-landed repos closes the
  first path; a required status that only the gate posts would close the
  second. Both are Jim's call (AGENTS.md rule, ruleset).
- **Webhooks instead of polling.** A GitHub `pull_request_review` and
  `check_suite` webhook to the Worker would make a change ready within
  seconds of the event; the rotation then becomes the backstop.
- **Move a PR to the front of the line** (queued idea): with reads first for
  recent updates and landings in seconds, the line is rarely longer than
  one. A Jim-only label would only need to be read first, checked against
  who added it.
