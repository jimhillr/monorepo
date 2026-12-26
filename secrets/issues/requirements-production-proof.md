---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Evals roadmap / Phase 2: Cover every project"
order: 20
added: 2026-12-26
blocked_by: [evals/issues/production-evidence-without-a-deploy.md]
---

Keep and prove every promise in secrets' [requirements](../docs/requirements.md). Only SECR-001 and SECR-009 have production evals, run after each deploy of `service`. EVL-004 warns about the other five musts: SECR-002, 003, 006, 007 and 008.

**Not kept yet**, each with its own to-do:

- **SECR-003:** every Claude thread still gets in with the shared `AGENT_KEY`. It goes in [zero-trust phase 2](../docs/issues/zero-trust-phase-2-migrate-claude-to-zero-trust.md).
- **SECR-007 and SECR-008:** `/mint` for gitlab.com hands out the GitLab account's own token, which can write and lasts until 2027-02-28 ([relay-only-github-writes](relay-only-github-writes.md)).
- **SECR-012:** the record is only a log line kept a few days ([mint-in-pane-1-change-log](mint-in-pane-1-change-log.md)).
- **SECR-013:** nobody has answered the three settings checks, so it reads at risk. The GitLab one asks for a 30-day token, which the live one isn't ([gitlab-agt-token-expiry-recorded](gitlab-agt-token-expiry-recorded.md)), and `rotate-github-agt-app-key` leaves out the App's Workflows write ([settings-checks-match-declared-scopes](settings-checks-match-declared-scopes.md) is the place to fix it).

**Kept as far as we can tell, but not proven.** What would prove each, as daily checks on our job runner, once the to-do this waits for lands:

- **SECR-002:** the check for missing sign-in settings is in `read_access_policy` (`service/src/glue_sessions.rs`), which no test covers. Move it into `src/access.rs` and test it first; production proof is a start-up report that names each setting as set or missing, never its value.
- **SECR-005:** add `docs/cost.toml` ([service-evals-threat-cost](../docs/issues/service-evals-threat-cost.md)), then a `cost` eval.
- **SECR-006:** the weekly secret scan of the whole history, reported as a result. The log test reads only `glue.rs` and `glue_sessions.rs`; make it read every `glue*.rs`. State is guarded by infra (IAC-002).
- **SECR-007:** ask for a GitHub token and check that its expiry is at most an hour away.
- **SECR-008:** [relay-eval](relay-eval.md), run daily with a sign-in that may only do this, and a push with the minted token that must be refused.
- **SECR-010:** the revoke test checks that a sign-in is marked ended; also check that its tokens then fail.

SECR-001 and SECR-009 go stale too: a verdict is met only on a result under 2 days old (`fresh_days` in [verdicts.toml](../../evals/verdicts.toml)), and `service` can go days without a deploy. Run them daily as well. Part of the [evals roadmap](../../evals/docs/roadmap.md).
