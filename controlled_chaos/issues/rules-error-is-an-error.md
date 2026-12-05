---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

`RulesError` in `src/rules.rs` has `Display` but no `std::error::Error` impl, unlike `DeckBuildError` and `script::ParseError` next to it, so it can't be used with `?` into a boxed or `anyhow` error ([audit](../../standards/docs/audits/2026-11-29-quality-pattern-drift.md), QUAL-303 C-GOOD-ERR). Add the impl (or move all three to `thiserror`, which the crate doesn't depend on yet) and a test that it is `Send + Sync + Error`.
