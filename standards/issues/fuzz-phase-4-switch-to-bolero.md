---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Fuzz testing / Phase 4: switch to Bolero"
order: 40
added: 2026-12-09
---

Not before 2027-03-09 (Jim, 2026-12-09: "Let's plan to switch to bolero at some point. check back in 90 days"; a one-off reminder in the fuzz testing thread fires that day). Check whether [Bolero](https://github.com/camshaft/bolero) still pins `indexmap = "=2.11.2"` in `bolero-generator-derive` (try `cargo add --dev bolero` in `chores`). If the pin is gone, move the fuzz targets from the `fuzz/` crates to Bolero `#[test]` targets so stable `cargo test` replays every saved input on every PR, update FUZZ-003 in [fuzzing.md](../docs/fuzzing.md) and [decision 0041](../docs/decisions/0041-fuzz-testing.md) item 1, and check Bolero's libFuzzer engine against [licenses.toml](../licenses.toml). The named unit test of FUZZ-005 stays. If the pin is still there, report to Jim and push this date out 90 days.
