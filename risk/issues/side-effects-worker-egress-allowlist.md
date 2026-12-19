---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Side-effect guards / Phase 4: Workers fail closed on undeclared hosts"
order: 40
added: 2026-12-19
---

Layer 4 of the [side-effect guards plan](../docs/plans/2026-12-side-effect-guards.md#layer-4-workers-fail-closed-on-undeclared-hosts-runtime): design an `[[egress]]` table in each docs/threat.toml, a small egress wrapper that compiles those hosts in and refuses any other (counted in telemetry, no URL or body logged), and a risk check drift rule. Then move the 9 crates that call worker::Fetch onto it, one PR each, and make the wrapper the only allowed caller of worker::Fetch::send in the Clippy list.
