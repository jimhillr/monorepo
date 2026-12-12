---
kind: todo
priority: priority
tags: [agent-generated]
added: 2026-12-12
---

AR-11 in the [adversarial review](../../docs/reviews/2026-12-12-adversarial-review/deck.md). `SECURITY.md` asks outsiders to report holes privately, but our own audits and reviews publish unfixed ones in issue files and PRs on a public repository. Add a rule to [security.md](../../standards/docs/security.md): a finding that names a working path to users' data or to a secret is written as a GitHub private security advisory (free), and its public issue file names only the owner and the advisory, until the fix lands; the `run-an-actor`, `code-review` and `write-issue` skills say so. Decide with Jim whether the findings already public, this review's included, move there. [Forge decision 0009](../../forge/docs/decisions/0009-private-github.md) removes the need once GitHub is private. $0.
