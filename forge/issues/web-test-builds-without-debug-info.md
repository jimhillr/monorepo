---
kind: todo
priority: backlog
tags: [agent-generated]
epic: CI minutes
order: 74
added: 2026-12-29
---

The browser tests of `cahokia/web`, `cookbook/web` and `pane/web` load a debug build that carries full debug info. In Blue Eel that was 148 of 157 MB; leaving it out (`debug = false` and `strip = "debuginfo"` in `[profile.wasm-dev]`, see [its Cargo.toml](../../sparkhill/blue_eel/Cargo.toml)) cut a cold build from 208 to 85 seconds and a page load from 0.45 to 0.17 seconds (2026-12-29). Do the same in those three workspaces, and try it in `bear_down`, which keeps line tables only. Measure each before and after.
