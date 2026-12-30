---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-30
---

Drop the `blocked` column from `blue_eel_adults`. Since 2026-12-30 someone under 18 is turned away and gets no row ([decision 0006](../docs/decisions/0006-guardian-learner-expert-rights.md) item 2), so it is always 0. Add a migration that drops it, and remove `AdultRow.blocked` and the checks of it in `sessions.rs`, `grants.rs`, `grants/rules.rs`, `retention.rs`, `account.rs`, `programs.rs` and `schools` in the [API Worker](../blue_eel_manage_worker/src/guardians/tables.rs), and its line in the [learner notice](../docs/privacy/learner-notice.toml) if one names it. Do it after the change that removes schools lands, because both touch the same files, and deploy the code that no longer reads the column before the migration runs.
