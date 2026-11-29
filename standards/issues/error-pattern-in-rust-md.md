---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

Write down the one error pattern ([audit](../docs/audits/2026-11-29-quality-pattern-drift.md)). QUAL-207 says libraries use `thiserror` and applications `anyhow`, but the 'Proper Error Handling' example in `standards/docs/rust.md` uses `anyhow::anyhow!` for every crate, and the 'error type design' note that `athenaeum/resources/code_quality/README.md` points to (`athenaeum/resources/rust/README.md`) is only a bare link. Today only 3 of 29 library crates use `thiserror` and 4 command-line binaries hand-roll `Result<_, String>` errors. Replace the rust.md example with the three shapes from the audit (library: a `thiserror` enum with lowercase messages and `#[source]`, never `Result<_, String>` in a `pub fn`; binary: `anyhow::Result` with `.context()`, `main` returning `ExitCode` and printing `<name>: {e:#}`; Worker: `worker::Result` only in the glue, the core's typed error mapped to a status and its cause logged), and add an athenaeum note in the code_quality note shape summarising the linked post and Effective Rust item 4.
