---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-14
---

The jimhillr icon set has no star, so Bear Down's "always open on this team" button in the masthead still draws the text glyphs ☆ and ★ (`bear_down/web/src/main.rs`, `bear_down/cli/src/prerender.rs`) while its neighbors (help, light and dark, sponsor) use [the set](../docs/icons.md). Add `Star` (outline) with a filled state, following the set's rules, so Bear Down's star and any app's favorite can use `Icon`. Then swap Bear Down's star in the app and the prerender together.
