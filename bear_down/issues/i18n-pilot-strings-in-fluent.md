---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Internationalization / Phase 4: pilot"
order: 40
added: 2026-12-08
---

Pilot internationalization in Bear Down web: move every user-visible string into `web/locales/en-US/*.ftl` (one file per feature), and the shared words in `core/src/words/` and `core/src/cries.rs`, which the web app and the pages `bear_down page` prerenders both use, into `core/locales/en-US/`, use `design_system_i18n`, write one `index.html` per locale with translated title, description, `lang`, `dir` and `hreflang`, add the `_redirects` rule per prefix, and add the language picker and the first-visit offer (stored as `jimhillr.locale.v1`, listed in `docs/privacy.toml`). Ship only `en-US`; run the pseudo-locales in Playwright to find clipped layout. Do the same for `jimhillr/www` as the prerendered example. The library and the checks it needs are in place ([how to use them](../../design_system/docs/i18n.md#using-it-in-an-app)); words with a count (such as games left) bring Fluent into the download, about 23 KB compressed, so record the release size before and after against WEB-304. The shared account button, runway bar and support note stay `en-US` until [their words move](../../design_system/issues/i18n-shared-components-remaining-words.md). [design_system decision 0002](../../design_system/docs/decisions/0002-internationalization.md) points 4 to 6.
