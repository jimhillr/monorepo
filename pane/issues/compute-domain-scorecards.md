---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Simple dashboard / Phase 3: domain scorecards"
order: 20
added: 2026-11-28
---

Add `pane_model::scorecards`: one scorecard per domain, worked out from the snapshot so it is testable without a browser ([roadmap](../docs/roadmap.md)). Domains, by their domain names (Jim, 2026-11-29: one list, scorecards per domain): build, review, risk, infra, cost, requirements, quality, data and work. Build, quality, risk, review, infra and data come from the repo health groups in `standards/repo-health.toml`, plus requirements (eval coverage and must verdicts), cost (cost against budget, from `Snapshot.costs`) and work (open TODOs and FIXes, human issues by age). Each has a light (worst of its signals, grey when unknown), one headline number, and the projects that make it worse, worst first. Thresholds go in `pane/health.toml`. Jim confirmed these nine areas (2026-11-29). He also asked that domains be strongly defined in one place in the docs, and as strong Rust enums wherever code names them, in a shared dev-plane data model: the `Domain` enum in the `jimhillr/model` crate (jimhillr decision 0001). Build the scorecards on that enum, not on strings; wiring pane to it is `jimhillr/issues/model-pane-scorecards.md`.
