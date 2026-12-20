---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Consent / Phase 2: component"
order: 20
added: 2026-12-05
---

Add `ConsentProvider`, the banner, `use_consent(purpose)` and the "Privacy choices" panel to `design_system_dioxus`, built from the app's `docs/privacy.toml`. It renders nothing when no entry needs consent; GPC or Do Not Track counts as Reject; Accept, Reject and Choose are equally prominent with nothing pre-ticked; the answer is kept under `jimhillr.consent.v1` with a hash of the consent-needing entries (12 months for consent, 6 for a refusal); withdrawing removes the withdrawn purposes' keys; vendor scripts load from Rust only after consent. Show it on the preview site with WCAG 2.2 checks in every theme, and add a Playwright test that a first visit stores and requests nothing consent-needing. [Decision 0001](../docs/decisions/0001-privacy-and-consent.md) point 5.

The read side is in place (bear_down PR for `ab-test-behind-consent`, 2026-12-20): `design_system_dioxus::consent_given(purpose, hash)` reads `jimhillr.consent.v1` as `{"hash","at","granted"}` and `design_system_privacy::Manifest::consent_hash` makes the hash. The banner writes that same format. Until it ships nobody can consent, so Bear Down's A/B test sends no exposures and keeps no id.
