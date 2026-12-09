---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-09
---

Decide when PR screenshots move off the forge. Forge decision 0013 ([../docs/decisions/0013-pr-screenshots.md](../docs/decisions/0013-pr-screenshots.md)) keeps them in each PR's own commits, which grows the forge's copy of the repo (about 300 MB a month at 20 UI PRs a day) though not clones of main. Add a size check to the weekly billing or resource audit, and when the repo passes 2 GB on either forge (or before 5x the projects), design a public R2 bucket with a lifecycle rule (delete after 180 days) and a per-job write credential minted by Infra Mint, behind `chores screenshots publish --to r2`, through `infra` IaC.
