---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Blue Eel learner rights / Phase 3: guardian-approved grants"
order: 30
added: 2026-12-13
---

Build phase 3 of the [learner rights plan](../docs/plans/2026-12-guardian-learner-expert-rights.md), [decision 0006](../docs/decisions/0006-guardian-learner-expert-rights.md) item 5: grants of kind expert or educator with scopes `progress`, `drawings` and `programs`; requests from a guardian typing an email, a grantee's request link, or Blue Eel's Share panel during a guardian's learner session (decision 0005's tick box becomes a request, and its device key and `Authorization: Learner` calls are replaced by the guardian's session token and the learner's ID, so no route is keyed to a device); approve, decline, 14-day request expiry, renew, expiry (90 days expert, 31 July educator, never past 12 months), revoke by guardian, grantee or the admin removing an expert, deleting grant-only data in the same batch; the consent level check against `consent.toml`; and a history row each time a grantee opens a learner. Then a one-line `needs-human` PR may set `LEARNER_SHARING` on, citing the legal review. Needs [phase 2](blue-eel-rights-2-data-rights.md).
