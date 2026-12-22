---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Blue Eel learner rights / Phase 3: guardian-approved grants"
order: 33
added: 2026-12-22
---

Give Blue Eel's signed consent forms their own data key, and a way to open one for an audit. Today [`blue_eel_manage_worker/src/grants/forms.rs`](../blue_eel_manage_worker/src/grants/forms.rs) seals each form's one-use AES-256-GCM key with X-Wing to Blue Eel's authz recipient ([`authz/recipient.pub`](../authz/recipient.pub)), the only post-quantum public key Blue Eel has. That keeps the private half out of the Worker (only `SPARKHILL_AUTHZ_OPEN_KEY` in the deploy environment opens a form), and a form's key is prefixed so it never reads as a grant's subject, but one key now serves two purposes, against [risk's own to-do](../../risk/issues/encrypt-user-fields-with-our-key.md) of one data key per product.

Build: a data-key kind in `infra` Infra Mint (like `authz-key`: X-Wing key pair, the opening key one secret, the public recipient committed by PR), declare `sparkhill-data-key` in `infra/docs/secrets.toml` with its rotation and runbook, commit its recipient at `sparkhill/authz/data.pub`, seal new forms to it, and reseal the forms kept so far in one run. Add a Jim-only `chores` (or `infra`) command that opens one form by its grant ID with the opening key, inside the deploy environment, for when a consent is questioned; the opening is written to the learner's history. Done: the risk decision for product data keys names Blue Eel's forms, the cryptography inventory lists the key, and `forms.rs` seals to `data.pub`.
