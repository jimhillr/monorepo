---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Consent / Phase 3: standard policy"
order: 30
added: 2026-12-05
---

Serve the standard privacy page. `design_system_privacy` already builds it as static HTML from [policy.md](../docs/privacy/policy.md) and an app's `docs/privacy.toml` (`page`, `STYLESHEET`). Email Routing is on for jimhillr.com (`infra/src/stacks/email_routing.rs`), but privacy@jimhillr.com works only once [privacy-inbox-worker](privacy-inbox-worker.md) lands (Jim, 2026-12-23: requests are stored and shown in pane, never forwarded to his inbox); no page may show the address before that. What's left, in order: (1) the **Privacy choices** panel the policy text promises is `design_system_dioxus::PrivacyChoices` (Bear Down shows it in its footer); the static page can't hold it, so it points to where the app does. Show the page on the preview site, check it meets WCAG 2.2, and have each app write it to `public/privacy.html` at build time with its footer's Privacy link pointing at `/privacy`; (2) make `chores consent check` warn on a web app without the page or the link. The operator is "jimhillr" and the contact privacy@jimhillr.com (Jim, open question 3 in [decision 0001](../docs/decisions/0001-privacy-and-consent.md)).
