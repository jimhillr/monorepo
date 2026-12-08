---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Internationalization / Phase 5: dates and numbers"
order: 50
added: 2026-12-08
---

Add `design_system_i18n::format` for dates, times, numbers, currency and relative times with one API and two backends: the browser's `Intl` through `js-sys` on `wasm32`, ICU4X 2.x with compiled data for shipped locales only in prerender builds. Times show in the visitor's time zone with the zone named. Add tests comparing both backends for each shipped and pseudo locale, and a `strings` finding for `format!` used on numbers or dates in UI code. [Decision 0002](../docs/decisions/0002-internationalization.md) point 7.
