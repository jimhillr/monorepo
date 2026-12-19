---
kind: fix
priority: backlog
tags: [agent-generated]
added: 2026-12-19
---

`forge/merger` casts times to `usize`, which is 32 bits on `wasm32` (TIME-103, [time.md](../../standards/docs/time.md)): `(now_ms() / 60_000) as usize` at `merger/src/coord_glue.rs` lines 288 and 1009, and `(worker::Date::now().as_millis() / 300_000) as usize` at `merger/src/lib.rs` line 628. They work today (minutes fit in 32 bits for thousands of years) but break silently if the division moves. Do the modulo or turn arithmetic in `u64` and convert only the small result with `usize::try_from`, and turn on `clippy::cast_possible_truncation` for the crate. Found by the [Y2038 audit](../../standards/docs/research/2026-12-y2038-audit.md).
