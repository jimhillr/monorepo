---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-08
---

Move controlled_chaos from bevy 0.14 to 0.20. Dependabot [#1082](https://github.com/jimhillr/monorepo/pull/1082) bumped it in one step and the build broke in dozens of places: `bevy::core` is gone, `NodeBundle`, `Style` and `TextStyle` became required components (`Node`, `TextFont`), `EventReader` and `apply_deferred` moved, and `ScreenshotManager` was replaced by the `Screenshot` entity. #1082 was closed because Controlled Chaos is deprioritized (Jim, 2026-12-05). Do it one minor at a time (0.15, then 0.16 and on), following each release's migration guide, and check the web build, its size budget and a smoke playthrough at each step. Dependabot will offer the next bevy release; close those until this lands.
