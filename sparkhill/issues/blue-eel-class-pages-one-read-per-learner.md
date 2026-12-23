---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-23
---

Read a teacher's learners in one query, not one at a time. The load evals (2026-12-23) found `/api/programs` slow, because its `page` in [src/programs.rs](../blue_eel_manage_worker/src/programs.rs) reads each learner, their set program and that program in 3 queries, one after another. With one class of 25 it takes about 180 ms alone in the lab and queues for seconds at 20 requests a second. `/api/schools` ([src/schools.rs](../blue_eel_manage_worker/src/schools.rs)) does the same with 1 query a learner. D1 allows [1,000 queries a request](https://developers.cloudflare.com/d1/platform/limits/) on our plan, so by that count the programs page would stop opening for a teacher with about 330 learners, and the schools page at about 1,000, while the limits in `src/schools/wire.rs` allow 2,400 (3 schools of 20 classes of 40). Read them by class (an `IN` list or a join through `product_db`), then raise `api-programs-under-load` and `api-schools-under-load` in [evals.toml](../evals.toml) to 20 requests a second. Do it before `school_accounts` goes on for everyone. About 1 session, $0.
