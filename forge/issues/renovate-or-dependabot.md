---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-05
---

Forge decision [0001](../docs/decisions/0001-provider-agnostic-processes.md) point 3 lists Renovate among the scanners that run "the same on every host", with Dependabot as a native extra "nothing relies on". The repo has no Renovate config; it runs `.github/dependabot.yml`, and PR triage, the reviewer's [decision 0008](../docs/decisions/0008-reviewer-runner-and-private-github.md) scope ("safe patch/minor Dependabot bumps") and AGENTS.md all depend on Dependabot, which works only on GitHub. So GitLab and a future Forgejo get no dependency bumps. Put the choice to Jim with each option's cost: adopt Renovate (self-hosted as a scheduled job or the hosted app, one config for every forge, and port the triage and reviewer rules), or amend point 3 to say Dependabot on GitHub is the bump source until a second forge needs one. See the [audit report](../docs/audits/2026-12-05-operate-decision-drift.md).
