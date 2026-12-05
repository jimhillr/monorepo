---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Consent / Phase 3: standard policy"
order: 30
added: 2026-12-05
---

Add a `PrivacyPage` route at `/privacy` and a footer **Privacy** link to `design_system_dioxus`: the shared text of [policy.md](../docs/privacy/policy.md) with the app's name, operator, `[[stored]]`, `[[sent]]` and `[[vendor]]` tables from its `docs/privacy.toml`, the date of the last change, and the Privacy choices panel. Static, no Worker. Show it on the preview site, check it meets WCAG 2.2 in every theme, and make `chores consent check` warn on a web app without the route or link. The operator is "jimhillr" and the contact privacy@jimhillr.com (Jim, open question 3 in [decision 0001](../docs/decisions/0001-privacy-and-consent.md)). Before the page ships, the address must work: add Cloudflare Email Routing for it through the `infra` project where the provider covers it (decision 0007), list the forwarding destination in `standards/settings.toml` without the address itself, and add a human task with a runbook for verifying the destination address, which only its owner can click.
