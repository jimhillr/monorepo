---
kind: todo
priority: priority
tags: [agent-generated]
epic: "secrets / Mint and approve in pane / Phase 0: declare and check"
order: 10
added: 2026-12-12
---

Phase 0 of [secrets decision 0004](../docs/decisions/0004-mint-and-approve-in-pane.md) ([plan section 7](../docs/plans/2026-12-mint-and-approvals-in-pane.md#7-declarations-and-pre-merge-checks-fixes-todays-pain-first)). Fixes the 2026-12-12 pain: mint runs with secret names typed into the `rotate` input, and a read-scope gap that broke every stack's plans.

1. Declare every minted credential in `infra/docs/secrets.toml` (decision 0003's format plus `scopes` and `mint` fields): vendor, permission groups or Auth0 scopes, targets, level, lifetime, rotation. Move `WHERE`, `CF_*_PERMS` and `AUTH0_*_SCOPES` out of `infra/scripts/mint.sh`.
2. Port `mint.sh` to an `infra mint` subcommand of the `infra` admin CLI in Rust (QUAL-404), reading the declarations, with the same pipe-only handling of values and tests for it.
3. Infra Mint mints exactly what the merged commit added, re-scoped or moved (diff of the declarations); drop the free-text `rotate` input. Quarterly rotation stays as today.
4. Add `infra scopes --check` to infra's CI: map each resource type the synthesized stacks read to the permission groups and scopes it needs, and fail a PR whose read credential doesn't declare them.
5. Give each stack its own read credential, so one stack's scope change never breaks another's plans.

A `credential-change` PR under decision 0010. Done when a scope change lands and mints with one approval and no typed input, and a PR with a scope gap fails CI.
