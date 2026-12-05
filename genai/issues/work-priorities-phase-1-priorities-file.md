---
kind: todo
priority: priority
tags: [agent-generated, agent-ignore]
epic: "Work prioritization / Phase 1: priorities file"
order: 10
added: 2026-12-05
---

Wait for Jim to accept [genai decision 0002](../docs/decisions/0002-work-prioritization.md), then remove the agent-ignore tag. Add `genai/priorities.toml` seeded from Jim's current priorities: `[split] product = 50` (the number the weekly pacer also uses), `[spikes]` 5% per half, usage percentages for bear_down, cookbook and sparkhill, bogan, controlled_chaos and homer `low`, luggage, starcraft and profiles `hold`. Add `genai/docs/priorities.md` (format, statuses, the per-half caps, who changes it), a `chores priorities` command in its own module (a table per half with each project's usage target, actual share, outstanding work and weeks to finish; `--json`; `--check` for the caps, run by the audit), the file as a protected path that only a human approval lands, and glossary entries for focus, spike and usage target. Make `chores next-task` read the file instead of the `# Priority Projects` and `# On Hold Projects` lists in [issues/README.md](../../issues/README.md), and delete those lists. Plan: [work prioritization](../docs/plans/2026-12-work-prioritization.md), phase 1.
