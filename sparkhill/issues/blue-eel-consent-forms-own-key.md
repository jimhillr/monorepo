---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Blue Eel learner rights / Phase 3: guardian-approved grants"
order: 33
added: 2026-12-22
---

Give Blue Eel's signed consent forms their own data key, and a way to open one for an audit. Today [`blue_eel_manage_worker/src/grants/forms.rs`](../blue_eel_manage_worker/src/grants/forms.rs) seals each form's one-use AES-256-GCM key with X-Wing to Blue Eel's authz recipient ([`authz/recipient.pub`](../authz/recipient.pub)), the only post-quantum public key Blue Eel has. That keeps the private half out of the Worker (only `SPARKHILL_AUTHZ_OPEN_KEY` in the deploy environment opens a form), and a form's key is prefixed so it never reads as a grant's subject, but one key now serves two purposes, against [risk's own to-do](../../risk/issues/encrypt-user-fields-with-our-key.md) of one data key per product.

Done so far: Infra Mint's `data-key` kind and the `sparkhill-data-key` declaration (`SPARKHILL_DATA_OPEN_KEY`, made for the product `sparkhill/data`, [runbook](../../standards/docs/runbooks/data-keys.md)), listed in `standards/docs/secret-rotation.md` and `standards/docs/threat.toml`.

Left: once Infra Mint has made the key, commit the recipient from its run summary at `sparkhill/authz/data.pub`, seal new forms to it in `forms.rs` (keeping which key sealed each row, so a form sealed to the authz recipient still opens), and reseal the forms kept so far in one run inside the deploy environment (open with `SPARKHILL_AUTHZ_OPEN_KEY`, seal to `data.pub`). Add a Jim-only `chores` (or `infra`) command that opens one form by its grant ID with `SPARKHILL_DATA_OPEN_KEY`, inside the deploy environment, for when a consent is questioned; the opening is written to the learner's history. Done: the risk decision for product data keys names Blue Eel's forms, and `forms.rs` seals to `data.pub`.
