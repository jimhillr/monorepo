---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-12
---

Swap the management app's last Unicode icon for the jimhillr icon set ([rules](../../design_system/docs/icons.md)): "← All letters" in `blue_eel_manage/src/letters.rs` becomes `Icon { name: IconName::ArrowLeft }` beside "All letters" (blue_eel_manage already uses `design_system_dioxus`), with its tests and before and after screenshots in the PR. The learner app's ☰, ⋮ and ✓ moved to the set on 2026-12-13 (`blue_eel/src/components/icon.rs`).
