---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Deterministic reviews / Phase 3: facts and AI prompt on Reviews"
order: 30
added: 2026-12-15
---

Show every project's latest facts report on the Reviews page, flags first, and on each report page a **Copy AI check prompt** button that copies the prompt built from a new template, `docs/reviews/check-prompt.md`, filled with the report ([standards decision 0045](../../standards/docs/decisions/0045-deterministic-project-reviews.md) point 5; the draft template is in the decision). The snapshot reads `docs/reviews/facts/` at build time; the prompt is prerendered, copied with the clipboard API, never sent anywhere, and links to no forge. Add a Playwright test that the button copies the exact prompt. Needs phase 1 (`chores review-facts`) first.
