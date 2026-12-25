---
kind: todo
priority: backlog
tags: [agent-generated]
epic: Self-serve deletion (risk 0004)
order: 37
added: 2026-12-24
---

Delete a tester's sample rows too when they delete only what Blue Eel keeps (`rights::delete_account` in [rights.rs](../blue_eel_manage_worker/src/guardians/rights.rs)). Erasing the whole account already does it (`persona::sample::erase`, called from [closing.rs](../blue_eel_manage_worker/src/closing.rs)), but this route's database is pinned to the real rows, so it can't reach the sample ones. Give it the sample view as well, and test it beside `erasing_an_account_takes_what_it_left_as_a_persona` in [persona/tests.rs](../blue_eel_manage_worker/src/persona/tests.rs). Under 1 session, $0.
