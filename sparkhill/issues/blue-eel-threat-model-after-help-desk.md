---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-24
---

Bring [threat.toml](../docs/threat.toml) up to the Blue Eel that is live (its last review, 2026-12-24, didn't add these). It has no endpoint entry for `/api/account/deletion` or `/api/account/deletion/changed` (`../blue_eel_manage_worker/src/closing.rs`), the routes that delete an account, and no threat for them: someone else deleting an account, or a false call from outside the account service. The `api` surface's `/*` entry describes a page that sends visitors on to Blue Eel, where the Worker now serves the app. SPK-T11 says levels 1 and 2 wait for the lawyer review, but `../authz/consent.toml` opens level 2 by signed form while the review is pending. Add the missing pieces, correct those lines and set `reviewed`. Found by the blueeel actor ([report](../docs/audits/2026-12-24-blueeel-risk.md), finding 5).
