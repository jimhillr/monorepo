---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Blue Eel management app / Phase 6: learner setup links"
order: 60
added: 2026-12-06
---

The Learner setup page makes a link `#setup=v1;<mode>=<choice>;...` and a QR code (drawn by a Rust crate) from the modes Blue Eel declares; Blue Eel's `#setup` handler asks which learner and saves the choices in `localStorage` where `blue_eel/src/modes.rs` keeps them, ignoring anything undeclared. Nothing is sent (SPRK-006). Record it as sparkhill decision 0002 (Jim accepted it with the plan, 2026-12-06). Needs [blue-eel-manage-3-app-shell-and-letters](blue-eel-manage-3-app-shell-and-letters.md). Design section 5 of the [plan](../docs/plans/2026-12-blue-eel-management-app.md).
