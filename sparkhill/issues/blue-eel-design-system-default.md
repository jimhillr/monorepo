---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-08
---

Once Blue Eel's domain expert approves the design system look (the `look` mode, `blue_eel/src/look.rs`, off by default; Jim 2026-12-08), make it the default: move the pages' inline `style:` strings into a stylesheet on `--ds-` tokens so `public/look.css` needs no `!important`, remove the classic look and the mode, and drop the compiled-in CSS in favor of linked files ([webapp-dioxus-0-7-for-design-system](webapp-dioxus-0-7-for-design-system.md); the app is on Dioxus 0.7 since 2026-12-12). Not before the expert says yes.
