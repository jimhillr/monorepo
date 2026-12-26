---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-24
---

Check whether any guardian or teacher was locked out before the year of birth was asked only once (decision 0006 item 2, amended 2026-12-24). Until then, a year that read as under 18, typed while adding a second role, blocked the whole account, and that change unblocks nobody. No agent can query the live database (no standing Cloudflare token, [risk decision 0003](../../risk/docs/decisions/0003-just-in-time-zero-trust-access.md)), so have the hourly sweep count them and give only the number, and read it there. The count: `SELECT count(*) FROM blue_eel_adults a WHERE a.blocked = 1 AND EXISTS (SELECT 1 FROM blue_eel_learner_history h WHERE h.actor = a.sub AND h.event = 'adult_confirmed')`. If it is 0, delete this file. If not, Jim decides: a migration that gives those accounts back the roles their history confirms, or one that only lets them see, save, pause and delete the learners they already look after, which is safer if one of them really is a child.
