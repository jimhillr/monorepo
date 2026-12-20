---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Flags and personas / Phase 4: Blue Eel"
order: 40
added: 2026-12-14
---

Adopt [auth_sdk decision 0007](../../auth_sdk/docs/decisions/0007-per-user-flags-and-personas.md) in Blue Eel first. Declare Blue Eel's flags for adults (the per-learner modes stay setup links, [decision 0004](../docs/decisions/0004-learner-setup-links.md)) and its personas: guardian, learner, domain expert and educator, each on a sample family (a sample guardian and sample learners with no real progress or drawings) loaded as `sample` rows. The learner persona is a timed learner session on a sample learner with guardian features off ([decision 0006](../docs/decisions/0006-guardian-learner-expert-rights.md) item 4), and stopping the persona ends it. Persona switching is unavailable inside any real learner session, and no persona can give or change consent, grants or the consent file. Add the Flags and Personas pages to the management app, the switcher and banner to the learner app, a persona test for each (phase 3; the guardian's is `blue_eel/e2e/guardian-worker.spec.ts`, which already runs against the real Worker and only needs to sign in as the persona and carry the `@persona:guardian` tag), and tests that a persona session can't read or write any real learner row. Update both threat models and user guides. Needs auth_sdk phases 1 to 3.
