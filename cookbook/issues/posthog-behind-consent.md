---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Consent / Phase 5: cookbook"
order: 50
added: 2026-12-05
---

Move PostHog behind `replay` consent: list its keys and hosts in `docs/privacy.toml`, load it from the design system's consent component instead of `<script src="/posthog.js">` in `index.html`, replace its privacy note with the footer link to `/privacy`, and remove its `localStorage` keys when replay is withdrawn. Waits on Jim's answer to open question 1 in [design_system decision 0001](../../design_system/docs/decisions/0001-privacy-and-consent.md); if he drops replay, delete `public/posthog.js`, its CSP hosts and its cost and threat entries instead.
