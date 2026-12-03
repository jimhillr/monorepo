---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

`StoreError` says 'Its message is for the Worker's own log', but `backend::handle` drops it with `unwrap_or_else(|_| Response::error(500, ...))` and `lib.rs` logs only 'state store error on {method} {path}', so when D1 fails nothing records why ([audit](../../standards/docs/audits/2026-11-29-quality-pattern-drift.md), QUAL-207: never swallow an error). `StoreError` also has no `Display` or `std::error::Error` impl (QUAL-303). Implement both, return the error (or its message) to the glue next to the 500 response, and log it there with `console_error!`; the message comes from `worker::Error` on a D1 call and never holds state contents, as the type's doc already promises. Add a test that a failing store gives 500 and a message.
