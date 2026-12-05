---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-05
---

Once pane's [#1199](https://github.com/jimhillr/monorepo/pull/1199) lands, replace Bear Down's own `SchemeToggle` in `web/src/main.rs` with the design system's `SchemeToggle { default_theme: "bears" }` and drop `.scheme-toggle` from `web/src/style.css`, so every app shares one light/dark switch. Keep `tests/scheme.spec.ts` passing (update its selector to `.ds-scheme-toggle`).
