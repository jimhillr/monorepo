---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Flags and personas / Phase 4: Blue Eel"
order: 41
added: 2026-12-23
---

Blue Eel's personas are built ([auth_sdk decision 0007](../../auth_sdk/docs/decisions/0007-per-user-flags-and-personas.md), [`src/persona.rs`](../blue_eel_manage_worker/src/persona.rs), threat SPK-T29). Their tests, one tagged `@persona:<key>` per persona (PER-006), run the routes natively on SQLite with the D1 statements ([`src/persona/tests.rs`](../blue_eel_manage_worker/src/persona/tests.rs)). Left to do:

1. Run each persona against the real Worker under `wrangler dev`: in `tests/e2e.rs` with `as_persona` from `auth_sdk_token_check`'s `test-identities` feature, and have `blue_eel/e2e/guardian-worker.spec.ts` sign in as the guardian persona (the Playwright fixture), checking the banner, **Stop**, and that no real learner shows.
2. Give the domain expert and educator personas something to look at: a few sample notes and tracings, and a sample class, loaded with the sample family in [`src/persona/sample.rs`](../blue_eel_manage_worker/src/persona/sample.rs).
