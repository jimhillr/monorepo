# Make main deny by default on GitHub

- **Kind:** one-time, then the `github-gate-bypass` settings check every 90 days
- **Status:** done 2026-12-09 (Main and Main history applied at 03:45 UTC, Default deleted at 04:18 UTC)
- **Time:** about 10 minutes, desktop browser
- **Cost:** $0
- **Design:** [infra decision 0002](../../../infra/docs/decisions/0002-deny-by-default-main.md), [forge decision 0007](../decisions/0007-gate-pushes-to-both-forges.md) (the gate is main's only writer)

## What it's for

Main on GitHub takes a change only from a door in code: today only the `jimhillr-gate` App, which lands every change. The `Main` ruleset restricts updates to that door, `Main history` blocks force pushes and deletion for everyone, and `CI` requires the `CI result` check with the same door. All three are in [infra/src/stacks/github.rs](../../../infra/src/stacks/github.rs), and the doors are the `DOORS` list in [infra/src/guard.rs](../../../infra/src/guard.rs).

## Why a person

Every change to the `github` stack is a credential change, so its apply waits for Jim's approval in `infra-credentials` (standards decision 0010). The hand-made `Default` ruleset can't be managed in IaC (provider 6.13.0 can't express its `require_extra_approval_for_unattributed_changes` rule), so only Jim can delete it, and IaC never deletes anything.

## Before you start

- The PR that adds `Main` and `Main history` has landed on main.
- The `jimhillr-gate` App's ID is 5981137 (step 1 checks it).

## Steps

1. GitHub > your avatar > **Settings > Developer settings > GitHub Apps > jimhillr-gate**: check the **App ID** is **5981137**. If it isn't, stop and tell the thread: the apply would lock the gate out.
2. GitHub > `jimhillr/monorepo` > **Actions > Infra apply**: open the run waiting for the landed PR's commit. Check the plan creates `github_repository_ruleset.main` and `github_repository_ruleset.main_history`, and that each bypass list in it is either the `jimhillr-gate` App (Integration 5981137, always) or empty. Then **Review deployments > infra-credentials > Approve and deploy**.
3. Wait for the next landing (the gate lands about every 5 minutes while PRs are approved). Check it appears on main.
4. **Settings > Rules > Rulesets > Default > Delete ruleset**. Only after step 3: until then `Default` is harmless, because the gate already bypasses it.

## Where secrets go

Nowhere. This changes settings only.

## Verify

- **Settings > Rules > Rulesets** lists `Main`, `Main history` and `CI`, and no `Default`.
- `Main` and `CI` each list only the `jimhillr-gate` App under **Bypass list**; `Main history` lists nobody.
- On an approved open PR, the merge button says the branch is protected and can't be merged.
- The gate's next landing reaches main.

## Undo

Break-glass only (the DR plan): edit or disable a ruleset under **Settings > Rules > Rulesets**. The next infra apply puts the code's version back, so follow up with a PR. To bring back the old `Default` ruleset by hand, it had: target main, pull request required (1 approval, code owner review, conversation resolution, squash only), signed commits, no force pushes, no deletion, and the `jimhillr-gate` App on its bypass list.
