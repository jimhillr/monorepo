---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Blue Eel native apps / Phase 1: the app, on Linux"
order: 30
added: 2026-12-24
---

Keep the native app's progress and settings in a file in the app's own data folder instead of the web view's `localStorage` ([decision 0009](../docs/decisions/0009-native-apps.md) item 4). Answer the `store.*`, `settings.*`, `place.*`, `carry.*`, `forget.*` and `setup.*` calls of `device.js` in Rust on native, with the same tests run against both. Write whole files and swap them in, so a crash or a flat battery never loses a learner's place. Later, on tablets, the file is left out of iCloud and Google backups (SPRK-006): iPad's excluded-from-backup mark and Android's `allowBackup="false"` with data extraction rules, each with a check. Update `docs/privacy` and `docs/threat.toml`.
