---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-06
---

forge/merger/README.md still describes the GitLab-primary interim as current: "GitHub Actions as GitLab's CI (interim)", "GitHub pull requests through GitLab (interim)" (the merger opening draft GitLab MRs for GitHub PRs) and the coordinator's "Dry run: today's merger still lands GitLab MRs and the mirror copies them". Since forge decision 0007 the coordinator lands from either forge (COORD_LIVE and COORD_PUSH are 1) and the push mirror is gone. Rewrite or delete those sections, and remove the old GitLab merge queue code they describe if nothing calls it.
