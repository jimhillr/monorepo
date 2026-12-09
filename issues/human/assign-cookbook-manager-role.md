---
id: HUM-624Z
added: 2026-12-03
unblocks: Cookbook management app sign-in and curation (cookbook/docs/roadmap.md, Management app Phase 2+)
runbook: standards/docs/runbooks/assign-cookbook-manager-role.md
---

## Requirement

Confirm a free MFA factor (One-time Password or WebAuthn) is enabled on the Auth0 Free plan, and assign the cookbook-manager role to Jim and his wife in the Auth0 dashboard (never in git). These are steps 5 and 6 of the runbook.

Steps 1 to 4 are done (checked 2026-12-08): Infra Mint wrote `TOFU_STATE_WRITE_PASSWORD` to both `infra` and `infra-credentials` ([run 47698320329](https://github.com/jimhillr/monorepo/actions/runs/47698320329)), Infra Mint refreshed `infra-read` ([run 47851995766](https://github.com/jimhillr/monorepo/actions/runs/47851995766)), and [Infra Apply 47712012028](https://github.com/jimhillr/monorepo/actions/runs/47712012028) created the 6 Auth0 resources (cookbook-manage API, manage:cookbook permission, cookbook-manager role and require-mfa-for-managers Post-Login Action) on 2026-12-06. The latest Auth0 plan shows no changes.

## Why it can't be automated

Who holds a manager role names people, so it must never be committed to this public repo (decision 0018, item 6). The tenant MFA factors are set in the dashboard by Jim's signed-in admin account.

## Runbook

[Assign the cookbook-manager Auth0 role to Jim and his wife](../../standards/docs/runbooks/assign-cookbook-manager-role.md)
