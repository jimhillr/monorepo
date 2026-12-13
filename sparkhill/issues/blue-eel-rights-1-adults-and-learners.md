---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Blue Eel learner rights / Phase 1: adults and learners"
order: 10
added: 2026-12-13
---

Build phase 1 of the [learner rights plan](../docs/plans/2026-12-guardian-learner-expert-rights.md) for [decision 0006](../docs/decisions/0006-guardian-learner-expert-rights.md) items 1 to 4, 6 and 9, all behind a `guardian-sign-up` mode that stays off: the neutral adult confirmation for every adult role (only "adult confirmed" and the time kept), guardian accounts gated on the verified-email claim, learner profiles a guardian owns (any number per guardian, a second guardian by invite), device pairing by QR that also claims a decision 0005 device key, `sparkhill/authz/consent.toml` and `sparkhill/docs/privacy/learner-notice.toml` with a test that the notice names every stored field, the `learner` relations in `sparkhill/authz/schema.zed`, the country check against `consent.toml`, and the append-only `blue_eel_learner_history` table. Update `sparkhill/docs/threat.toml` and the user guide. Replaces the parents-and-learners issue of the "Blue Eel accounts and roles" epic.
