---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Each product stands on its own"
order: 10
added: 2026-12-24
---

Prove a product can have mail on its own host ([standards decision 0055](../../standards/docs/decisions/0055-each-product-stands-on-its-own.md) item 3). Add `blue-eel.jimhillr.com` to Email Routing in `src/stacks/email_routing.rs` with one rule, `privacy@blue-eel.jimhillr.com`, to a test Email Worker, while the same name keeps serving the site. Send a real mail and an automatic answer through `reply()`, and check SPF, DKIM and DMARC pass on the answer. Re-read Cloudflare's Email Routing docs at the source first (subdomains, the 30 mail domains a zone, whether a name with a site may also take mail). If it can't work, switch to Jim's plus form, `privacy+blue-eel@jimhillr.com`, with a rule for the exact address, and find out whether the subaddressing switch can be set from code. Write what you found into `standards/docs/email.md` and decision 0055's item 3. No page shows a product address before this passes.

Where it is (2026-12-24): the docs are read and written into decision 0055 item 3, and the test Email Worker is [spikes/product_mail](../spikes/product_mail/README.md), whose README has the steps. Left: the routing PR, the test mail, and the PR that writes the result and removes the trial.
