---
kind: todo
priority: backlog
added: 2026-11-29
runbook: forge/docs/runbooks/github-gate-ruleset.md
---

# Let only the jimhillr-gate App land changes on GitHub main

- Owner: Jim
- Needs first: the `jimhillr-gate` App (the `github-apps` task, MR !56), the gate Worker deployed with its key (forge phase 2), and the MR that sets `GATE_APP_ID` in `infra/src/stacks/github.rs` applied in `infra-credentials`
- Unblocks: merges on GitHub through the one gate (forge decisions 0001 and 0005)

## Requirement

- Approve the `infra-apply` run that creates the `Gate` ruleset (main requires `jimhillr/gate` from the gate App, no approval count of its own). It's a credential change (decision 0010).
- In the `Default` ruleset, set required approvals to 0. The gate counts approvals by review domain, and the Default ruleset can't be managed in IaC.
- Put the `jimhillr-gate` App, and only it, on the bypass list of the `Default`, `CI` and `Gate` rulesets, so it can push the squash commit it makes.

## Why it can't be automated

Bypass lists are Jim's alone (IAC-005), and the Default ruleset has a rule the GitHub provider can't express, so OpenTofu must not touch it.

## Runbook

[github-gate-ruleset.md](../../runbooks/github-gate-ruleset.md)
