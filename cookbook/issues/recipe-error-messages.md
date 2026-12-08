---
kind: fix
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

Readers who open a missing day see 'Could not load recipe for day 5: Recipe not found: Recipe with id 'day-5' not found', because `RecipeError::NotFound` adds 'Recipe not found:' to a message that `cookbook/data_md` already words in full ([audit](../../standards/docs/audits/2026-11-29-quality-pattern-drift.md)). `RecipeError` and `PlanError` in `core/src/lib.rs` are also two identical enums with capitalized messages (QUAL-303), a `StorageError` variant that repeats the enum name, and `io::Error`s flattened into `String` so the cause is lost. Move both to `thiserror` with lowercase messages, carry the id or week as a field instead of a pre-written sentence, keep the I/O cause as `#[source]`, and fix the message in `web/src/components/recipe.rs`. While there, `recipe_gen`'s `main` returns `Box<dyn Error>` and calls `process::exit`; use `anyhow` like the other binaries.
