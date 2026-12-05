---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

`design_system_model` returns `Result<_, String>` from its public API (`DesignSystem::load`, `resolve_all`, `load_app_theme`, `find_app_themes`, `check`), and `design_system/cli` and `preview` pass those strings on with hand-written `map_err(|e| format!("{}: {e}", path.display()))` (12 of them) ([audit](../../standards/docs/audits/2026-11-29-quality-pattern-drift.md), QUAL-207). Give the model a `thiserror` enum (read, parse, unknown token, failed check) with the path as a field, and move both binaries to `anyhow` with `.context()` and `{e:#}` in `main`.
