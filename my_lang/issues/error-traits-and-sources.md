---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

`CodegenError` has `Display` but no `std::error::Error` impl, and `AotError`, `JitError` and `CliError` implement `Error` without `source()`, though `CliError::Read` holds an `io::Error` and `AotError::CodegenError` holds a `CodegenError` ([audit](../../standards/docs/audits/2026-11-29-quality-pattern-drift.md), QUAL-303). `AotError::ParseError` and `JitError::ParseError` hold a `String` made with `{e:?}`, which is why parse errors print debug output (the message itself is already tracked in `readable-parse-errors.md`). Move the four enums to `thiserror` with `#[source]`/`#[from]`, hold the `ParseError` itself instead of a string, and drop the `Error` suffix from `AotError::ParseError` and `CodegenError` variants (clippy pedantic `enum_variant_names`).
