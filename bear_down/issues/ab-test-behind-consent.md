---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Consent / Phase 4: bear_down"
order: 40
added: 2026-12-05
---

Put `bear_down.ab_id` (`localStorage`) behind `experiment` consent and `bear_down.seen.*` (`sessionStorage`) and the exposure events behind `measurement` consent, using the design system's consent component. Without consent, pick the arm per page load without storage and send no exposure events. List every key in `docs/privacy.toml`. [design_system decision 0001](../../design_system/docs/decisions/0001-privacy-and-consent.md).
