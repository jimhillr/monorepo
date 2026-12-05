---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

`pane_model` returns `Result<_, String>` from `parse_pulls`, `parse_ready`, `parse_merged` and more, beside a good `SnapshotError`, and `pane/snapshot` is the repo's largest hand-rolled error path: 22 `Result<_, String>` functions and 22 `map_err(|e| format!(...))` calls that rebuild `anyhow`'s `.context()` by hand ([audit](../../standards/docs/audits/2026-11-29-quality-pattern-drift.md), QUAL-207). Give the model's parsers a `thiserror` enum (or reuse `SnapshotError::Parse`), and move `pane/snapshot` to `anyhow` with `.context()` and `pane_snapshot: {e:#}` in `main`. `parse.rs`'s `deploy_url`, `release_tag` and `package_name` turn a TOML error into `None`; say why that is safe in a comment, as `cost/cli` does, or report it.
