---
kind: todo
priority: backlog
tags: [agent-generated]
epic: iam / Per-project deploy tokens
order: 30
added: 2026-12-12
---

AR-02 asked for dev-plane Workers to deploy from an environment with Jim as a required reviewer. The github provider bindings in `infra/src/tfschema/github/` have no `reviewers` block on `github_repository_environment`, so regenerate them (with the pinned terrars, see infra/README.md) and add a `review = true` field to project deploy tokens in infra/docs/secrets.toml that makes the `github` stack require Jim on `deploy-secrets` and `deploy-forge`. Ask Jim first whether pane should be in the list: it redeploys on every push to main, so it would wait for him each time ([iam decision 0002](../docs/decisions/0002-deploy-token-per-project.md)). $0.
