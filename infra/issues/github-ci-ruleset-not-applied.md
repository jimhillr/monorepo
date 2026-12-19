---
kind: fix
priority: backlog
tags: [agent-generated]
added: 2026-12-05
---

The `github` stack (`src/stacks/github.rs`) declares a `CI` ruleset that requires the `CI result` check on main, but on 2026-12-05 GitHub listed only one ruleset for `jimhillr/monorepo`, `Default` (id 28113305), and the rules for main were deletion, non_fast_forward, pull_request (1 approval) and required_signatures, with no required status check. So either the stack's credential apply has never run or the ruleset was removed by hand, and the IaC and the live repo disagree. Check the last `infra-credentials` apply of the `github` stack and its plan; if it never applied, ask Jim to approve the run (credential change, decision 0010), and add a drift check that fails when a ruleset the stack declares is missing. The `Gate` ruleset is tracked separately in [forge-only-gate-writes-main](../../forge/docs/issues/forge-only-gate-writes-main.md). See the [audit report](../../forge/docs/audits/2026-12-05-operate-decision-drift.md).
