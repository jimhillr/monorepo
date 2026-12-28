---
kind: fix
priority: backlog
tags: [agent-generated]
epic: Threat check
order: 17
added: 2026-11-28
---

One dependency advisory is left in `luggage`: `chrono` is flagged unmaintained (RUSTSEC-2026-0543). It comes only through `axum-test` (`expect-json`), which the tests use. Dropping SurrealDB on 2026-12-27 cleared the rest, `rsa` 0.9 (RUSTSEC-2023-0071) included. Clear it with an `axum-test` release that leaves `chrono`, or add a dated ignore with that reason to a luggage `deny.toml`. (SEC-003, `cargo audit` in luggage, 2026-11-28.)
