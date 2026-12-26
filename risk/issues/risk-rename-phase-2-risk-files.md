---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Risk rename / Phase 2: docs/threat.toml becomes docs/risk.toml"
order: 20
added: 2026-12-12
---

Rename every project's `docs/threat.toml` (its risk model) to `docs/risk.toml`, and `standards/docs/threat.toml` to match, in one mechanical PR: the readers (`threat_file.rs` in the risk model crate, `is_threat_file` in `chores/src/badges.rs`, `is_security_file` in the summary, the `standards/reviewers.toml` and `forge/reviewers.toml` paths) accept both names during that PR and only `risk.toml` after it. `docs/risks/` (one file per entry) already has its new name; `[[threat]]` becomes `[[risk]]` in what is left of the main file. Rename the `threat-model-*` and `threat-check-*` issue files to `risk-model-*` and `risk-check-*`, and the "Threat check" epic heading in `issues/README.md`. Needs phase 1, and no open PR touching a `threat.toml`.
