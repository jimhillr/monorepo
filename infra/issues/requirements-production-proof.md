---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Evals roadmap / Phase 2: Cover every project"
order: 20
added: 2026-12-26
blocked_by: [evals/issues/production-evidence-without-a-deploy.md]
---

Keep and prove every promise in infra's [requirements](../docs/requirements.md). infra deploys nothing, so it stays red until the daily check this waits for runs. INFR-004 and INFR-005 are ready for it: their `observe` evals passed by hand on 2026-12-26. EVL-004 warns about the other four musts: INFR-001, 002, 003 and 006.

**Not kept yet**, each with its own to-do:

- **INFR-007:** a hand edit of a merge setting or an Auth0 connection's options isn't seen ([see-hand-edits-the-read-credentials-cant](see-hand-edits-the-read-credentials-cant.md)).
- **INFR-009:** most projects still deploy with one shared Cloudflare token ([deploy-token-activate](../../iam/issues/deploy-token-activate.md), [deploy-token-retire-shared](../../iam/issues/deploy-token-retire-shared.md)). infra's own workflows build its code while its keys are set until [PR 2270](https://github.com/jimhillr/monorepo/pull/2270) lands, and the drift workflow does until [it moves](../../operate/issues/jobs-infra-drift.md).
- **INFR-010:** an old plan waiting for approval blocks every newer one ([deploy phase 3](../../deploy/docs/issues/deploy-phase-3-tofu-dispatch.md)), and one broken mint can stop every plan ([mint-scope-deadlock](mint-scope-deadlock.md)).

**Kept as far as we can tell, but not proven.** Most of these can share the OpenTofu step that the [drift move](../../operate/issues/jobs-infra-drift.md) puts on our job runner, which reads the live settings and the state and can write neither:

- **INFR-001:** fail when anything the code marks as holding data is gone from the live settings.
- **INFR-002:** run the IAC-002 rule on each stack's real state, not only on plans.
- **INFR-003:** check that the live `infra-credentials` environment still waits for Jim and runs only from `main` (`scripts/env-gate.sh` does this inside an apply), and that he approved the newest credential apply. That script and the check that the applied plan is the one he saw are tested only in shell, which no eval reads: port them to Rust with the workflows.
- **INFR-004:** the live evals show the walls we know of. That no other exists is in the [public surfaces report](../../operate/issues/jobs-public-surfaces.md), which names an Access application made by hand.
- **INFR-005:** the evals cover the redirect. Add a check that TLS 1.1 is refused, and a unit test of `TLS_SETTINGS` in `src/stacks/zones.rs`, which has none. A site added to `zones()` needs its own eval.
- **INFR-006:** compare each Auth0 app's live return addresses with the code.
- **INFR-008:** Cloudflare's own usage charges for the month, from the billing check.
- **INFR-009:** list each live token's permissions and compare them with `docs/secrets.toml`.
- **INFR-010:** a full plan of `main` that finds nothing to change means everything that landed is live.

**INFR-007 can't stay green on a weekly check:** a result counts for 2 days (`fresh_days` in [verdicts.toml](../../evals/verdicts.toml)). Run drift daily, after pricing the extra Container time, or let an eval say how long its result lasts.

Part of the [evals roadmap](../../evals/docs/roadmap.md).
