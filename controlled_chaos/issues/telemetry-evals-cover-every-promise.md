---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-05
---

CHAOS-006's accept line promises more than its four evals check, and the game sends an event the requirement doesn't list. (1) `round` every fifth round is tested by `round_events_come_every_round_step` in `src/telemetry.rs` but no eval names it. (2) The web build also sends `quit` on `pagehide` (`send_quit_on_pagehide`), which CHAOS-006 doesn't mention: add it to the accept line. (3) "Browsers that send DNT or GPC are not counted" is the telemetry Worker's job and is checked by its TELE-003 evals; say so in CHAOS-006 rather than leave it unchecked here. (4) "Desktop and Android builds send nothing" has no check: add a native test that the app without the web plugin registers no `TelemetrySink`. Add evals for (1) and (4) in [evals.toml](../evals.toml). See the [audit report](../docs/audits/2026-12-05-controlled_chaos-requirements-reality.md).
