---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Infrastructure as code / Phase 5: GitLab"
order: 30
added: 2026-11-28
---

Run the `gitlab` stack's plan in PR and MR CI, apply the saved plan on main, and add it to the weekly drift plan, like the other stacks. A drift finding opens an issue file (decision 0007). Check that gitlab.com's API and the provider's release download are reachable from the cloud sandbox and from GitLab runners; the github stack hit proxy blocks on api.github.com/orgs, so record any block in `infra/README.md`.
