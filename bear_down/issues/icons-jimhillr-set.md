---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-12
---

Bear Down's masthead draws its own ☀ and ☾ light/dark toggle in `web/src/main.rs`, which `design_system_dioxus::SchemeToggle` was promoted from and now draws with the jimhillr icon set's `Sun` and `Moon` ([rules](../../design_system/docs/icons.md)). Replace the local toggle with `SchemeToggle`, or at least draw it with `Icon`, so every app's switch looks the same. Put before and after screenshots in the PR.
