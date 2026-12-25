---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Private GitHub / Phase 5: deploys off runners"
order: 52
added: 2026-12-25
---

Keep the bundle the PR checks already build, so a deploy never builds again ([cost figures](../docs/plans/2026-12-private-github.md#deploys-off-github-what-they-cost)). Decision [deploy 0001](../../deploy/docs/decisions/0001-deploy-domain.md) point 7 already asks for this.

1. In the PR's project job, after `ci` passes, build the release bundle with no secret in the environment and store it with its SHA-256, named by the project and the git tree hash of every file it is built from (the inputs [reuse by inputs](ci-results-phase-5-reuse-by-inputs.md) works out).
2. A deploy uses a bundle only when the landed commit has the same tree hash for that project and the SHA-256 matches. No match means the old way: build, then deploy.
3. Decide where it is stored. GitHub's artifact storage is already over its free 0.5 GB ([actions-storage-by-name](actions-storage-by-name.md)), so R2 is the likely home: 10 GB free, then $0.015 a GB-month, with a 3-day expiry. Writing to R2 from a PR job needs a credential, which Jim approves; a PR's job must not be able to overwrite another tree's bundle.
4. Measure first: how many minutes the release build adds to PR checks, and how often the landed tree matches.

This also takes the deploy token away from project build code ([deploy-token-reaches-project-build-code](../../deploy/issues/deploy-token-reaches-project-build-code.md)). About $0 to $1 a month. Done when one project's Push Main deploy uploads the PR's bundle, checked by hash, without building.
