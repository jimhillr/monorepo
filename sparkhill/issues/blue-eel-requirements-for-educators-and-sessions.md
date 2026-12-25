---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-23
---

Grown-up features shipped since 2026-12-20 have no requirement of their own, so their evals are filed under older ones that don't promise them: `educator-journey` and `program-fills-session` (My class, programs) under SPRK-008 (practice links), `guardian-journey` under SPRK-005 (progress on the device), `expert-journey` and `admin-journey` under SPRK-015, `session-progress` (a guardian's timed learner session) under SPRK-017, and `sign-in-asks-auth0-in-full` and `sign-in-reaches-the-login-page` under SPRK-017 (sharing), though nobody could sign in to anything from 2026-12-22 until PR 2000. The admin's flags page, personas and Ask to join have tests (`e2e/personas.spec.ts`, `learner-session.spec.ts`, the Worker's `flags`, `persona` and `asks` tests) with no `@req`. Draft one requirement per promise, in decision 0008's actor order (a grown-up can make an account and sign in, a must; a guardian runs a timed learner session on a shared tablet; an educator sets a program for a learner they may teach; only the admin sets flags and sees as a persona, on sample rows), with the next free SPRK IDs (SPRK-033 or later), and move each eval to the requirement it checks. Schools have [their own to-do](blue-eel-requirements-for-school-accounts.md), and help and support have SPRK-011. Jim approves new requirements. Found by the blueeel actor ([report](../docs/audits/2026-12-23-blueeel-requirements-reality.md)).
