---
kind: todo
priority: priority
tags: [agent-generated]
epic: "CI speed (decision 0006) / Phase 4: GitHub and Forgejo"
order: 40
added: 2026-11-29
---

Give GitHub its own jimhillr/jimhillr-tools with the same chores tools build job, publishing to its Releases and GHCR from a tools environment limited to main, and switch .github/workflows/pull-request-ci.yml to the pinned tools and image. Both forges' builds must agree on every sha256 in tools.lock (decision 0006 point 6). Forgejo follows when it is added.
