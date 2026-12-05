---
added: 2026-12-03
unblocks: Cookbook management app sign-in and curation (cookbook/docs/roadmap.md, Management app Phase 2+)
runbook: standards/docs/runbooks/assign-cookbook-manager-role.md
---

## Requirement

Update the bootstrap infra-credentials Auth0 app scopes so Infra Apply can create the cookbook-manage API, manage:cookbook permission, cookbook-manager role and require-mfa-for-managers Post-Login Action, approve the infra-credentials apply run, confirm an MFA factor is enabled on the Free plan, and assign the cookbook-manager role to Jim and his wife in the Auth0 dashboard (never in git).

## Why it can't be automated

Who holds a manager role names people, so it must never be committed to this public repo (decision 0018, item 6). Updating the bootstrap infra-credentials Auth0 app scopes and approving the infra-credentials environment run also require Jim's signed-in admin accounts (decision 0010).

## Runbook

[Assign the cookbook-manager Auth0 role to Jim and his wife](../../standards/docs/runbooks/assign-cookbook-manager-role.md)
