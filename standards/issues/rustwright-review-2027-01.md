---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-21
---

Do on or after 2027-01-20 (E2E-009, Jim 2026-12-21: re-review rustwright every 30 days). Read Skyvern's rustwright Rust crate ([crates.io](https://crates.io/crates/rustwright), [Skyvern-AI/rustwright](https://github.com/Skyvern-AI/rustwright)) against the fallback table in [the research](../docs/research/2026-12-e2e-ui-testing.md#skyverns-rustwright-first-jim-2026-12-21): which of network stubs, the fake clock, init scripts, device and touch emulation, a mouse API, Firefox, WebKit, traces and video it now has, and whether its telemetry switches changed. Port one more test to it if anything moved. If it now has stubs, a clock and init scripts, or a Rust accessibility scan exists and the deploy job can run prebuilt Rust tests, write a to-do to restart the [Bear Down pilot](../docs/research/2026-12-e2e-ui-testing.md#the-bear-down-pilot), which stopped on 2026-12-24. Update the table and the browser coverage table with the date, move any test that can leave playwright-rs, then write the next review's to-do (rustwright-review-2027-02, on or after 2027-02-19) in this folder and delete this one.
