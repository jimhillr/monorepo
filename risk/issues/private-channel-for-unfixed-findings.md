---
kind: todo
priority: priority
tags: [agent-generated]
added: 2026-12-12
---

AR-11 in the [adversarial review](../../docs/reviews/2026-12-12-adversarial-review/deck.md). `SECURITY.md` asks outsiders to report holes privately, but our own audits and reviews publish unfixed ones in issue files and PRs on a public repository. Jim, 2026-12-12: "keep high risk findings stored in our bug bounty system. We may need to update our bug bounty system to support this." So the private channel is the bug bounty system ([risk decision 0001](../docs/decisions/0001-bug-bounty-program.md)), and it has to change to take findings we make ourselves:

- Record the change as a new risk decision that amends 0001: a finding from a review, an audit or an agent is a report like an outsider's, with a `YYYY-NN` ID, a severity and an owner, reporter `internal`, and no revenue share.
- Pick where an unfixed report's detail lives. 0001 says reports reach Jim only and never an agent token, but an agent wrote these, so the decision says which identity may write one and which may read one back to fix it. The decision compares at least a GitHub private security advisory ($0, GitHub only, and "GitHub is only a forge" counts against it), a private repository on both forges ($0), and an Access-gated store in pane ($0 on the free plan), each with its cost now, at 5x and at 100x.
- Add a rule to [security.md](../../standards/docs/security.md): a high-risk finding (a working path to users' data, to an account or to a secret) goes into that store, and its public issue file names only the ID, owner and severity until the fix ships; then an advisory in `standards/docs/security/advisories/` discloses it, as 0001 point 6 says. The `run-an-actor`, `code-review`, `write-issue` and `deep-project-review` skills say so.
- Write the runbook in `risk/docs/runbooks/` for filing, reading and closing an internal report, which the [monthly adversarial review](../../standards/docs/scheduled-tasks/monthly-adversarial-review.md) follows.
- Decide with Jim whether the findings already public, this review's included, move there.

0001's own phases 1 to 4 are not built yet (`SECURITY.md` still says "there is no bounty"), so this can land before or with them. $0.
