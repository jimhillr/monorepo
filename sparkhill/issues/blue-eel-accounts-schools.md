---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Blue Eel accounts and roles"
order: 30
added: 2026-12-08
---

Educators acting for a school create learners for a class with the school's consent, as [sparkhill decision 0002](../docs/decisions/0002-blue-eel-accounts-and-roles.md) item 6 says: the `school` definition and who may act for one, `learner#school`, the school consent wording and the plain "what we share" list the educator agrees to and sends home (item 11), guardians claiming a school learner with a code, and school data used only for that class's tracing work. Follow [decision 0006](../docs/decisions/0006-guardian-learner-expert-rights.md) item 10: progress and programs only, never drawings, school learners deleted by 31 August after their class ends unless claimed, behind a per-user flag that Blue Eel's experts can turn on (Jim, 2026-12-20: no hard block on the lawyer review), and the [legal review](../../issues/human/review-blue-eel-guardian-consent-with-a-lawyer.md) informs when it goes on for everyone: school authorization (not codified in the 2025 COPPA amendments), FERPA and state student privacy laws. Phase 6 of the [learner rights plan](../docs/plans/2026-12-guardian-learner-expert-rights.md). Builds on phase 5's programs and My class (`blue_eel_manage_worker/src/programs.rs`, `blue_eel/src/components/my_class.rs`). A guardian claims a school learner through an invitation on `/join` ([decision 0008](../docs/decisions/0008-journeys-by-actor.md) item 8).
