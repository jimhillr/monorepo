---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-19
---

Add the time blips decision 0046 names to [radar.json](../radar/radar.json) and regenerate the tables in [tech-radar.md](../docs/tech-radar.md): `chrono` in Adopt (date math, in cookbook, cost and evals), `jiff` in Assess (until its 1.0), and in Hold MySQL's `TIMESTAMP` type and 32-bit `time_t` platforms (Debian i386, builds without `_TIME_BITS=64`). Each blip links [time.md](../docs/time.md). Add a detector for `chrono` in [detectors.toml](../radar/detectors.toml) if the others have one.
