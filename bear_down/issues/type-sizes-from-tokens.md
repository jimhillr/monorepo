---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

bear_down adopted the design system's colours but not its type: `bear_down/web/src/style.css` sets 15 font sizes in raw `rem` (`header h1` at 2rem) and spacing in raw px, so accessible mode's bigger text doesn't reach its headings, odds or vote buttons. Move each to the nearest `--ds-text-*`, `--ds-space-*` or `--ds-radius-*` token, or drop the rule where the base sheet covers it. Done when bear_down's text grows in accessible mode (a Playwright check on one heading's computed size with `data-a11y=on`). Report: [libraries pattern-drift](../../design_system/docs/audits/2026-11-29-libraries-pattern-drift.md).
