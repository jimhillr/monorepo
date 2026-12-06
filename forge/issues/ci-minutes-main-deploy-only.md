---
kind: todo
priority: priority
tags: [agent-generated]
epic: CI minutes
order: 50
added: 2026-12-06
---

Push Main CI/CD runs the full `mise run ci` (fmt, clippy, build, tests, e2e) again for about 10 projects per landing (1,988 project jobs, 6,935 billed minutes a week), though the gate lands only a PR head whose checks passed. Decide with Jim whether main can build and deploy (`mise run release` and `deploy`) without re-running ci when the landed tree equals the checked head, keeping the full ci on the nightly run and on batch landings. Up to 5,000 billed minutes a week until [phase 5](private-github-phase-5-deploys-off-runners.md) takes deploys off runners ([CI minutes](../docs/research/2026-12-ci-minutes.md)).
