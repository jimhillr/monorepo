---
kind: todo
priority: priority
tags: [agent-generated]
epic: "CI speed (decision 0006) / Phase 1: tools and pin"
order: 10
added: 2026-11-29
---

Add `chores tools build`, `chores tools fetch` and `chores tools pin` and the `forge/ci/tools.lock` pin file (forge decision 0006 points 2, 5 to 7). Build static musl binaries of chores, threat, cost, evals, royalty and the gate with --locked and reproducible flags; key each by its source tree SHA on main; fetch verifies sha256 against tools.lock on main. Make the GitLab `jimhillr-tools` project through infra (decision 0007) with a protected publish token minted by Infra Mint, triggered by the merger after a merge touching a tool path.
