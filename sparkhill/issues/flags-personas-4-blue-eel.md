---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Flags and personas / Phase 4: Blue Eel"
order: 40
added: 2026-12-14
---

Finish adopting [auth_sdk decision 0007](../../auth_sdk/docs/decisions/0007-per-user-flags-and-personas.md) in Blue Eel: its personas. The flags half is built (2026-12-22): [`authz/flags.toml`](../authz/flags.toml) declares `learner_sharing`, the API Worker answers `/api/flags` and `GET /v1/flags` and opens `/api/grants` for anyone the flag is on for ([`src/flags.rs`](../blue_eel_manage_worker/src/flags.rs)), and the admin's Flags page is at `/flags`. Per-learner modes stay setup links ([decision 0004](../docs/decisions/0004-learner-setup-links.md)).

Left to do:

1. Declare Blue Eel's personas in `authz/personas.toml`: guardian, learner, domain expert and educator, each on a sample family (a sample guardian and sample learners with no real progress or drawings) loaded as `sample` rows. Every table a persona can reach gets the `sample` column, and every query on it filters on `flags::SAMPLE_COLUMN` (one migration; take the next free number).
2. The learner persona is a timed learner session on a sample learner with guardian features off ([decision 0006](../docs/decisions/0006-guardian-learner-expert-rights.md) item 4), and stopping the persona ends it. Persona switching is unavailable inside any real learner session, and no persona can give or change consent, grants or the consent file.
3. Answer `/api/personas` in the Worker (`server::handle_personas`) and the persona in `/api/me` (`server::active_persona`); add the Personas page next to Flags, the switcher in the account menu and `design_system_dioxus::PersonaBanner` on every page while one is on, with `x-jimhillr-synthetic: 1` on telemetry.
4. A persona test for each, tagged `@persona:<key>` (PER-006; the guardian's is `blue_eel/e2e/guardian-worker.spec.ts`, which already runs against the real Worker and only needs to sign in as the persona), and tests that a persona session can't read or write any real learner row.
5. Update both threat models and user guides.
