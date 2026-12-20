---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Blue Eel learner rights / Phase 3: guardian-approved grants"
order: 30
added: 2026-12-13
---

Build phase 3 of the [learner rights plan](../docs/plans/2026-12-guardian-learner-expert-rights.md), [decision 0006](../docs/decisions/0006-guardian-learner-expert-rights.md) item 5: grants of kind expert or educator with scopes `progress`, `drawings` and `programs`; requests from a guardian typing an email, a grantee's request link, or Blue Eel's Share panel during a guardian's learner session (decision 0005's tick box becomes a request, and its device key and `Authorization: Learner` calls are replaced by the guardian's session token and the learner's ID, so no route is keyed to a device); approve, decline, 14-day request expiry, renew, expiry (90 days expert, 31 July educator, never past 12 months), revoke by guardian, grantee or the admin removing an expert, deleting grant-only data in the same batch; the consent level check against `consent.toml`; and a history row each time a grantee opens a learner. Ship `LEARNER_SHARING` as a per-user flag that Blue Eel's experts (and the admin) can turn on for the families they work with ([auth_sdk decision 0007](../../auth_sdk/docs/decisions/0007-per-user-flags-and-personas.md); Jim, 2026-12-20: "Lets not put a hard block on lawyers but rather put things behind feature flags that experts can enable"). The lawyer review (HUM-EQXE) informs when it goes on for everyone; it does not block the build or an expert turning it on. Until per-user flags reach Blue Eel ([flags-personas-4-blue-eel](flags-personas-4-blue-eel.md)), keep the switch off. Needs [phase 2](blue-eel-rights-2-data-rights.md). Build the guardian's request and approval pages in Blue Eel's guardian mode ([decision 0006](../docs/decisions/0006-guardian-learner-expert-rights.md) item 13, `blue_eel/src/guardian_mode.rs`), not the management app.
