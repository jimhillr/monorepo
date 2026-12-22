---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Blue Eel learner rights / Phase 3: guardian-approved grants"
order: 33
added: 2026-12-22
---

Keep Blue Eel's signed consent forms unsealed in D1, like the rest of Blue Eel's data, and give each a plain record that survives losing the form ([secrets decision 0005](../../secrets/docs/decisions/0005-own-keys-only-where-needed.md) items 2 and 6; Jim, 2026-12-22). Today [`blue_eel_manage_worker/src/grants/forms.rs`](../blue_eel_manage_worker/src/grants/forms.rs) seals each form's one-use AES-256-GCM key with X-Wing to Blue Eel's authz recipient, so losing `SPARKHILL_AUTHZ_OPEN_KEY` (which is otherwise rebuildable) would lose every form. No form is kept yet (`LEARNER_SHARING` is off).

1. Store the form as plain bytes in `blue_eel_consent_forms` (a new column replacing `sealed_key` and `sealed_form`, by migration), and drop the sealing from `forms.rs`; the row's existing plain columns (form id, learner, guardian, grantee, method, confirmed-at, type, size, SHA-256) stay.
2. Add the version of the consent form's wording to the row, and put the same columns, with the SHA-256, on the "consent confirmed" history event, so proof that a form was signed outlives the form and its row.
3. Remove the `sparkhill-data-key` declaration from [infra/docs/secrets.toml](../../infra/docs/secrets.toml) and its rows in `standards/docs/secret-rotation.md` and `docs/threat.toml`, and delete `SPARKHILL_DATA_OPEN_KEY` if Infra Mint already made it. Update the forms threat in [docs/threat.toml](../docs/threat.toml): a leaked database or Worker now reads forms, as it reads learners.

Done: forms kept plain with their wording version, the history event carries the record, tests in `src/grants/forms.rs` cover both, and no data key is declared for sparkhill.
