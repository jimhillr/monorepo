---
kind: todo
priority: backlog
tags: [agent-generated]
epic: Forge-independent CI
order: 10
added: 2026-11-30
---

Jim, 2026-11-30: "I think our long term vision should just include running ci in such a way that it's independent of forge. But that's aspirational."

Aspirational, not to be built now. CI runs on runners we control, with the same jobs whichever forge a change is on, and reports its results to both forges as commit statuses, so neither GitHub Actions nor GitLab CI is needed for checks. Candidates to evaluate when this starts: one self-hosted host on Flux (decision 0002) running both the GitHub Actions runner and GitLab Runner, Woodpecker or Forgejo Actions, Dagger pipelines that run anywhere, and Cloudflare-hosted compute. CI logic already lives in mise and chores (forge phase 1), which keeps it portable. See forge decision 0007 and its research (forge/docs/research/2026-11-two-forge-landing.md).

Done when one CI run, on one runner, posts its result to both forges for the same commit, at $0 or within a budget Jim sets.
