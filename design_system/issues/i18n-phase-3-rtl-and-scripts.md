---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Internationalization / Phase 3: RTL and scripts"
order: 30
added: 2026-12-08
---

Move design_system CSS to logical properties (`margin-inline-start`, `inset-inline-end`, `text-align: start`; `dioxus/assets/base.css` has five physical ones today), mirror directional icons under `dir=rtl`, let each locale name the font subsets it needs (`latin-ext` for Polish, a Noto face for Arabic or CJK) so builds ship only those, and add a check that app CSS uses no physical left/right properties. Screenshot the preview site in the `ar-XB` pseudo-locale in every theme in CI. [Decision 0002](../docs/decisions/0002-internationalization.md) point 8.
