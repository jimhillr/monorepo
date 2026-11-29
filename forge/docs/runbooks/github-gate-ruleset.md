# Let only the gate App land changes on GitHub main

- **Kind:** one-time, then the `github-gate-bypass` settings check every 90 days
- **Status:** open ([task](../issues/human/github-gate-ruleset.md))
- **Time:** about 5 minutes, desktop browser
- **Cost:** $0
- **Design:** forge decision 0005 (MR !56, plan section 2.1), [decision 0001](../decisions/0001-provider-agnostic-processes.md) point 2 and "Work comes from every host, main has one writer"

## What it's for

On GitHub, main takes a change only when the `jimhillr/gate` status is green, and only the `jimhillr-gate` App can post that status. Humans only approve. The gate counts the approvals by review domain (`standards/reviewers.toml`), makes the squash commit with the audit trailers itself, and pushes it to main on every host.

## Why a person

Who may bypass a ruleset is Jim's alone (IAC-005), and the `Default` ruleset stays by hand because the provider can't express its `require_extra_approval_for_unattributed_changes` rule. The `Gate` ruleset itself is a credential change, so its apply waits for Jim in `infra-credentials` (decision 0010).

## Before you start

- The `jimhillr-gate` App exists and is installed on `jimhillr/monorepo` only (the `github-apps` runbook, MR !56).
- The gate Worker is deployed with `GITHUB_APP_KEY`, and `GATE_GITHUB_REPOS = "jimhillr/monorepo"` (forge phase 2). Its status already shows on open PRs. Do step 1 only after that, or every PR stays blocked.
- A thread has merged the MR that sets `GATE_APP_ID` in `infra/src/stacks/github.rs` to the App's ID.

## Steps

1. GitHub > `jimhillr/monorepo` > **Actions > infra-apply**: open the waiting run for that MR's commit, check the plan adds only `github_repository_ruleset.gate`, then **Review deployments > infra-credentials > Approve and deploy**.
2. **Settings > Rules > Rulesets > Default > Require a pull request before merging**: set **Required approvals** to **0**. Leave everything else as it is. Save.
3. In the same ruleset, **Bypass list > Add bypass > Apps > jimhillr-gate**, mode **Always**. Save.
4. Repeat step 3 on the **CI** and **Gate** rulesets.
5. Make sure no one else is on any of the three bypass lists: no user, team, role or other App.

## Where secrets go

Nowhere. This changes settings only. The App's key stays the gate Worker's secret.

## Verify

- `GET /repos/jimhillr/monorepo/rulesets` lists `Default`, `CI` and `Gate`, each with `jimhillr-gate` as the only bypass actor (a thread can read this with any read token).
- On an open PR, the merge box lists `jimhillr/gate` as required, and a status posted by anyone but the gate App doesn't satisfy it.
- `jimhillr-gate --github jimhillr/monorepo <head sha>` (forge/ci/gate) gives the same verdict the gate posted.
- The `github-reviewer-account` settings check still says the Default ruleset asks for one approval. That line is retired with the reviewer account (decision 0005): tell the thread, which updates it.

## Undo

Remove `jimhillr-gate` from the three bypass lists and set Default's required approvals back to 1. To drop the `Gate` ruleset, set `GATE_APP_ID` back to `None` in an MR; `prevent_destroy` makes the plan fail, so Jim deletes the ruleset by hand, as with any IaC removal (decision 0007).
