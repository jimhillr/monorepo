---
name: Monthly adversarial review
runner: claude
schedule: "17 6 2 * *"
timezone: UTC
state: off
---

# Monthly adversarial review scheduled task

**Off (2026-12-12):** not created yet. It is switched on only after the
bug bounty system can hold high-risk findings privately
([issue](../../../risk/issues/private-channel-for-unfixed-findings.md)),
so a run never publishes an unfixed path to users or to a secret.
Creating it from the prompt below is tracked in
[an issue](../../../risk/issues/monthly-adversarial-review-task.md).

The prompt of the "Monthly adversarial review" scheduled task in the
Claude project. On the 2nd of every month at 06:17 UTC it starts a fresh
run that reviews the whole repo as an attacker would, design and
implementation, and reports only problems no decision, plan or issue file
covers yet. Jim, 2026-12-12: "We should plan to run this deep research
once a month and keep high risk findings stored in our bug bounty system.
We may need to update our bug bounty system to support this."

The first review was run by hand on 2026-12-12
([deck](../../../docs/reviews/2026-12-12-adversarial-review/deck.md),
[evidence](../../../docs/reviews/2026-12-12-adversarial-review/review.md)).
Its scope, which Jim chose then, is the default for every run until he
changes it:

- Dig deepest on what can hurt end users.
- Local attacks on a clone, plus read-only looks at what is live (plain
  `GET`s and read-only configuration). No load, no sign-in attempts and
  no writes to anything live.
- Three attackers, equal weight: an outsider, a hijacked or misled
  agent, and a compromised vendor or account.
- Standing rules may be challenged.
- One thread, no helper agents.

What differs from the first run: a high-risk finding (a working path to
users' data, to an account or to a secret) is stored in the bug bounty
system, and the public deck and issue file name only its ID, its owner
and its severity until the fix ships.

The run costs Claude credits only (the first took one thread about half
a day), so the weekly credit pacer's rules apply: it starts nothing
while the account is in overage.

History:

- 2026-12-12: first review run by hand; this doc written, task not yet
  created.

## Prompt

```text
Monthly adversarial review (2nd of the month, 06:17 UTC) of the jimhillr/monorepo repository, for Jim. This prompt is kept in standards/docs/scheduled-tasks/monthly-adversarial-review.md on main; read that file first, then AGENTS.md, and follow both.

1. If any session reports overage usage, say so in one line and end.
2. Read the last review in docs/reviews/*-adversarial-review/ (deck.md and review.md) and the open issue files it filed. List which of its action items are still open; that list is the first slide of this month's deck.
3. Index what is already covered: every docs/decisions, docs/plans and issues folder. A problem a decision, plan or issue file already covers is not a finding.
4. Review the whole repo as an attacker, design and implementation, with the default scope in the doc: end users first; local attacks on a clone plus read-only looks at what is live (no load, no sign-in attempts, no writes); an outsider, a hijacked or misled agent and a compromised vendor or account, equal weight; standing rules may be challenged; one thread, no helper agents.
5. Sort each finding. High-risk means a working path to users' data, to an account or to a secret. Store each high-risk finding in the bug bounty system the way risk/docs/runbooks says, and write only its ID, owner and severity in anything public. Never put the detail of an unfixed high-risk finding in a deck, an issue file, a PR, a commit message or a comment.
6. Write the Marp deck and evidence file in docs/reviews/<YYYY-MM-DD>-adversarial-review/, file one issue file per action item in its owning project with the write-issue skill, and open one draft PR through the open-pull-request skill.
7. Post one reply: the three findings to read first, the count stored in the bug bounty system, last month's action items still open, and the PR link. End by asking Jim to approve the PR, one card.
```
