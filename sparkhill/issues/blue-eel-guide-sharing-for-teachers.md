---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-24
---

Fill the gaps in the sharing section of [Using Blue Eel](../docs/user/blue-eel.md#how-to-share-a-learners-practice-with-an-expert) before `learner_sharing` goes on for everyone. A teacher finds shared learners on **My class**, not **Learners shared with me**. A guardian must tick programs, not only progress, for a teacher to set a program. A learner can have at most 5 shares (`MAX_GRANTS` in [grants/wire.rs](../blue_eel_manage_worker/src/grants/wire.rs)). During a session a guardian has no Practice settings in the left bar ([actor.rs](../blue_eel/src/actor.rs)), so "Share with an expert in Practice settings" can't be followed: give a way there or drop the step. Say in "How to set up a learner from a link", here and in [experts.md](../docs/user/experts.md), that a setup link is for a name typed on the tablet and can't be saved for a learner a guardian added ([setup.rs](../blue_eel/src/setup.rs) `known_learners`). Found by the blueeel actor ([report](../docs/audits/2026-12-24-blueeel-user-docs.md)).
