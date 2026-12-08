---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Internationalization / Phase 4: pilot"
order: 40
added: 2026-12-08
---

Pilot internationalization in Bear Down web: move every user-visible string into `web/locales/en-US/*.ftl` (one file per feature), use `design_system_i18n`, write one `index.html` per locale with translated title, description, `lang`, `dir` and `hreflang`, add the `_redirects` rule per prefix, and add the language picker and the first-visit offer (stored as `jimhillr.locale.v1`, listed in `docs/privacy.toml`). Ship only `en-US`; run the pseudo-locales in Playwright to find clipped layout. Do the same for `jimhillr/www` as the prerendered example. Needs phases 1 and 2. [design_system decision 0002](../../design_system/docs/decisions/0002-internationalization.md) points 4 to 6.
