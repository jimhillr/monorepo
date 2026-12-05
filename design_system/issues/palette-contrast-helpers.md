---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

controlled_chaos copies the WCAG contrast maths (`contrast`, `luminance` and `readable_on` in `controlled_chaos/src/theme.rs`) because `design_system_palette` has the colours but not the maths, which lives only in `design_system_model`. It also indexes `text_px[2]` with its own `BODY_STEP` constant to find the body size. Add `Rgba::contrast`, a `readable_on` helper and a named body size (`Tokens::text_body_px` or similar) to the palette, keeping it dependency-free and tested against the WCAG examples, then delete controlled_chaos's copies. Done when no game computes contrast itself. Report: [libraries pattern-drift](../docs/audits/2026-11-29-libraries-pattern-drift.md).
