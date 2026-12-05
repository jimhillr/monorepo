---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Consent / Phase 3: standard policy"
order: 30
added: 2026-12-05
---

Add a `PrivacyPage` route at `/privacy` and a footer **Privacy** link to `design_system_dioxus`: the shared text of [policy.md](../docs/privacy/policy.md) with the app's name, operator, `[[stored]]`, `[[sent]]` and `[[vendor]]` tables from its `docs/privacy.toml`, the date of the last change, and the Privacy choices panel. Static, no Worker. Show it on the preview site, check it meets WCAG 2.2 in every theme, and make `chores consent check` warn on a web app without the route or link. Needs Jim's answer to open question 3 (operator and contact) in [decision 0001](../docs/decisions/0001-privacy-and-consent.md) before it ships.
