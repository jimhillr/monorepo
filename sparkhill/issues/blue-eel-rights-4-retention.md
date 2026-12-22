---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Blue Eel learner rights / Phase 4: retention and notices"
order: 40
added: 2026-12-13
---

Build phase 4 of the [learner rights plan](../docs/plans/2026-12-guardian-learner-expert-rights.md), [decision 0006](../docs/decisions/0006-guardian-learner-expert-rights.md) item 8: a daily cron declared in `sparkhill/blue_eel_manage_worker/wrangler.toml` that deletes drawings past 12 months, unanswered requests past 14 days, expired grants' shared data, inactive guardians' learners at 24 months and history past 3 years (the history's delete trigger already allows rows older than that), expired invite codes in `blue_eel_learner_codes`, within the `product_db` row budget; and guardian emails (grant requests, a second guardian's notice of every grant and delete, 14 days before expiry, the 21-month warning) through the sender Jim picks (plan question 2). Add the cron to `chores schedules` if it doesn't find Worker crons already. Phase 3 (grants, their pages and the signed consent form) is built; delete expired grants' signed forms (`blue_eel_consent_forms`) with them.
