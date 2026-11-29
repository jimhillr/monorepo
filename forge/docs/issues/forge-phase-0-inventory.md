---
added: 2026-11-28
kind: todo
priority: priority
tags: [agent-generated]
epic: "forge / Phase 0"
order: 0
---

# Phase 0: inventory every GitHub process

- Status: draft 2 done on 2026-11-28. One re-check is left.

List every workflow in `.github/workflows`, the Default ruleset, environments, CODEOWNERS, Dependabot config and native scanners. Map each one to decision 0001's design and the GitLab parity table.

Done so far: [`docs/plans/inventory.md`](../plans/inventory.md) lists all 28 workflows, the 2 rulesets, 4 environments, 25 secret names, the repo config, native features and the code that calls the GitHub API. Each item has a neutral home, a conformance case and a phase. It was checked against a full clone at main `7e169dd` (#921).

Left to do:
- Re-check the PRs merged after #921 (930, 935, 954, 988, 994, 998) once a copy of main from the suspension time is readable (GitHub back, or Jim's GitLab import).
- Jim answered on 2026-11-28 (see the inventory). Decision 0003 waits for his acceptance.
