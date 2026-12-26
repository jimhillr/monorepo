---
id: HUM-NQ5H
project: secrets
added: 2026-11-28
unblocks: recovering any account after a lost phone or a lockout (reliability decision 0003)
runbook: standards/docs/runbooks/account-recovery-codes.md
---

## Requirement

Save the 2FA recovery codes, or register a second passkey or MFA device, for every account in [secrets/docs/vault/](../../secrets/docs/vault/README.md) (one file per account: the three GitHub accounts, GitLab, Cloudflare, Auth0, PostHog, Squarespace, AWS until the domains move, Porkbun once they do, Stripe and your email). Keep each in Bitwarden as `jimhillr recovery: <account>` and on one paper sheet at home, with Bitwarden's own master password and recovery code on the paper only. Then tell a thread which accounts you did (never the codes) so it sets each file's `last_rotated` date. Losing one of these accounts is the worst disaster in reliability decision 0003, and no backup can bring it back.

## Why it can't be automated

Recovery codes are shown only to the signed-in account owner, and must be kept somewhere no agent, workflow or vendor account can reach, or they don't survive losing that account.

## Runbook

[Save the account recovery codes offline](../../standards/docs/runbooks/account-recovery-codes.md)
