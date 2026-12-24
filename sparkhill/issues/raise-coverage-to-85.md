---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-24
---

Get [Blue Eel](../blue_eel/README.md) (`sparkhill/blue_eel`) to the 85% line coverage minimum (COV-001, [testing.md](../../standards/docs/testing.md#code-coverage)) and remove its line from [`standards/coverage.toml`](../../standards/coverage.toml), where its floor is 81.36%. It was at 87.14% in the nightly run of 2026-12-20; new screens since then took it to 7,248 of 8,909 lines on 2026-12-24, so about 325 more lines get it there. The most uncovered lines were in [components/learner_data.rs](../blue_eel/src/components/learner_data.rs) (153 of 238), [experts/practice_note.rs](../blue_eel/src/experts/practice_note.rs) (107 of 169), [components/grants.rs](../blue_eel/src/components/grants.rs) (81 of 113), [components/my_class.rs](../blue_eel/src/components/my_class.rs) (77 of 119), [pages/join.rs](../blue_eel/src/pages/join.rs) (76 of 130) and [pages/join/grants.rs](../blue_eel/src/pages/join/grants.rs) (all 75). Test the screens on the pretend device, as [test_device.rs](../blue_eel/src/test_device.rs) shows. Raise the floor if it goes up but stays under 85%.
