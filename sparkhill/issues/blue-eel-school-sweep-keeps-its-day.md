---
kind: fix
priority: priority
tags: [agent-generated]
added: 2026-12-26
---

Delete every class whose 31 August has come on that day, not five classes a day. Every class ends on the same date, and the sweep runs once a day at 03:00 UTC with `CLASSES_PER_RUN = 5` ([schools.rs](../blue_eel_manage_worker/src/schools.rs), `sweep`), so with 100 classes the last children go on 19 September, though the [school notice](../docs/privacy/school-notice.toml), the privacy page and SPRK-034 in [requirements.md](../docs/requirements.md) tell families 31 August. The limit is there to keep a run inside D1's 1,000 queries per invocation. Nothing is late today: the `school_accounts` flag is on only for teachers the admin picks, and no class reaches its first 31 August before 2027. Done when: a test with more classes than one run handles shows them all gone on 31 August (for example, the hourly cron carries on with the school step until none is due), within the daily row budget and the per-invocation limit, and an eval under SPRK-034 reads that test. Do it before the flag goes on for everyone.
