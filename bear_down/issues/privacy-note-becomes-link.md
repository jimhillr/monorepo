---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Consent / Phase 4: bear_down"
order: 41
added: 2026-12-05
---

Replace the privacy paragraph in the footer of `web/src/main.rs` and the privacy lines in [the user guide](../docs/user/README.md) with the design system's footer link to `/privacy`, keeping one line beside the vote buttons ("Votes are anonymous. Privacy"). Move every fact the paragraph states (votes and notes to the `telemetry` Worker, the ranking-view events, IP used only for rate limits and never stored, notes kept about 90 days, only counts published, Cloudflare Web Analytics, DNT and GPC turn voting off) into `docs/privacy.toml` so the page says the same, and update `tests/votes.spec.ts`. [design_system decision 0001](../../design_system/docs/decisions/0001-privacy-and-consent.md) point 9.
