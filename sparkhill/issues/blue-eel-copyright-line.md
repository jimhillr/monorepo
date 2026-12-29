---
kind: fix
priority: priority
tags: [agent-generated]
epic: "Copyright on every site and product"
order: 30
added: 2026-12-28
---

Blue Eel's menu says "© 2020", copied from the original app. Show the shared copyright line instead, with the current year: `Copyright {}` from `design_system_dioxus` in [left_bar.rs](../blue_eel/src/components/left_bar.rs) ([rules](../../standards/docs/copyright.md)). It also belongs at the foot of the pages without the menu (the landing page, /privacy, /help), in their prerendered HTML too. Change the accept line of SPRK-014 in [requirements.md](../docs/requirements.md), its eval, the README and `not-found.spec.ts` with it.
