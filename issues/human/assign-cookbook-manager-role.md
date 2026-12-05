---
added: 2026-12-03
unblocks: Cookbook management app sign-in and curation (cookbook/docs/roadmap.md, Management app Phase 2+)
runbook: standards/docs/runbooks/assign-cookbook-manager-role.md
---

## Requirement

Once the fix in [infra/issues/state-write-password-in-credentials-env.md](../../infra/issues/state-write-password-in-credentials-env.md) has landed, run Infra Mint to rotate `TOFU_STATE_WRITE_PASSWORD` so credential applies can write state (Jim's Dec 4 approval failed without it). Update the bootstrap infra-credentials Auth0 app scopes so Infra Apply can create the cookbook-manage API, manage:cookbook permission, cookbook-manager role and require-mfa-for-managers Post-Login Action, approve the infra-credentials apply run, confirm an MFA factor is enabled on the Free plan, and assign the cookbook-manager role to Jim and his wife in the Auth0 dashboard (never in git).

Jim, 2026-12-05: "Add it to human tasks and leave for later." The waiting run is [Infra Apply 47490408399](https://github.com/jimhillr/monorepo/actions/runs/47490408399) (6 Auth0 resources to add, nothing changed or destroyed); if it has expired, re-run Infra Apply on `main`.

## Why it can't be automated

Who holds a manager role names people, so it must never be committed to this public repo (decision 0018, item 6). Updating the bootstrap infra-credentials Auth0 app scopes and approving the infra-credentials environment run also require Jim's signed-in admin accounts (decision 0010).

## Runbook

[Assign the cookbook-manager Auth0 role to Jim and his wife](../../standards/docs/runbooks/assign-cookbook-manager-role.md)
