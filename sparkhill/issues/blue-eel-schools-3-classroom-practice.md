---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Blue Eel accounts and roles"
order: 32
added: 2026-12-23
---

Let school learners practice on a classroom tablet and let their educator see their progress (rights phase 6, third part; [decision 0006](../docs/decisions/0006-guardian-learner-expert-rights.md) item 10: "School learners can have only progress and programs, never drawings shared"). Today a learner session starts only for a guardian's own learner ([`sessions.rs`](../blue_eel_manage_worker/src/sessions.rs)), so a school learner can be added and given a program but can't practice with it. Build: an educator signs in on the tablet and starts a timed session for a learner in their class (decision 0002 item 4: the learner taps their picture; a three-picture code if the educator turns it on), the class's progress (letters and words, tries and passes, when) kept only while the school's link lasts and shown to the educator, never drawings, and a new [`school-notice.toml`](../docs/privacy/school-notice.toml) version whose `[home]` list names the progress before any is kept (decision 0002 item 11: a new kind of shared data means a new list and a new agreement). Behind the `school_accounts` flag.
