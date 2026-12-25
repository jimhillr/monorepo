---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Consent / Phase 4: bear_down"
order: 41
added: 2026-12-05
---

Point Bear Down's Privacy links at its own `/privacy` page. The footer paragraph is already one line and a link, and every fact is in `docs/privacy.toml`; the links still go to the guide's Privacy section because no app serves the standard page yet ([design_system standard-privacy-page](../../design_system/issues/standard-privacy-page.md)). **Privacy choices**, which the page's text promises, is in Bear Down's footer since 2026-12-23.

What still blocks it is the contact address. [Standards decision 0055](../../standards/docs/decisions/0055-each-product-stands-on-its-own.md) (2026-12-24) gives each product its own, on its own host (`privacy@bear-down.jimhillr.com`), answered in the product's admin area, and no page may show an address until a test mail has gone through ([product-mail-address-spike](../../infra/issues/product-mail-address-spike.md), then [privacy-inbox-as-a-library](../../design_system/issues/privacy-inbox-as-a-library.md)). Don't publish `privacy@jimhillr.com` as Bear Down's contact.

Then: have `bear_down page --site` write `privacy.html` from `docs/privacy.toml` with `design_system_privacy::page`, change `privacy_href()` in `web/src/main.rs` to `/privacy`, replace the guide's Privacy section and the data list under "How to tell us a verdict is wrong" with a link to it, and update `tests/footer.spec.ts`, `tests/disagree.spec.ts` and `web/tests/stored_choices.rs` (which then reads only the manifest). [design_system decision 0001](../../design_system/docs/decisions/0001-privacy-and-consent.md) point 9.
