---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-05
---

CHAOS-005 promises settings survive a relaunch "on web, desktop and Android", but its evals exercise only the desktop file store (`SettingsStore::File` in `src/settings.rs`): the `Browser` (localStorage) store and Android's `internal_data_path` path are compiled only for those targets and never tested. Add a `wasm-bindgen-test` for the `Browser` store's round trip (or a Playwright check in the web smoke test that reloads after a settings change), and a unit test for the Android path choice behind a function that takes the data path, then list them in [evals.toml](../evals.toml). See the [audit report](../docs/audits/2026-12-05-controlled_chaos-requirements-reality.md).
