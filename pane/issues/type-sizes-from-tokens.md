---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

pane adopted the design system's colours but not its type: `pane/web/assets/main.css` sets 15 font sizes in raw `rem` (`h1` at 1.6rem overrides the base sheet's `--ds-text-3xl`) and a monospace stack instead of `--ds-font-mono`, so turning on accessible mode doesn't make pane's headings, labels or tables bigger. Move each to the nearest `--ds-text-*`, `--ds-font-*`, `--ds-space-*` and `--ds-radius-*` token, or drop the rule where the base sheet already covers it. Done when pane's text grows in accessible mode (a Playwright check on one heading's computed size with `data-a11y=on`). Report: [libraries pattern-drift](../../design_system/docs/audits/2026-11-29-libraries-pattern-drift.md).
