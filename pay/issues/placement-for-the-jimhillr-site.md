---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-08
---

The public jimhillr site ([jimhillr/www](../../jimhillr/www/README.md)) links to the sponsor portal from its header, hero, every sponsorable card, a sponsor band, the money section and the footer, but `pay_core::Placement` has no tag for "our own directory of apps", so it uses `banner`, `money-page` and `footer`, and the books can't tell a sponsorship that came from the site apart from one that came from an app's own banner. Add a placement (such as `site`), use it in [jimhillr/www/src/pages.rs](../../jimhillr/www/src/pages.rs) and [catalog.rs](../../jimhillr/www/src/catalog.rs), and keep the ledger report order in step.
