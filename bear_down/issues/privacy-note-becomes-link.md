---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Consent / Phase 4: bear_down"
order: 41
added: 2026-12-05
---

Point Bear Down's Privacy links at its own `/privacy` page. The footer paragraph is already one line and a link, and every fact is in `docs/privacy.toml`; the links still go to the guide's Privacy section because no app serves the standard page yet (its text promises **Privacy choices** and a privacy@jimhillr.com mailbox that don't exist; [design_system standard-privacy-page](../../design_system/issues/standard-privacy-page.md)). Once that lands: have `bear_down page --site` write `privacy.html` from `docs/privacy.toml` with `design_system_privacy::page`, change `privacy_href()` in `web/src/main.rs` to `/privacy`, replace the guide's Privacy section and the data list under "How to tell us a verdict is wrong" with a link to it, and update `tests/footer.spec.ts`, `tests/disagree.spec.ts` and `web/tests/stored_choices.rs` (which then reads only the manifest). [design_system decision 0001](../../design_system/docs/decisions/0001-privacy-and-consent.md) point 9.
