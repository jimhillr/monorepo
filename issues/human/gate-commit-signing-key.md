---
id: HUM-ZZFW
added: 2026-12-24
unblocks: "Verified badges on the merge gate's commits (forge/issues/gate-signing-turn-on.md)"
runbook: standards/docs/runbooks/gate-commit-signing.md
---

## Requirement

Confirm `jimhillr-gate@jimhillr.com` on Jim's GitHub account and add the merge gate's public key there as a signing key ([forge decision 0022](../../forge/docs/decisions/0022-gate-signs-with-one-ssh-key.md)).

## Why it can't be automated

Only an account's owner can add an email or a key to it, and the confirmation links go to Jim's inbox, which agents never read.

## Runbook

[Let both forges verify the gate's commits](../../standards/docs/runbooks/gate-commit-signing.md)
