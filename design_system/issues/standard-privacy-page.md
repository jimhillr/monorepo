---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Consent / Phase 3: standard policy"
order: 30
added: 2026-12-05
---

Serve the standard privacy page. `design_system_privacy` already builds it as static HTML from [policy.md](../docs/privacy/policy.md) and an app's `docs/privacy.toml` (`page`, `STYLESHEET`). What's left, in order: (1) the address must work before any page shows it: add Cloudflare Email Routing for privacy@jimhillr.com through the `infra` project (decision 0007; its generated Cloudflare bindings don't cover Email Routing yet, so regenerate them first), list the forwarding destination in `standards/settings.toml` without the address itself, and add a human task with a runbook for verifying the destination address, which only its owner can click; (2) once the consent component (consent-component.md) gives every app its **Privacy choices** panel, which the policy text promises, show the page on the preview site, check it meets WCAG 2.2, and have each app write it to `public/privacy.html` at build time with its footer's Privacy link pointing at `/privacy`; (3) make `chores consent check` warn on a web app without the page or the link. The operator is "jimhillr" and the contact privacy@jimhillr.com (Jim, open question 3 in [decision 0001](../docs/decisions/0001-privacy-and-consent.md)).
