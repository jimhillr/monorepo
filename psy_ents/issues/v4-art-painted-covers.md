---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Version 4 art pipeline / Phase 2: first book"
order: 75
added: 2026-12-23
---

Give the front and back covers a scaffold and batch items of their own, so Flow paints them like the spreads and `psy-ents art book` uses the passed pictures. Today `--front` and `--back` crop a page of a spread or take any picture file ([cli README](../cli/README.md#book)), so a cover can repeat a story page with a zoom or an arrow on it. The kit draws both covers in the scene file (`cover` and `back`), and `ONLY=svg` leaves them out for now ([v3/tools](../v3/tools/README.md#layers-for-version-4)). Done when a Go Climbing book has covers that passed the check step.
