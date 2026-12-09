---
kind: todo
priority: priority
added: 2026-11-29
runbook: forge/docs/runbooks/github-gate-ruleset.md
---

# Make GitHub main deny by default, then delete the Default ruleset

- Owner: Jim
- Needs first: the PR that adds the `Main` and `Main history` rulesets to `infra/src/stacks/github.rs` ([infra decision 0002](../../../../infra/docs/decisions/0002-deny-by-default-main.md)) has landed
- Unblocks: only the gate can write GitHub main; the merge button and auto-merge fail for everyone else (forge decision 0007)

## Requirement

- Check the `jimhillr-gate` App's ID is 5981137, the one door in `DOORS`.
- Approve the `Infra apply` run that creates `Main` (restrict updates, the gate App as its only door) and `Main history` (no force pushes or deletion, no doors). It's a credential change (decision 0010).
- After the gate lands one change through `Main`, delete the hand-made `Default` ruleset.

## Why it can't be automated

The apply waits for Jim's second approval in `infra-credentials`, which agents never give. `Default` can't be in IaC (provider 6.13.0 can't express its `require_extra_approval_for_unattributed_changes` rule), and IaC never deletes, so only Jim can remove it.

## Runbook

[github-gate-ruleset.md](../../runbooks/github-gate-ruleset.md)
