---
kind: todo
priority: priority
tags: [agent-generated]
epic: Incident 2026-11-28 github-suspension
order: 20
added: 2026-11-29
---

Incident: [2026-11-28 GitHub suspension](../../operate/docs/incidents/2026-11-28-github-suspension.md). GitLab's 400 free CI minutes a month ran out at 02:23 UTC on 2026-11-29 and stopped every pipeline and gate with no warning. Add GitLab.com to standards/radar/radar.json (Jim approved it as a forge on 2026-11-28) and its CI minutes to standards/radar/limits.toml with a budget Jim sets, a warning at 80% and a stop rule. Add a read-only usage check to the billing or free-tier checks (the namespace usage API; check the field names first), and record each project's expected minutes in docs/cost.toml. Pipelines must stay scoped to changed projects (MR !46) so the budget holds.
