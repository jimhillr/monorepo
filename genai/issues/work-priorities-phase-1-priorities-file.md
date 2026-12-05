---
kind: todo
priority: priority
tags: [agent-generated, agent-ignore]
epic: "Work prioritization / Phase 1: priorities file"
order: 10
added: 2026-12-05
---

Wait for Jim to accept [genai decision 0002](../docs/decisions/0002-work-prioritization.md), then remove the agent-ignore tag. Add `genai/priorities.toml`, with the product and other work split (`[split] product = 0.5`, the number the weekly pacer also uses) and spike share, seeded from Jim's current priorities (bear_down, cookbook, sparkhill focus; bogan, controlled_chaos, homer low; luggage, starcraft, profiles hold), `genai/docs/priorities.md` (format, statuses, who changes it), a `chores priorities` command (print, `--json`, `--check` run by the audit) in its own module, the file as a protected path that only a human approval lands, and glossary entries for focus, spike and target share. Make `chores next-task` read the file instead of the `# Priority Projects` and `# On Hold Projects` lists in [issues/README.md](../../issues/README.md), and delete those lists. Plan: [work prioritization](../docs/plans/2026-12-work-prioritization.md), phase 1.
