---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-24
---

Read the learners on the sharing page and in a class's progress together, not one at a time. [Pull request 2106](https://github.com/jimhillr/monorepo/pull/2106) did this for the programs and schools pages with `product_db`'s new `Select::any_of`, but two other reads keep the old pattern:

- `/api/grants` ([src/grants.rs](../blue_eel_manage_worker/src/grants.rs)): `held` reads one learner for each share, up to 200, and `waits_for` one for each waiting form, up to 200, on top of a few queries for each learner of their own. An expert with many learners could wait on about 400 queries, one after another. That is under D1's 1,000 a request, but slow.
- A class's progress (`open` in [src/schools/practice.rs](../blue_eel_manage_worker/src/schools/practice.rs)): `progress_of` runs once for each learner, up to 40.

The load eval `api-grants-under-load` in [evals.toml](../evals.toml) signs in as a guardian with 3 learners, so it can't see the first, and no eval opens a class's progress. Read both with `any_of`, give the seed's expert 100 shares in [perf/seed.sql](../blue_eel_manage_worker/perf/seed.sql), and load `/api/grants` as that expert. Do it before `LEARNER_SHARING` goes on for everyone. Under 1 session, $0.
