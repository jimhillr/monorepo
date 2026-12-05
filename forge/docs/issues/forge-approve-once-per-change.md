---
kind: fix
priority: priority
tags: [agent-generated]
epic: Incident 2026-12-05 auto-merge-bypassed-gate
order: 25
added: 2026-12-05
---

Incident: [2026-12-05 auto-merge bypassed the gate](../../../operate/docs/incidents/2026-12-05-auto-merge-bypassed-gate.md).

GitHub drops Jim's approvals when main moves under a PR, even though the PR's own commits didn't change. Jim approved [#1133](https://github.com/jimhillr/monorepo/pull/1133) at 06:34 UTC on 2026-12-05 and GitHub dismissed it about a second later ("The merge-base changed after approval."), because the gate was landing other PRs then. Every gate landing can do this to every open approved PR, so Jim approves the same change again and again (the same cost the 2026-11-29 merge-path incident recorded on GitLab).

Cause: the `Default` ruleset (id 28113305, set by infra/src/stacks/github.rs) has `dismiss_stale_reviews_on_push: true`, and GitHub treats a changed merge base as stale.

The gate doesn't need GitHub to do this. It lands by pushing to main itself and already checks that each approval was given on the PR's head commit ("approved after its head commit" in its trailers). Fix it so Jim approves once per content change:

1. Turn `dismiss_stale_reviews_on_push` off in infra (and its test), since the gate enforces freshness against the head commit. Weigh the downside in the PR: on GitHub's own merge button a stale approval would then count, which forge-only-gate-writes-main closes by letting only the gate write main.
2. Make the gate read approvals by commit: an approval whose `commit_id` is the PR's head counts even if GitHub dismissed it for a merge-base change, and one on an older head never counts. Test both.
3. A real push to the PR (new head commit) still needs a new approval.

Done when an approved PR keeps its approval while the gate lands others, and the gate lands it without a second approval.
