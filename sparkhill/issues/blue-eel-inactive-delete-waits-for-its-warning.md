---
kind: fix
priority: backlog
tags: [agent-generated]
added: 2026-12-24
---

Make the 24-month inactivity delete match what the learner notice promises. (1) The notice says a warning is emailed at 21 months, with no condition, but `accounts` in `../blue_eel_manage_worker/src/retention.rs` deletes at 24 months without checking that a warning went out: `warned_at` is set when the mail is queued, and while `GUARDIAN_MAIL` is off queued mail is dropped after 7 days. Delete only when a warning was really sent at least 3 months before, and keep the account otherwise. (2) The notice says the clock is signing in to Blue Eel, but `retention::seen` runs only from `/api/guardian` (`../blue_eel_manage_worker/src/guardians/route.rs`). A sign-in that opens only `/api/me`, a learner session, sharing or programs isn't counted. Record it where the account is read after every sign-in (`/api/me`), for real accounts only, never a persona. Done when tests cover: no warning sent means no delete, and a sign-in that never opens My learners restarts the clock. The first delete can't come before about December 2028, so nobody is affected yet. [The data rights requirement](blue-eel-requirements-for-guardian-data-rights.md) should then say the same. Found by the blueeel actor ([report](../docs/audits/2026-12-24-blueeel-risk.md), finding 2).
