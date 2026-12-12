---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Power of 10 / Phase 3: exception inventory"
order: 30
added: 2026-12-12
---

Add `chores quality --exceptions`: print, per project, every waiver whose reason starts with a P10 rule ID and every `// P10-n:` comment, from the code, never committed ([power-of-ten.md](../docs/power-of-ten.md#recording-an-exception)). Count `macro_rules!` definitions and `[features]` flags per project for P10-8, and report a waiver of a lint that page names whose reason lacks a rule ID as a finding. Add the inventory to the weekly quality triage. [Decision 0042](../docs/decisions/0042-power-of-ten.md).
